//! YARA rule loading and matching, backed by `yara-x`.
//!
//! Rules live as signed artifacts under `rules/` and are matched in user space.
//! The [`RuleSet`] type owns compiled rules and implements the shared
//! [`Detector`] trait so it can be registered directly with the scan pipeline.

use valkyrie_core::{Detector, Finding, Phase, Severity};
use yara_x::{Compiler, MetaValue};

/// Map a rule's `severity` metadata to a core [`Severity`].
///
/// Accepts lowercase names (info/low/medium/high/critical); unknown or missing
/// values fall back to `Medium` so a rule is never silently downgraded.
fn severity_from_metadata(rule: &yara_x::Rule<'_, '_>) -> Severity {
    let mut fallback = Severity::Medium;
    for (key, value) in rule.metadata() {
        if key == "severity" {
            if let MetaValue::String(s) = value {
                fallback = match s.to_ascii_lowercase().as_str() {
                    "info" => Severity::Info,
                    "low" => Severity::Low,
                    "high" => Severity::High,
                    "critical" => Severity::Critical,
                    _ => Severity::Medium,
                };
            }
        }
    }
    fallback
}

/// A compiled set of YARA rules.
pub struct RuleSet {
    rules: yara_x::Rules,
}

impl RuleSet {
    /// Compile one or more YARA sources into a rule set.
    pub fn compile(sources: &[&str]) -> Result<Self, String> {
        let mut compiler = Compiler::new();
        for source in sources {
            compiler
                .add_source(*source)
                .map_err(|e| format!("failed to compile YARA source: {e}"))?;
        }
        Ok(Self {
            rules: compiler.build(),
        })
    }

    /// Compile a single YARA source string.
    pub fn from_source(source: &str) -> Result<Self, String> {
        Self::compile(&[source])
    }

    /// Number of compiled rules.
    pub fn len(&self) -> usize {
        self.rules.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Detector for RuleSet {
    fn name(&self) -> &'static str {
        "yara-x"
    }

    fn detect(&self, input: &[u8]) -> Vec<Finding> {
        let mut scanner = yara_x::Scanner::new(&self.rules);
        match scanner.scan(input) {
            Ok(results) => results
                .matching_rules()
                .map(|rule| {
                    let id = rule.identifier().to_string();
                    Finding::new(
                        id.clone(),
                        severity_from_metadata(&rule),
                        Phase::Guard,
                        format!("YARA rule {id} matched"),
                    )
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIMPLE_RULE: &str = r#"
        rule Skeleton {
            strings:
                $a = "VALKYRIE_TEST_MARKER"
            condition:
                any of them
        }
    "#;

    #[test]
    fn compiles_and_matches() {
        let set = RuleSet::from_source(SIMPLE_RULE).expect("compile");
        assert_eq!(set.len(), 1);
        let findings = set.detect(b"prefix VALKYRIE_TEST_MARKER suffix");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "Skeleton");
    }

    #[test]
    fn no_match_yields_no_findings() {
        let set = RuleSet::from_source(SIMPLE_RULE).expect("compile");
        assert!(set.detect(b"clean data").is_empty());
    }

    #[test]
    fn invalid_source_is_rejected() {
        assert!(RuleSet::from_source("rule { broken").is_err());
    }

    #[test]
    fn severity_metadata_is_honored() {
        let set = RuleSet::from_source(
            r#"
            rule HighRisk {
                meta:
                    severity = "high"
                strings:
                    $a = "marker"
                condition:
                    any of them
            }
            "#,
        )
        .expect("compile");
        let findings = set.detect(b"marker");
        assert_eq!(findings[0].severity, Severity::High);
    }
}
