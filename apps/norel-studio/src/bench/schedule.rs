//! Monotonic deadlines, independent of display refresh. The timeline never catches up
//! with a burst of pointer events after a slow frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scenario {
    S1,
    C1,
    G1,
    S4,
    G4,
    G4Fit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Wheel(f32),
    Key(&'static str),
    Drag(f32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Step {
    pub due_us: u64,
    pub action: Action,
}

impl Scenario {
    pub(crate) fn is_graph(self) -> bool {
        matches!(self, Self::G1 | Self::G4 | Self::G4Fit)
    }

    pub(crate) fn is_scroll(self) -> bool {
        matches!(self, Self::S1 | Self::S4)
    }

    pub(crate) fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_uppercase().as_str() {
            "S1" => Ok(Self::S1),
            "C1" => Ok(Self::C1),
            "G1" => Ok(Self::G1),
            "S4" => Ok(Self::S4),
            "G4" => Ok(Self::G4),
            "G4FIT" | "G4-FIT" => Ok(Self::G4Fit),
            _ => Err(format!(
                "invalid --bench-interaction '{s}' (expected S1|C1|G1|S4|G4|G4Fit)"
            )),
        }
    }

    pub(super) fn warmup_schedule(self, seconds: u64) -> (std::time::Duration, Vec<Step>) {
        let warmup_secs = (seconds / 3).max(1);
        let duration = std::time::Duration::from_secs(warmup_secs);
        let mut steps = self.schedule(warmup_secs);
        // Ensure C1 warmup always executes balanced x/backspace pairs even for 1s quick warmup.
        if self == Self::C1 {
            let x_count = steps
                .iter()
                .filter(|s| s.action == Action::Key("x"))
                .count();
            let bs_count = steps
                .iter()
                .filter(|s| s.action == Action::Key("backspace"))
                .count();
            if x_count > bs_count
                && let Some(pos) = steps.iter().rposition(|s| s.action == Action::Key("x"))
            {
                steps.remove(pos);
            }
        }
        (duration, steps)
    }

    pub(super) fn schedule(self, seconds: u64) -> Vec<Step> {
        let duration = seconds * 1_000_000;
        let mut steps = Vec::new();
        if self.is_graph() {
            let count = seconds * 240;
            for n in 0..count {
                steps.push(Step {
                    due_us: n * 1_000_000 / 240,
                    action: Action::Drag(n as f32 / (count - 1) as f32),
                });
            }
            return steps;
        }
        let mut start = 0;
        for phase in 0..3 {
            let end = (phase + 1) * duration / 3;
            let spacing = if self == Self::C1 && phase == 0 {
                300_000
            } else {
                50_000
            };
            for (i, due_us) in (start..end).step_by(spacing).enumerate() {
                let action = if self.is_scroll() {
                    Action::Wheel(if phase == 1 { 3. } else { -3. })
                } else {
                    let keys = [["left", "right"], ["x", "backspace"], ["up", "down"]];
                    Action::Key(keys[phase as usize][i % 2])
                };
                steps.push(Step { due_us, action });
            }
            start = end;
        }
        steps
    }
}

// A late pointer move supersedes earlier positions. Never drop keystrokes (e.g. the
// second half of an edit pair) or wheel deltas. Lateness remains visible in the trace.
pub(super) fn next_due(steps: &[Step], next: usize, now_us: u64) -> usize {
    if matches!(steps[next].action, Action::Drag(_)) {
        next + steps[next + 1..].partition_point(|step| step.due_us <= now_us)
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_reverses_at_fixed_deadlines() {
        let steps = Scenario::S1.schedule(15);
        assert_eq!(steps.len(), 300);
        for i in [0, 99, 100, 199, 200, 299] {
            assert_eq!(steps[i].due_us, i as u64 * 50_000);
            assert_eq!(
                steps[i].action,
                Action::Wheel(if (100..200).contains(&i) { 3. } else { -3. })
            );
        }
    }

    #[test]
    fn cursor_has_balanced_edits_and_three_phases() {
        for seconds in [3, 15] {
            let steps = Scenario::C1.schedule(seconds);
            for key in ["left", "right", "up", "down", "x", "backspace"] {
                assert!(steps.iter().any(|s| s.action == Action::Key(key)));
            }
            let edits = steps
                .iter()
                .filter(|s| s.action == Action::Key("x"))
                .count();
            assert_eq!(edits, seconds as usize * 10 / 3);
            assert_eq!(
                edits,
                steps
                    .iter()
                    .filter(|s| s.action == Action::Key("backspace"))
                    .count()
            );
            assert_eq!(next_due(&steps, 0, 900_000), 0);
        }
    }

    #[test]
    fn warmup_covers_all_phases_and_keeps_edits_balanced() {
        for seconds in [3, 15] {
            let (dur, steps) = Scenario::C1.warmup_schedule(seconds);
            assert_eq!(dur.as_secs(), (seconds / 3).max(1));
            for key in ["left", "right", "x", "backspace", "up", "down"] {
                assert!(steps.iter().any(|s| s.action == Action::Key(key)));
            }
            let x = steps
                .iter()
                .filter(|s| s.action == Action::Key("x"))
                .count();
            let bs = steps
                .iter()
                .filter(|s| s.action == Action::Key("backspace"))
                .count();
            assert_eq!(x, bs);
            assert!(steps.iter().all(|s| s.due_us < dur.as_micros() as u64));
        }
    }

    #[test]
    fn pointer_deadlines_do_not_drift_or_burst() {
        let steps = Scenario::G1.schedule(15);
        assert_eq!(steps.len(), 3600);
        assert_eq!(steps[240].due_us, 1_000_000);
        assert_eq!(steps[3599].action, Action::Drag(1.));
        assert_eq!(next_due(&steps, 1, 75_000), 18);
        assert_eq!(next_due(&steps, 3599, 25_000_000), 3599);
    }
}
