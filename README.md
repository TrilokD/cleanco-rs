# `cleanco-rs`

An unofficial, compatibility-first, native Rust port of the Python [`cleanco`](https://github.com/psolin/cleanco) library for cleaning and classifying organization/company names.

> **Disclaimer:** `cleanco-rs` is an **unofficial** port and is not affiliated with or endorsed by the upstream `cleanco` authors.

## Target Compatibility

- **Upstream Repository:** <https://github.com/psolin/cleanco>
- **Target Version:** `cleanco` v2.3 (commit `6567188f77e979edc2ea627b04d339144c9c02ae`)
- **Unicode Compatibility:** Pinned to Unicode 15.1.0 (matching Python 3.13)
- **MSRV:** Rust `1.85` (Rust 2024 edition)
- **Status:** Stage 5 — Compatibility-verified (`cleanco` v2.3, Unicode 15.1.0), MSRV `1.85` verified, Criterion benchmarks and parity-safe hot-path optimizations complete. Python bindings and batch processing remain deferred.

## Usage

```rust
use cleanco_rs::{CleanOptions, basename, basename_with, countrysources, matches, typesources};

assert_eq!(basename("Some Big Pharma, LLC"), "Some Big Pharma");
assert_eq!(
    basename_with("Oy Hello World Ab", CleanOptions::all()),
    "Hello World"
);
assert_eq!(
    matches("Some Big Pharma, LLC", typesources()),
    vec!["Limited Liability Company"]
);
assert_eq!(
    matches("MyCompany Ltd", countrysources()),
    vec![
        "Hong Kong",
        "Israel",
        "New Zealand",
        "Pakistan",
        "United Kingdom",
        "United States of America",
    ]
);
```

## Comparison with Existing Rust Crates

- **`aat-company`**: An existing Rust crate for company name cleaning/normalization. `cleanco-rs` differs by targeting **strict behavioral compatibility with Python `cleanco` v2.3**—preserving its exact Unicode normalization pipeline (`casefold` -> `NFKD` -> `Mn` removal -> `NON_NFKD_MAP`), legal term dictionaries (`terms_by_type`, `terms_by_country`), deterministic term ordering, and classification semantics so users migrating from Python `cleanco` get identical results.

## Design Goals

- **Pure Rust core** with no Python runtime dependency.
- **Functional parity before optimization** — exact match with `cleanco` v2.3 Unicode normalization, punctuation stripping, term ordering, and classification semantics.
- **Minimal dependencies** and **safe Rust** (`#![forbid(unsafe_code)]`).
- **Deterministic results** across platforms and runs.

## Documentation

- [`AGENTS.md`](AGENTS.md) — Architecture, development rules, compatibility requirements, and verification procedures.
- [`docs/UPSTREAM.md`](docs/UPSTREAM.md) — Upstream v2.3 audit (files, dictionaries, tests, dependencies, licensing).
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — API parity specification and edge cases.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) — Measured Criterion vs Python `cleanco` v2.3 benchmarks and reproducibility guide.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — Staged development plan.

## Upstream Attribution & License

`cleanco-rs` is licensed under the MIT License (see [`LICENSE`](LICENSE)), preserving the upstream copyright notice of Paul Solin (`cleanco`, MIT License).
