//! Shared types and traits used across the Valkyrie engine.
//!
//! This crate is deliberately dependency-free: every other crate depends on it,
//! so it must remain stable, auditable, and free of platform-specific code.

use std::fmt;

/// Severity of a detection finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Severity::Info => "info",
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
            Severity::Critical => "critical",
        };
        f.write_str(label)
    }
}

/// Which lifecycle phase produced a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Guard,
    Response,
    Custodian,
}

/// A detection or telemetry finding.
#[derive(Debug, Clone)]
pub struct Finding {
    pub rule_id: String,
    pub severity: Severity,
    pub phase: Phase,
    pub summary: String,
}

impl Finding {
    pub fn new(
        rule_id: impl Into<String>,
        severity: Severity,
        phase: Phase,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            severity,
            phase,
            summary: summary.into(),
        }
    }
}

/// A concrete action the response layer may request.
///
/// The user-space engine only *requests* actions; the minimal kernel driver is
/// the sole authority for enforcement on Windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    TerminateProcess { pid: u32 },
    IsolateNetwork,
    QuarantineFile { path: String },
    CaptureMemory { pid: u32 },
}

/// Common interface implemented by detection stages.
pub trait Detector {
    fn name(&self) -> &'static str;
    fn detect(&self, input: &[u8]) -> Vec<Finding>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_ordering() {
        assert!(Severity::Critical > Severity::Info);
        assert_eq!(Severity::High.to_string(), "high");
    }

    #[test]
    fn finding_construction() {
        let f = Finding::new("TEST-001", Severity::Medium, Phase::Guard, "sample");
        assert_eq!(f.rule_id, "TEST-001");
        assert_eq!(f.phase, Phase::Guard);
    }
}
