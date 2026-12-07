use cleanco_rs::{
    CleanOptions, basename, basename_with, countrysources, matches, remove_accents, typesources,
};
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

fn load_batch_inputs() -> Vec<String> {
    let rows: Vec<(String, String, String, String)> =
        serde_json::from_str(include_str!("../tests/fixtures/normalization.json"))
            .expect("valid normalization.json");
    rows.into_iter().map(|(s, _, _, _)| s).collect()
}

fn bench_cleaning(c: &mut Criterion) {
    let mut group = c.benchmark_group("cleaning");
    group.bench_function("basename_ascii_suffix", |b| {
        b.iter(|| basename(black_box("Some Big Pharma, LLC")));
    });
    group.bench_function("basename_unicode_suffix", |b| {
        b.iter(|| basename(black_box("Łoś spółka z o.o.")));
    });
    group.bench_function("basename_with_all_flags", |b| {
        b.iter(|| {
            basename_with(
                black_box("Oy Hello Pty. Ltd. World Ab"),
                CleanOptions::all(),
            )
        });
    });
    group.bench_function("remove_accents_ascii", |b| {
        b.iter(|| remove_accents(black_box("Some Big Pharma, LLC")));
    });
    group.bench_function("remove_accents_unicode", |b| {
        b.iter(|| remove_accents(black_box("Säätämö Straße Łoś ОАО")));
    });
    group.finish();
}

fn bench_classification(c: &mut Criterion) {
    let ts = typesources();
    let cs = countrysources();
    let mut group = c.benchmark_group("classify");
    group.bench_function("matches_typesources", |b| {
        b.iter(|| matches(black_box("Some Big Pharma, LLC"), ts));
    });
    group.bench_function("matches_countrysources", |b| {
        b.iter(|| matches(black_box("MyCompany Ltd"), cs));
    });
    group.finish();
}

fn bench_batch(c: &mut Criterion) {
    let inputs = load_batch_inputs();
    let ts = typesources();
    let cs = countrysources();

    let mut group = c.benchmark_group("batch");
    group.throughput(Throughput::Elements(inputs.len() as u64));

    group.bench_function("batch_basename_2022", |b| {
        b.iter(|| {
            for s in &inputs {
                black_box(basename(black_box(s)));
            }
        });
    });
    group.bench_function("batch_matches_typesources_2022", |b| {
        b.iter(|| {
            for s in &inputs {
                black_box(matches(black_box(s), ts));
            }
        });
    });
    group.bench_function("batch_matches_countrysources_2022", |b| {
        b.iter(|| {
            for s in &inputs {
                black_box(matches(black_box(s), cs));
            }
        });
    });
    group.finish();
}

criterion_group!(benches, bench_cleaning, bench_classification, bench_batch);
criterion_main!(benches);
