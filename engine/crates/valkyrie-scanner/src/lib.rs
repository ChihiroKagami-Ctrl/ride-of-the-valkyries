//! Scan orchestration.
//!
//! Traverses scan targets and dispatches byte streams to rule and behavior
//! detectors. All logic here runs in user space; the kernel driver is never
//! used for parsing or heuristic evaluation.

use valkyrie_core::{Detector, Finding};

/// Combines multiple detectors into a single scan pipeline.
pub struct ScanPipeline {
    detectors: Vec<Box<dyn Detector>>,
}

impl ScanPipeline {
    pub fn new() -> Self {
        Self {
            detectors: Vec::new(),
        }
    }

    pub fn register(&mut self, detector: Box<dyn Detector>) {
        self.detectors.push(detector);
    }

    /// Run every registered detector over the supplied bytes.
    pub fn scan(&self, input: &[u8]) -> Vec<Finding> {
        let mut findings = Vec::new();
        for detector in &self.detectors {
            findings.extend(detector.detect(input));
        }
        findings
    }
}

impl Default for ScanPipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use valkyrie_core::{Phase, Severity};

    struct AlwaysHit;

    impl Detector for AlwaysHit {
        fn name(&self) -> &'static str {
            "always-hit"
        }
        fn detect(&self, _input: &[u8]) -> Vec<Finding> {
            vec![Finding::new("T-1", Severity::Low, Phase::Guard, "hit")]
        }
    }

    #[test]
    fn pipeline_collects_findings() {
        let mut pipeline = ScanPipeline::new();
        pipeline.register(Box::new(AlwaysHit));
        assert_eq!(pipeline.scan(b"x").len(), 1);
    }
}
