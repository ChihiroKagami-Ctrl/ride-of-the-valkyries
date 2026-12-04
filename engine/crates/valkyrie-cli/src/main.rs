//! Valkyrie CLI — scan a file or directory tree with compiled YARA rules.
//!
//! Usage:
//!   valkyrie-cli <rules.yar> <path>
//!
//! SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use valkyrie_rules::RuleSet;
use valkyrie_scanner::ScanPipeline;

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("usage: valkyrie-cli <rules.yar> <path>".to_string());
    }

    let rules_path = PathBuf::from(&args[1]);
    let target = PathBuf::from(&args[2]);

    let source =
        fs::read_to_string(&rules_path).map_err(|e| format!("cannot read rules file: {e}"))?;
    let rule_set = RuleSet::from_source(&source)?;

    let mut pipeline = ScanPipeline::new();
    pipeline.register(Box::new(rule_set));

    let results = if target.is_dir() {
        pipeline.scan_tree(&target)
    } else {
        pipeline.scan_file(&target)
    }
    .map_err(|e| format!("scan failed: {e}"))?;

    if results.is_empty() {
        println!("clean: no findings");
    } else {
        for result in results {
            println!(
                "{}: {} [{}] {}",
                result.path.display(),
                result.finding.rule_id,
                result.finding.severity,
                result.finding.summary
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
