#![no_main]

use libfuzzer_sys::fuzz_target;
use valkyrie_rules::RuleSet;

const FUZZ_RULES: &str = r#"
    rule FuzzSkeleton {
        strings:
            $a = "skeleton"
        condition:
            any of them
    }
"#;

fuzz_target!(|data: &[u8]| {
    // Fuzz the real yara-x backed matcher over arbitrary byte input.
    if let Ok(set) = RuleSet::from_source(FUZZ_RULES) {
        let _ = set.detect(data);
    }
});
