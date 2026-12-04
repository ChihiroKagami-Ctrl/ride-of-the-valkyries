//! Rule loading and matching.
//!
//! Rules live as signed artifacts under `rules/` and are matched in user space.
//! The concrete YARA/Sigma backend is intentionally abstracted here so rule
//! sources can be swapped without touching the scan pipeline.

use valkyrie_core::{Detector, Finding, Phase, Severity};

/// A minimal in-memory rule used until the YARA/Sigma backend is integrated.
#[derive(Debug, Clone)]
pub struct Rule {
    pub id: String,
    pub needle: Vec<u8>,
    pub severity: Severity,
}

impl Rule {
    pub fn new(id: impl Into<String>, needle: impl Into<Vec<u8>>, severity: Severity) -> Self {
        Self {
            id: id.into(),
            needle: needle.into(),
            severity,
        }
    }
}

/// A rule set that behaves as a [`Detector`].
pub struct RuleSet {
    rules: Vec<Rule>,
}

impl RuleSet {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self { rules }
    }
}

impl Detector for RuleSet {
    fn name(&self) -> &'static str {
        "rules"
    }

    fn detect(&self, input: &[u8]) -> Vec<Finding> {
        self.rules
            .iter()
            .filter(|rule| {
                !rule.needle.is_empty()
                    && input
                        .windows(rule.needle.len())
                        .any(|window| window == rule.needle.as_slice())
            })
            .map(|rule| {
                Finding::new(
                    rule.id.clone(),
                    rule.severity,
                    Phase::Guard,
                    format!("rule {} matched", rule.id),
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_needle() {
        let set = RuleSet::new(vec![Rule::new("R-1", "evil", Severity::High)]);
        let findings = set.detect(b"contains evil bytes");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "R-1");
    }

    #[test]
    fn empty_needle_never_matches() {
        let set = RuleSet::new(vec![Rule::new("R-0", "", Severity::Low)]);
        assert!(set.detect(b"anything").is_empty());
    }
}
