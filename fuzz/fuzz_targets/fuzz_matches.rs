#![no_main]

use cleanco_rs::{countrysources, matches, typesources};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = matches(s, typesources());
        let _ = matches(s, countrysources());
        let custom = [(s, s), ("Custom", "ltd")];
        let _ = matches(s, &custom);
    }
});
