#![no_main]

use cleanco_rs::{CleanOptions, basename, basename_with};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    let flags = data[0];
    if let Ok(s) = std::str::from_utf8(&data[1..]) {
        let _ = basename(s);
        let opts = CleanOptions {
            suffix: (flags & 1) != 0,
            prefix: (flags & 2) != 0,
            middle: (flags & 4) != 0,
        };
        let _ = basename_with(s, opts);
    }
});
