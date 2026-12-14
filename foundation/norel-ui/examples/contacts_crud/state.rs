use norel_ui::{
    DraftController, DraftSaveBlocked, FieldErrors, FormValidate, SaveOutcome, SaveTicket,
    SelectionGuard, SwitchDecision, require_email, require_non_empty,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
}

impl Contact {
    pub fn new(id: u64, name: &str, email: &str, role: &str) -> Self {
        Self {
            id,
            name: name.into(),
            email: email.into(),
            role: role.into(),
        }
    }

    pub fn blank(id: u64) -> Self {
        Self::new(id, "", "", "")
    }

    pub fn matches(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        let fields = [&self.name, &self.email, &self.role];
        if q.is_ascii() && fields.iter().all(|s| s.is_ascii()) {
            let needle = q.as_bytes();
            return fields.iter().any(|s| {
                s.as_bytes()
                    .windows(needle.len())
                    .any(|w| w.eq_ignore_ascii_case(needle))
            });
        }
        let q_lower = q.to_lowercase();
        fields.iter().any(|s| s.to_lowercase().contains(&q_lower))
    }
}

impl FormValidate for Contact {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name is required");
        require_email(&mut errs, "email", &self.email, "Enter a valid email");
        require_non_empty(&mut errs, "role", &self.role, "Role is required");
        errs
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactNav {
    Select(u64),
    CreateNew,
    BackToList,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorTarget {
    None,
    Existing(u64),
    Creating(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavStep {
    NoOp,
    BlockedWhileSaving,
    Applied,
    ConfirmUnsaved(ContactNav),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveStart {
    Started {
        ticket: SaveTicket,
        snapshot: Contact,
    },
    AlreadyCleanNavigated,
    ValidationFailed(FieldErrors),
    Blocked(DraftSaveBlocked),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveFinish {
    pub outcome: SaveOutcome,
    pub persisted: bool,
    pub navigated: bool,
}

pub struct ContactsCrudState {
    contacts: Vec<Contact>,
    next_id: u64,
    target: EditorTarget,
    draft: DraftController<Contact>,
    guard: SelectionGuard<ContactNav>,
    save_nav_ticket: Option<SaveTicket>,
}

impl ContactsCrudState {
    pub fn with_sample_contacts() -> Self {
        Self::new(vec![
            Contact::new(1, "Alice Chen", "alice@norel.dev", "Design Systems Lead"),
            Contact::new(2, "Lin Wei", "lin.wei@norel.dev", "Robotics Firmware"),
            Contact::new(3, "Maya Patel", "maya@norel.dev", "Agent Runtime"),
        ])
    }

    pub fn new(contacts: Vec<Contact>) -> Self {
        let next_id = contacts
            .iter()
            .map(|c| c.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let (target, initial) = match contacts.first().cloned() {
            Some(first) => (EditorTarget::Existing(first.id), first),
            None => (EditorTarget::None, Contact::blank(0)),
        };
        Self {
            contacts,
            next_id,
            target,
            draft: DraftController::new(initial),
            guard: SelectionGuard::new(),
            save_nav_ticket: None,
        }
    }

    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    #[cfg(test)]
    pub const fn target(&self) -> EditorTarget {
        self.target
    }

    pub const fn active_list_id(&self) -> Option<u64> {
        match self.target {
            EditorTarget::Existing(id) => Some(id),
            EditorTarget::None | EditorTarget::Creating(_) => None,
        }
    }

    pub const fn has_detail(&self) -> bool {
        !matches!(self.target, EditorTarget::None)
    }

    pub const fn is_creating(&self) -> bool {
        matches!(self.target, EditorTarget::Creating(_))
    }

    pub const fn draft(&self) -> &DraftController<Contact> {
        &self.draft
    }

    #[cfg(test)]
    pub const fn guard(&self) -> &SelectionGuard<ContactNav> {
        &self.guard
    }

    pub fn request_nav(&mut self, nav: ContactNav) -> NavStep {
        if self.draft.is_saving() {
            return NavStep::BlockedWhileSaving;
        }
        if self.is_noop_nav(nav) {
            self.guard.cancel();
            self.save_nav_ticket = None;
            return NavStep::NoOp;
        }
        match self.guard.request_switch(nav, self.draft.is_dirty()) {
            SwitchDecision::Proceed(next) => {
                self.apply_nav(next);
                NavStep::Applied
            }
            SwitchDecision::ConfirmUnsaved(next) => {
                self.save_nav_ticket = None;
                NavStep::ConfirmUnsaved(next)
            }
        }
    }

    pub fn confirm_discard(&mut self) -> bool {
        if self.draft.is_saving() {
            return false;
        }
        self.save_nav_ticket = None;
        let Some(nav) = self.guard.confirm_discard() else {
            return false;
        };
        self.apply_nav(nav);
        true
    }

    pub fn cancel_pending_nav(&mut self) {
        self.guard.cancel();
        self.save_nav_ticket = None;
    }

    pub fn edit(&mut self, mutate: impl FnOnce(&mut Contact)) -> bool {
        if !self.has_detail() {
            return false;
        }
        if self.draft.edit(mutate) {
            let _ = self.draft.validate();
            true
        } else {
            false
        }
    }

    pub fn undo(&mut self) -> bool {
        if !self.has_detail() || self.draft.is_saving() {
            return false;
        }
        if self.draft.undo() {
            let _ = self.draft.validate();
            true
        } else {
            false
        }
    }

    pub fn revert(&mut self) -> bool {
        if !self.has_detail() || self.draft.is_saving() {
            return false;
        }
        self.draft.revert()
    }

    pub fn begin_save(&mut self, continue_after_save: bool) -> SaveStart {
        if !self.has_detail() {
            self.cancel_pending_nav();
            return SaveStart::Blocked(DraftSaveBlocked::Clean);
        }
        if self.draft.is_saving() {
            return SaveStart::Blocked(DraftSaveBlocked::AlreadySaving);
        }
        if !continue_after_save {
            self.cancel_pending_nav();
        }
        match self.draft.begin_save() {
            Ok((ticket, snapshot)) => {
                self.save_nav_ticket =
                    (continue_after_save && self.guard.has_pending()).then_some(ticket);
                SaveStart::Started { ticket, snapshot }
            }
            Err(DraftSaveBlocked::ValidationFailed(errs)) => {
                if continue_after_save {
                    self.cancel_pending_nav();
                }
                SaveStart::ValidationFailed(errs)
            }
            Err(DraftSaveBlocked::Clean) => {
                if continue_after_save && let Some(nav) = self.guard.confirm_discard() {
                    self.apply_nav(nav);
                    return SaveStart::AlreadyCleanNavigated;
                }
                self.save_nav_ticket = None;
                SaveStart::Blocked(DraftSaveBlocked::Clean)
            }
            Err(other) => SaveStart::Blocked(other),
        }
    }

    pub fn complete_save(
        &mut self,
        ticket: SaveTicket,
        snapshot: Contact,
        result: Result<(), String>,
    ) -> SaveFinish {
        let outcome = self.draft.complete_save(ticket, result);
        if matches!(outcome, SaveOutcome::IgnoredStale) {
            return SaveFinish {
                outcome,
                persisted: false,
                navigated: false,
            };
        }
        let matched_nav_ticket = self.save_nav_ticket == Some(ticket);
        if matched_nav_ticket {
            self.save_nav_ticket = None;
        }

        match &outcome {
            SaveOutcome::CommittedClean | SaveOutcome::CommittedWithPendingEdits => {
                self.upsert_contact(snapshot);
                if matched_nav_ticket {
                    if let Some(nav) = self.guard.confirm_after_save(&outcome) {
                        self.apply_nav(nav);
                        return SaveFinish {
                            outcome,
                            persisted: true,
                            navigated: true,
                        };
                    }
                    // Newer edits arrived while saving: cancel pending switch so it cannot leak
                    // into a subsequent normal Save.
                    self.guard.cancel();
                } else {
                    self.guard.cancel();
                }
                SaveFinish {
                    outcome,
                    persisted: true,
                    navigated: false,
                }
            }
            SaveOutcome::Failed(_) => {
                if matched_nav_ticket {
                    self.guard.cancel();
                }
                SaveFinish {
                    outcome,
                    persisted: false,
                    navigated: false,
                }
            }
            SaveOutcome::IgnoredStale => SaveFinish {
                outcome,
                persisted: false,
                navigated: false,
            },
        }
    }

    fn is_noop_nav(&self, nav: ContactNav) -> bool {
        match nav {
            ContactNav::Select(id) => {
                self.target == EditorTarget::Existing(id)
                    || !self.contacts.iter().any(|c| c.id == id)
            }
            ContactNav::CreateNew => self.is_creating() && !self.draft.is_dirty(),
            ContactNav::BackToList => self.target == EditorTarget::None,
        }
    }

    fn apply_nav(&mut self, nav: ContactNav) {
        self.save_nav_ticket = None;
        match nav {
            ContactNav::Select(id) => {
                if let Some(rec) = self.contacts.iter().find(|c| c.id == id).cloned() {
                    self.target = EditorTarget::Existing(id);
                    self.draft.reset_to(rec);
                } else {
                    self.target = EditorTarget::None;
                    self.draft.reset_to(Contact::blank(0));
                }
            }
            ContactNav::CreateNew => {
                let id = self.next_id;
                self.next_id = self.next_id.saturating_add(1);
                self.target = EditorTarget::Creating(id);
                self.draft.reset_to(Contact::blank(id));
            }
            ContactNav::BackToList => {
                self.target = EditorTarget::None;
                self.draft.reset_to(Contact::blank(0));
            }
        }
    }

    fn upsert_contact(&mut self, snapshot: Contact) {
        if let Some(slot) = self.contacts.iter_mut().find(|c| c.id == snapshot.id) {
            *slot = snapshot.clone();
        } else {
            self.contacts.push(snapshot.clone());
        }
        if self.target == EditorTarget::Creating(snapshot.id) {
            self.target = EditorTarget::Existing(snapshot.id);
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
