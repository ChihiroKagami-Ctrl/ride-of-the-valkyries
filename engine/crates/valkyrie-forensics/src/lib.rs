//! Forensics collection and evidence handling.
//!
//! Produces timeline records with stable identifiers for post-incident
//! analysis. Hashing and storage backends are intentionally abstract.

use std::time::{SystemTime, UNIX_EPOCH};

/// A single timestamped evidence record.
#[derive(Debug, Clone)]
pub struct EvidenceRecord {
    pub id: String,
    pub timestamp_unix: u64,
    pub source: String,
    pub detail: String,
}

impl EvidenceRecord {
    pub fn new(source: impl Into<String>, detail: impl Into<String>) -> Self {
        let source = source.into();
        let timestamp_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self {
            id: format!("EV-{}-{}", timestamp_unix, source),
            timestamp_unix,
            source,
            detail: detail.into(),
        }
    }
}

/// Build a serializable timeline from arbitrary detail strings.
pub fn timeline(entries: &[(&str, &str)]) -> Vec<EvidenceRecord> {
    entries
        .iter()
        .map(|(source, detail)| EvidenceRecord::new(*source, *detail))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_preserves_order() {
        let records = timeline(&[("proc", "start"), ("net", "connect")]);
        assert_eq!(records.len(), 2);
        assert!(records[0].timestamp_unix <= records[1].timestamp_unix);
    }
}
