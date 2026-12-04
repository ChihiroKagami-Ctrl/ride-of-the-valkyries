//! Response action planning and dispatch.
//!
//! This crate produces ordered action plans. Actual enforcement on Windows is
//! performed exclusively by the minimal kernel driver; user space only requests
//! actions through a trusted channel.

use valkyrie_core::{Action, Finding, Severity};

/// Maps a set of findings to a de-duplicated, severity-ordered action plan.
pub struct Planner;

impl Planner {
    /// Build a conservative plan: high-severity findings trigger containment,
    /// critical findings additionally capture memory for forensics.
    pub fn plan(findings: &[Finding]) -> Vec<Action> {
        let mut actions = Vec::new();

        if findings.iter().any(|f| f.severity >= Severity::High) {
            push_unique(&mut actions, Action::IsolateNetwork);
        }
        if findings.iter().any(|f| f.severity >= Severity::Critical) {
            push_unique(&mut actions, Action::CaptureMemory { pid: 0 });
        }

        actions
    }
}

fn push_unique(actions: &mut Vec<Action>, action: Action) {
    if !actions.contains(&action) {
        actions.push(action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use valkyrie_core::Phase;

    #[test]
    fn high_severity_isolates_network() {
        let findings = vec![Finding::new("R-1", Severity::High, Phase::Guard, "hit")];
        let plan = Planner::plan(&findings);
        assert!(plan.contains(&Action::IsolateNetwork));
    }

    #[test]
    fn low_severity_is_noop() {
        let findings = vec![Finding::new("R-1", Severity::Low, Phase::Guard, "hit")];
        assert!(Planner::plan(&findings).is_empty());
    }
}
