#![no_main]

use libfuzzer_sys::fuzz_target;
use valkyrie_rules::{Rule, RuleSet};
use valkyrie_core::Severity;

fuzz_target!(|data: &[u8]| {
    // Fuzz the rule matcher over arbitrary byte input. The needle is fixed so
    // the parser/matcher path is exercised deterministically.
    let rules = RuleSet::new(vec![Rule::new("FUZZ-1", b"skeleton", Severity::Low)]);
    let _ = rules.detect(data);
});
