//! Scan orchestration.
//!
//! Traverses scan targets and dispatches byte streams to rule and behavior
//! detectors. All logic here runs in user space; the kernel driver is never
//! used for parsing or heuristic evaluation.

use std::fs;
use std::path::{Path, PathBuf};

use valkyrie_core::{Detector, Finding};

/// A finding together with the path of the file that produced it.
#[derive(Debug, Clone)]
pub struct ScannedFinding {
    pub path: PathBuf,
    pub finding: Finding,
}

/// Combines multiple detectors into a single scan pipeline.
pub struct ScanPipeline {
    detectors: Vec<Box<dyn Detector>>,
    max_bytes: u64,
}

impl ScanPipeline {
    pub fn new() -> Self {
        Self {
            detectors: Vec::new(),
            max_bytes: 64 * 1024 * 1024,
        }
    }

    /// Register a detector implementation.
    pub fn register(&mut self, detector: Box<dyn Detector>) {
        self.detectors.push(detector);
    }

    /// Override the maximum file size scanned (bytes).
    pub fn with_max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    /// Run every registered detector over the supplied bytes.
    pub fn scan(&self, input: &[u8]) -> Vec<Finding> {
        let mut findings = Vec::new();
        for detector in &self.detectors {
            findings.extend(detector.detect(input));
        }
        findings
    }

    /// Scan a single file, returning path-tagged findings.
    ///
    /// Files larger than `max_bytes` are skipped rather than partially scanned.
    pub fn scan_file(&self, path: &Path) -> std::io::Result<Vec<ScannedFinding>> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.is_file() || metadata.len() > self.max_bytes {
            return Ok(Vec::new());
        }
        let bytes = fs::read(path)?;
        Ok(self
            .scan(&bytes)
            .into_iter()
            .map(|finding| ScannedFinding {
                path: path.to_path_buf(),
                finding,
            })
            .collect())
    }

    /// Recursively scan a directory tree.
    ///
    /// Symbolic links are not followed. I/O errors on individual entries are
    /// returned so callers can decide whether to abort or continue.
    pub fn scan_tree(&self, root: &Path) -> std::io::Result<Vec<ScannedFinding>> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];

        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir)? {
                let entry = entry?;
                let file_type = entry.file_type()?;
                let path = entry.path();
                if file_type.is_dir() {
                    stack.push(path);
                } else if file_type.is_file() {
                    out.extend(self.scan_file(&path)?);
                }
            }
        }
        Ok(out)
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

    #[test]
    fn scan_file_tags_path() {
        let dir = std::env::temp_dir().join("valkyrie-scan-test");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("sample.bin");
        fs::write(&file, b"payload").unwrap();

        let mut pipeline = ScanPipeline::new();
        pipeline.register(Box::new(AlwaysHit));
        let results = pipeline.scan_file(&file).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].path, file);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn oversized_file_is_skipped() {
        let dir = std::env::temp_dir().join("valkyrie-scan-size-test");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("big.bin");
        fs::write(&file, b"1234567890").unwrap();

        let mut pipeline = ScanPipeline::new().with_max_bytes(4);
        pipeline.register(Box::new(AlwaysHit));
        assert!(pipeline.scan_file(&file).unwrap().is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }
}
