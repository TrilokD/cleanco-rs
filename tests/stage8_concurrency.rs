use std::sync::{Arc, Barrier};
use std::thread;

use cleanco_rs::{
    CleanOptions, basename, basename_with, countrysources, default_terms, matches, typesources,
};

#[test]
fn concurrent_lazylock_init_and_multi_thread_parity() {
    let inputs = Arc::new(vec![
        "Some Big Pharma, LLC",
        "Oy Hello Pty. Ltd. World Ab",
        "Łoś spółka z o.o.",
        "Säätämö Straße GmbH & Co. KG!",
        "MyCompany Ltd",
        "ОАО Новороссийский морской торговый порт",
        "Acme Inc",
        "",
    ]);

    let expected_clean: Vec<String> = inputs.iter().map(|s| basename(s)).collect();
    let expected_all: Vec<String> = inputs
        .iter()
        .map(|s| basename_with(s, CleanOptions::all()))
        .collect();
    let expected_types: Vec<Vec<&'static str>> =
        inputs.iter().map(|s| matches(s, typesources())).collect();
    let expected_countries: Vec<Vec<&'static str>> = inputs
        .iter()
        .map(|s| matches(s, countrysources()))
        .collect();

    for thread_count in [1usize, 2, 4, 8, 16, 32] {
        let barrier = Arc::new(Barrier::new(thread_count));
        let mut handles = Vec::with_capacity(thread_count);

        for _ in 0..thread_count {
            let b = Arc::clone(&barrier);
            let data = Arc::clone(&inputs);
            let exp_clean = expected_clean.clone();
            let exp_all = expected_all.clone();
            let exp_types = expected_types.clone();
            let exp_countries = expected_countries.clone();

            handles.push(thread::spawn(move || {
                b.wait();
                assert_eq!(default_terms().len(), 321);
                let ts = typesources();
                let cs = countrysources();
                for idx in 0..data.len() {
                    let s = data[idx];
                    assert_eq!(basename(s), exp_clean[idx]);
                    assert_eq!(basename_with(s, CleanOptions::all()), exp_all[idx]);
                    assert_eq!(matches(s, ts), exp_types[idx]);
                    assert_eq!(matches(s, cs), exp_countries[idx]);
                }
            }));
        }

        for h in handles {
            h.join().expect("worker thread must not panic");
        }
    }
}

#[test]
fn bounded_1mib_input_stress_does_not_panic_or_hang() {
    let mut big_ascii = "Acme ".repeat(200_000);
    big_ascii.push_str("GmbH & Co. KG!!!");
    assert!(big_ascii.len() > 1_000_000);
    let cleaned = basename(&big_ascii);
    assert!(cleaned.ends_with("Acme"));

    let big_unicode = "Säätämö Łoś ".repeat(70_000);
    assert!(big_unicode.len() > 1_000_000);
    let _ = basename_with(&big_unicode, CleanOptions::all());
    let _ = matches(&big_unicode, typesources());
}
