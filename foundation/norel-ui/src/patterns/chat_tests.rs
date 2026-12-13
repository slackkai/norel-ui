use super::*;

#[test]
fn seeded_model_has_threads_and_messages() {
    let model = ChatAgentModel::new_seeded();
    assert_eq!(model.thread_count(), 3);
    assert_eq!(model.active_thread_id(), 1);
    assert!(model.active_message_count() >= 4);
}

#[test]
fn create_and_select_threads_updates_active_session() {
    let mut model = ChatAgentModel::new_seeded();
    let created = model.create_thread();
    assert_eq!(model.thread_count(), 4);
    assert_eq!(model.active_thread_id(), created);
    assert_eq!(model.active_message_count(), 1);
    assert!(model.select_thread(2));
    assert_eq!(model.active_thread_id(), 2);
    assert!(!model.select_thread(999));
    assert_eq!(model.active_thread_id(), 2);
}

#[test]
fn toggle_trace_flips_expanded_state_on_assistant_message() {
    let mut model = ChatAgentModel::new_seeded();
    assert_eq!(model.toggle_trace(2), Some(false));
    assert_eq!(model.toggle_trace(2), Some(true));
    assert_eq!(model.toggle_trace(9999), None);
}

#[test]
fn send_message_across_modes_appends_user_and_assistant_with_traces() {
    let mut model = ChatAgentModel::new_seeded();
    let tid = model.create_thread();
    assert_eq!(model.active_thread_id(), tid);
    assert_eq!(model.send_message("   ", AgentMode::Fast), None);

    let fast_id = model.send_message("Check clip latency", AgentMode::Fast);
    let bal_id = model.send_message("Explain token contrast", AgentMode::Balanced);
    let deep_id = model.send_message("Audit rust layout code", AgentMode::Deep);
    assert!(fast_id.is_some() && bal_id.is_some() && deep_id.is_some());
    assert_eq!(model.active_message_count(), 7);

    if let Some(thread) = model.active_thread() {
        assert_eq!(thread.title, "Check clip latency");
        let fast = thread.messages.iter().find(|m| Some(m.id) == fast_id);
        let deep = thread.messages.iter().find(|m| Some(m.id) == deep_id);
        assert!(fast.is_some_and(|m| m.tool_steps.len() == 2 && !m.trace_expanded));
        assert!(
            deep.is_some_and(|m| m.tool_steps.len() == 4
                && m.trace_expanded
                && m.snippet.is_some())
        );
    }
}

#[test]
fn from_threads_supports_caller_supplied_conversations_without_id_collisions() {
    let threads = vec![ChatThread {
        id: 42,
        title: "Custom Architecture Review".into(),
        updated_at: "11:00".into(),
        messages: vec![ChatMessage {
            id: 100,
            role: MessageRole::User,
            timestamp: "11:00".into(),
            mode: None,
            content: "Summarize storage contract".into(),
            tool_steps: Vec::new(),
            trace_expanded: false,
            snippet: None,
        }],
    }];
    let mut model = ChatAgentModel::from_threads(threads);
    assert_eq!(model.thread_count(), 1);
    assert_eq!(model.active_thread_id(), 42);
    assert_eq!(model.active_message_count(), 1);

    let reply_id = model.send_message("Check batch API", AgentMode::Balanced);
    assert!(reply_id.is_some_and(|id| id > 100));
    assert_eq!(model.active_message_count(), 2);
    assert_eq!(
        model
            .active_thread()
            .and_then(|t| t.messages.last())
            .map(|m| m.role),
        Some(MessageRole::User)
    );

    let next_tid = model.create_thread();
    assert!(next_tid > 42);
    assert_eq!(model.thread_count(), 2);

    let empty = ChatAgentModel::from_threads(Vec::new());
    assert_eq!(empty.thread_count(), 0);
    assert_eq!(empty.active_message_count(), 0);
}

#[test]
fn real_conversations_never_fabricate_replies_and_route_late_deltas() {
    let mut model = ChatAgentModel::from_threads(vec![]);
    assert!(model.submit("  ", AgentMode::Fast, "").is_none());
    assert_eq!(model.thread_count(), 0);
    let Some(event) = model.submit(" first ", AgentMode::Fast, "11:00") else {
        panic!()
    };
    assert_eq!(event.prompt, "first");
    assert_eq!(model.active_message_count(), 1);
    let Some(stream) = model.begin_reply(event.thread_id, event.mode, "11:01") else {
        panic!()
    };
    let second = model.create_thread();
    assert_eq!(model.active_message_count(), 0);
    assert!(model.push_delta(stream, "one"));
    assert!(model.push_delta(stream, " two"));
    assert!(model.finish_reply(stream, vec![], None));
    assert!(!model.push_delta(stream, "late"));
    assert_eq!(model.active_message_count(), 0);
    let Some(pending) = model.begin_reply(second, AgentMode::Deep, "") else {
        panic!()
    };
    assert!(model.cancel_reply(pending));
    assert!(!model.push_delta(pending, "late"));
    assert_eq!(model.active_message_count(), 0);
    assert!(model.select_thread(event.thread_id));
    assert_eq!(
        model
            .active_thread()
            .and_then(|t| t.messages.last())
            .map(|m| m.content.as_str()),
        Some("one two")
    );
}

#[test]
fn replacing_the_host_model_invalidates_streams_with_reused_ids() {
    let start = || {
        let mut model = ChatAgentModel::from_threads(vec![]);
        let id = model.create_thread();
        let Some(stream) = model.begin_reply(id, AgentMode::Fast, "") else {
            panic!()
        };
        (model, stream)
    };
    let (_, stale) = start();
    let (mut replacement, current) = start();
    assert_eq!(stale.thread_id, current.thread_id);
    assert_eq!(stale.message_id, current.message_id);
    assert!(!replacement.push_delta(stale, "late"));
    assert!(!replacement.cancel_reply(stale));
    assert!(replacement.push_delta(current, "ready"));
}

#[test]
fn duplicate_message_ids_across_threads_resolve_in_active_thread() {
    let mk_thread = |id, title: &str, code: &str| ChatThread {
        id,
        title: title.into(),
        updated_at: "12:00".into(),
        messages: vec![ChatMessage {
            id: 1,
            role: MessageRole::Assistant,
            timestamp: "12:00".into(),
            mode: Some(AgentMode::Balanced),
            content: title.into(),
            tool_steps: vec![],
            trace_expanded: false,
            snippet: Some(CodeSnippet {
                title: title.into(),
                language: "rs".into(),
                code: code.into(),
            }),
        }],
    };
    let mut model = ChatAgentModel::from_threads(vec![
        mk_thread(10, "First", "let a = 1;"),
        mk_thread(20, "Second", "let b = 2;"),
    ]);
    assert!(model.select_thread(20));
    assert_eq!(
        model.message_snippet(1).map(|s| s.code.as_str()),
        Some("let b = 2;")
    );
    assert_eq!(model.toggle_trace(1), Some(true));
    assert!(model.select_thread(10));
    assert_eq!(
        model
            .active_thread()
            .and_then(|t| t.messages.first())
            .map(|m| m.trace_expanded),
        Some(false)
    );
}
