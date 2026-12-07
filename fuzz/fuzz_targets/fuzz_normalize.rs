#![no_main]

use cleanco_rs::{normalized, prepare_terms, remove_accents, strip_punct, strip_tail};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = remove_accents(s);
        let _ = normalized(s);
        let _ = strip_punct(s);
        let _ = strip_tail(s);
        let tokens: Vec<&str> = s.split_whitespace().collect();
        let _ = prepare_terms(tokens);
    }
});
