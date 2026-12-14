#![forbid(unsafe_code)]

//! Reproducible model-layer CPU microbenchmarks (NOT GUI frame-render or display benchmarks).
//!
//! Run in Release mode:
//! `cargo test --release --locked -p norel-ui --test perf_benchmarks -- --ignored --nocapture`

use std::hint::black_box;
use std::time::Instant;

use norel_ui::norel_design::keymap::{CommandDescriptor, CommandRegistry, KeyChord};
use norel_ui::{
    AsyncResource, DraftController, FieldErrors, FilteredListModel, FormCore, FormValidate,
    ValidationMode,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct BenchRecord {
    id: u64,
    name: String,
    subsystem: String,
    email: String,
}

impl BenchRecord {
    fn matches(&self, q: &str) -> bool {
        let q = q.trim();
        if q.is_empty() {
            return true;
        }
        let needle = q.as_bytes();
        [&self.name, &self.subsystem, &self.email].iter().any(|s| {
            s.as_bytes()
                .windows(needle.len())
                .any(|w| w.eq_ignore_ascii_case(needle))
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Form100 {
    fields: [String; 100],
}

impl Default for Form100 {
    fn default() -> Self {
        Self {
            fields: std::array::from_fn(|i| format!("field_{i:03}_initial_value")),
        }
    }
}

impl FormValidate for Form100 {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        for (i, val) in self.fields.iter().enumerate() {
            if val.trim().is_empty() {
                errs.insert(format!("f_{i}"), "required");
            }
        }
        errs
    }
}

fn bench_filtered_list_10k() {
    let n_records = 10_000_u64;
    let records: Vec<BenchRecord> = (0..n_records)
        .map(|i| BenchRecord {
            id: i,
            name: format!("Device-{i:05}"),
            subsystem: match i % 5 {
                0 => "Robotics".into(),
                1 => "Telemetry".into(),
                2 => "Navigation".into(),
                3 => "Thermal".into(),
                _ => "Power".into(),
            },
            email: format!("ops-{i:05}@norel.dev"),
        })
        .collect();

    let mut list = FilteredListModel::new(
        records.clone(),
        |r: &BenchRecord| r.id,
        BenchRecord::matches,
    )
    .with_active_key(Some(5_000));

    let t = Instant::now();
    for _ in 0..50 {
        let _ = black_box(list.set_query("Robotics"));
        let _ = black_box(list.set_query("500"));
        let _ = black_box(list.set_query(""));
    }
    let filter_us = t.elapsed().as_secs_f64() * 1e6 / 150.0;

    let t = Instant::now();
    for _ in 0..20 {
        let _ = black_box(list.set_sort(|a, b| b.id.cmp(&a.id)));
        let _ = black_box(list.set_sort(|a, b| a.name.cmp(&b.name)));
    }
    let sort_us = t.elapsed().as_secs_f64() * 1e6 / 40.0;

    let updated = BenchRecord {
        id: 5_000,
        name: "Device-05000-Updated".into(),
        subsystem: "Robotics".into(),
        email: "ops-05000@norel.dev".into(),
    };
    let t = Instant::now();
    for _ in 0..100 {
        let mut cloned = records.clone();
        cloned[5_000] = updated.clone();
        let _ = black_box(list.replace_items(cloned));
    }
    let full_replace_us = t.elapsed().as_secs_f64() * 1e6 / 100.0;

    let t = Instant::now();
    for _ in 0..100 {
        let _ = black_box(list.upsert_item(updated.clone(), Some(5_000)));
    }
    let upsert_us = t.elapsed().as_secs_f64() * 1e6 / 100.0;

    println!("10k FilteredListModel set_query:          {filter_us:8.1} us/op");
    println!("10k FilteredListModel set_sort:           {sort_us:8.1} us/op");
    println!("10k FilteredListModel replace_items:      {full_replace_us:8.1} us/op");
    println!("10k FilteredListModel upsert_item:        {upsert_us:8.1} us/op");
}

fn bench_form_and_async() {
    let mut draft = DraftController::new(Form100::default()).with_max_history(64);
    let t = Instant::now();
    for i in 0..1_000_usize {
        let idx = i % 100;
        let _ = black_box(draft.edit(|f| f.fields[idx] = format!("v_{i}")));
    }
    let edit100_us = t.elapsed().as_secs_f64() * 1e6 / 1_000.0;

    let t = Instant::now();
    let mut dirty_hits = 0_usize;
    for _ in 0..100_000 {
        if black_box(draft.is_dirty()) {
            dirty_hits += 1;
        }
    }
    let dirty_check_ns = t.elapsed().as_secs_f64() * 1e9 / 100_000.0;
    assert_eq!(dirty_hits, 100_000);

    let mut form = FormCore::new(Form100::default())
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    let t = Instant::now();
    for i in 0..1_000_usize {
        let _ = black_box(form.edit_field("f_0", |f| f.fields[0] = format!("val_{i}")));
    }
    let form100_edit_validate_us = t.elapsed().as_secs_f64() * 1e6 / 1_000.0;

    let mut res: AsyncResource<(u64, f64), String> = AsyncResource::new();
    let t = Instant::now();
    for i in 0..10_000_u64 {
        let stale = res.begin_refresh();
        let fresh = res.begin_refresh();
        let _ = black_box(res.complete(fresh, Ok((i, 42.5))));
        let _ = black_box(res.complete(stale, Ok((i, 0.0))));
    }
    let telemetry_ns = t.elapsed().as_secs_f64() * 1e9 / 10_000.0;

    let mut reg = CommandRegistry::new();
    for i in 0..500_usize {
        let ch = (b'a' + (i % 26) as u8) as char;
        reg.register(
            CommandDescriptor::new(format!("cmd.{i}"), format!("Command {i}"), "Bench")
                .with_shortcut(KeyChord::primary(ch))
                .with_when(format!("Scope{}", i / 26)),
        );
    }
    let t = Instant::now();
    for _ in 0..500 {
        let c = black_box(reg.detect_conflicts());
        assert!(c.is_empty());
    }
    let conflict_us = t.elapsed().as_secs_f64() * 1e6 / 500.0;

    println!("100-field DraftController::edit:          {edit100_us:8.2} us/op");
    println!("100-field DraftController::is_dirty:      {dirty_check_ns:8.2} ns/op");
    println!("100-field FormCore edit+validate:         {form100_edit_validate_us:8.2} us/op");
    println!("AsyncResource refresh+complete+stale:     {telemetry_ns:8.1} ns/op");
    println!("500-cmd CommandRegistry detect_conflicts: {conflict_us:8.1} us/op");
}

#[test]
#[ignore = "Release CPU microbenchmark; run with --release -- --ignored --nocapture"]
fn bench_model_hot_paths() {
    println!("=== MODEL-LAYER CPU BENCHMARKS (Release) ===");
    bench_filtered_list_10k();
    bench_form_and_async();
}
