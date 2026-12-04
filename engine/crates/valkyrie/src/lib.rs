//! Valkyrie engine facade.
//!
//! Re-exports the public surface of every crate in the workspace and hosts the
//! end-to-end integration test. The three lifecycle phases map to the three
//! capability groups below:
//!
//! - **Guard** — [`scanner`], [`rules`], [`behavior`]
//! - **Response** — [`response`]
//! - **Custodian** — [`forensics`]

pub use valkyrie_behavior as behavior;
pub use valkyrie_core as core;
pub use valkyrie_forensics as forensics;
pub use valkyrie_response as response;
pub use valkyrie_rules as rules;
pub use valkyrie_scanner as scanner;

#[cfg(test)]
mod tests {
    use crate::behavior::BehaviorDetector;
    use crate::core::Phase;
    use crate::rules::RuleSet;
    use crate::scanner::ScanPipeline;

    #[test]
    fn pipeline_detects_and_plans() {
        let rule_set = RuleSet::from_source(
            r#"
            rule IT_001 {
                meta:
                    severity = "high"
                strings:
                    $m = "malicious-marker"
                condition:
                    any of them
            }
            "#,
        )
        .expect("compile rule");

        let mut pipeline = ScanPipeline::new();
        pipeline.register(Box::new(rule_set));
        pipeline.register(Box::new(BehaviorDetector));

        let findings = pipeline.scan(b"a malicious-marker payload");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, "IT_001");
        assert_eq!(findings[0].phase, Phase::Guard);

        let plan = crate::response::Planner::plan(&findings);
        assert!(!plan.is_empty());
    }
}
