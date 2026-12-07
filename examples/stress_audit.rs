use std::hint::black_box;
use std::time::Instant;

use cleanco_rs::{CleanOptions, basename, basename_with, countrysources, matches, typesources};

fn load_diverse_inputs() -> Vec<String> {
    let rows: Vec<(String, String, String, String)> =
        serde_json::from_str(include_str!("../tests/fixtures/normalization.json"))
            .expect("valid normalization.json");
    rows.into_iter().map(|(s, _, _, _)| s).collect()
}

fn main() {
    let seed_names = load_diverse_inputs();
    println!("stress_diverse_corpus_len={}", seed_names.len());

    let ts = typesources();
    let cs = countrysources();

    for count in [10_000usize, 100_000, 1_000_000, 10_000_000] {
        let t0 = Instant::now();
        for i in 0..count {
            let s = &seed_names[i % seed_names.len()];
            black_box(basename(black_box(s)));
        }
        let elapsed = t0.elapsed();
        let throughput = count as f64 / elapsed.as_secs_f64();
        println!(
            "stress_basename count={count} elapsed_ms={:.2} throughput_elem_s={:.0}",
            elapsed.as_secs_f64() * 1000.0,
            throughput
        );
    }

    for count in [10_000usize, 100_000, 1_000_000] {
        let t0 = Instant::now();
        for i in 0..count {
            let s = &seed_names[i % seed_names.len()];
            black_box(matches(black_box(s), ts));
            black_box(matches(black_box(s), cs));
        }
        let elapsed = t0.elapsed();
        let throughput = (count * 2) as f64 / elapsed.as_secs_f64();
        println!(
            "stress_classify_both count={count} elapsed_ms={:.2} calls_per_s={:.0}",
            elapsed.as_secs_f64() * 1000.0,
            throughput
        );
    }

    let mut big_ascii = "Acme ".repeat(209_700);
    big_ascii.push_str("GmbH & Co. KG!!!");
    let t0 = Instant::now();
    let res = basename(black_box(&big_ascii));
    let elapsed = t0.elapsed();
    println!(
        "stress_1mib_ascii bytes={} out_bytes={} elapsed_ms={:.2}",
        big_ascii.len(),
        res.len(),
        elapsed.as_secs_f64() * 1000.0
    );

    let big_unicode = "Säätämö Łoś ".repeat(65_000);
    let t1 = Instant::now();
    let res_u = basename_with(black_box(&big_unicode), CleanOptions::all());
    let elapsed_u = t1.elapsed();
    println!(
        "stress_1mib_unicode bytes={} out_bytes={} elapsed_ms={:.2}",
        big_unicode.len(),
        res_u.len(),
        elapsed_u.as_secs_f64() * 1000.0
    );

    let big_terms = "Oy ".repeat(349_525);
    let t2 = Instant::now();
    let res_t = basename_with(black_box(&big_terms), CleanOptions::all());
    let elapsed_t = t2.elapsed();
    println!(
        "stress_1mib_repeated_terms bytes={} out_bytes={} elapsed_ms={:.2}",
        big_terms.len(),
        res_t.len(),
        elapsed_t.as_secs_f64() * 1000.0
    );
}
