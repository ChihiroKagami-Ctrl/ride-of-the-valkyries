//! Behavioral detection.
//!
//! Consumes user-space signals (ETW, process-tree metadata, telemetry) and
//! produces findings. No kernel logic belongs here.

use valkyrie_core::{Detector, Finding, Phase, Severity};

/// Placeholder behavioral detector over a normalized signal buffer.
///
/// A real implementation will parse structured events; the byte-slice surface
/// keeps the [`Detector`] contract uniform across the workspace.
pub struct BehaviorDetector;

impl Detector for BehaviorDetector {
    fn name(&self) -> &'static str {
        "behavior"
    }

    fn detect(&self, _input: &[u8]) -> Vec<Finding> {
        Vec::new()
    }
}

/// A recorded behavioral signal awaiting correlation.
#[derive(Debug, Clone)]
pub struct Signal {
    pub source: String,
    pub weight: u8,
    pub severity: Severity,
}

impl Signal {
    pub fn new(source: impl Into<String>, weight: u8, severity: Severity) -> Self {
        Self {
            source: source.into(),
            weight,
            severity,
        }
    }

    /// Aggregate a set of signals into one finding when their combined weight
    /// crosses the supplied threshold.
    pub fn correlate(signals: &[Signal], threshold: u8) -> Option<Finding> {
        let total: u16 = signals.iter().map(|s| s.weight as u16).sum();
        if total < threshold as u16 {
            return None;
        }
        let peak = signals
            .iter()
            .map(|s| s.severity)
            .max()
            .unwrap_or(Severity::Info);
        Some(Finding::new(
            "BEHAVIOR-CORRELATION",
            peak,
            Phase::Guard,
            format!("{} signals, weight {}", signals.len(), total),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correlation_respects_threshold() {
        let signals = vec![Signal::new("s1", 3, Severity::Medium)];
        assert!(Signal::correlate(&signals, 5).is_none());
        assert!(Signal::correlate(&signals, 3).is_some());
    }
}
