#![no_main]

use cleanco_rs::{CleanOptions, custom_basename};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }
    let flags = data[0];
    let term_size = usize::from(data[1] % 5);
    if let Ok(s) = std::str::from_utf8(&data[2..]) {
        let parts: Vec<String> = s.split_whitespace().take(3).map(str::to_owned).collect();
        let malformed_terms = vec![
            (term_size, parts),
            (0, vec![]),
            (1, vec![]),
            (2, vec!["ltd".to_owned()]),
        ];
        let opts = CleanOptions {
            suffix: (flags & 1) != 0,
            prefix: (flags & 2) != 0,
            middle: (flags & 4) != 0,
        };
        let _ = custom_basename(s, &malformed_terms, opts);
    }
});
