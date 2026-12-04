//! Forensics collection and evidence handling.
//!
//! Produces timeline records with stable identifiers and content hashes for
//! post-incident analysis. Storage backends remain abstract.

use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// Compute the SHA-256 digest of a byte buffer, lowercase hex encoded.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// A single timestamped evidence record with a content hash.
#[derive(Debug, Clone)]
pub struct EvidenceRecord {
    pub id: String,
    pub timestamp_unix: u64,
    pub source: String,
    pub detail: String,
    pub sha256: String,
}

impl EvidenceRecord {
    /// Create a record from raw bytes, hashing the content for the chain of custody.
    pub fn from_bytes(source: impl Into<String>, detail: impl Into<String>, data: &[u8]) -> Self {
        let source = source.into();
        let timestamp_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let sha256 = sha256_hex(data);
        Self {
            id: format!("EV-{}-{}", timestamp_unix, &sha256[..8]),
            timestamp_unix,
            source,
            detail: detail.into(),
            sha256,
        }
    }
}

/// Build a serializable timeline from arbitrary byte-bearing entries.
pub fn timeline(entries: &[(&str, &str, &[u8])]) -> Vec<EvidenceRecord> {
    entries
        .iter()
        .map(|(source, detail, data)| EvidenceRecord::from_bytes(*source, *detail, data))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sha256_vector() {
        // SHA-256("abc")
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn timeline_preserves_order_and_hashes() {
        let a = b"process-start";
        let b = b"net-connect";
        let records = timeline(&[("proc", "start", a), ("net", "connect", b)]);
        assert_eq!(records.len(), 2);
        assert!(records[0].timestamp_unix <= records[1].timestamp_unix);
        assert_eq!(records[0].sha256, sha256_hex(a));
        assert_ne!(records[0].sha256, records[1].sha256);
    }
}
