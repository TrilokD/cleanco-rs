# AGENTS.md — `cleanco-rs`

Guidance for AI agents and human contributors working on `cleanco-rs`.

## Project Overview

`cleanco-rs` is an unofficial, compatibility-first, native Rust port of Python [`cleanco`](https://github.com/psolin/cleanco) targeting **v2.3** (`6567188f77e979edc2ea627b04d339144c9c02ae`).

## Architecture & Module Plan

The crate is a pure Rust library (`src/lib.rs`, Rust edition 2024, MSRV `1.85`) with `#![forbid(unsafe_code)]`:

- `termdata`: Embedded static dictionaries (`TERMS_BY_TYPE`, `TERMS_BY_COUNTRY`) and `NON_NFKD_MAP` matching upstream `cleanco/termdata.py` and `cleanco/non_nfkd_map.py`.
- `unicode_15_1`: Generated Unicode 15.1.0 tables (`CASEFOLD_15_1`, `MN_RANGES_15_1`, `WORD_RANGES_15_1`, `NFKD_OVERRIDES_15_1`) matching Python 3.13.
- `clean`: Unicode normalization (`casefold` + NFKD + `Mn` removal + `NON_NFKD_MAP`), punctuation stripping, tail stripping, term preparation, `custom_basename`, `basename_with`, and `basename`.
- `classify`: `typesources`, `countrysources`, and `matches`.
- `python/` (separate Cargo workspace): PyO3 + Maturin Python binding crate (`cleanco-rs-py` -> `cleanco_rs` Python module), isolated from the root Rust crate and excluded from crates.io packaging.

## Engineering Constraints

1. **Pure Rust Core**: No Python runtime dependency in the library crate.
2. **Functional Parity Before Optimization**: Match upstream v2.3 behavior exactly—including Unicode edge cases, punctuation handling, deterministic term sorting, and known upstream quirks—before optimizing.
3. **Preserve Upstream Semantics**:
   - Preserve `cleanco` v2.3 `termdata.py` entries verbatim (including typos/quirks such as `'Columbia'`, `'Luxemborg'`, `' i/s'`, `'veř. obch. spol.'`, etc. unless an explicit opt-in mode is added later).
   - Preserve Unicode normalization order: `casefold` -> `NFKD` -> filter out `Mn` (nonspacing marks) -> `NON_NFKD_MAP`.
   - Preserve deterministic sorting of prepared terms: `(-token_count, lexicographical_asc)`.
4. **Minimal Dependencies**: Prefer `std` and small, well-audited Unicode crates (`unicode-normalization`, etc. when needed in Stage 1) over heavy regex/NLP frameworks if avoidable, or justify each dependency carefully.
5. **No `unsafe` Rust**: `#![forbid(unsafe_code)]` is enforced at the crate root unless explicitly approved.
6. **Deferred Scope**: Python bindings (PyO3), parallel processing, and extra heuristics/features are deferred until core parity is verified.
7. **Honest Reporting**: Never fabricate test results, benchmarks, or compatibility claims.

## Verification Procedures

Run all of the following commands after any code or manifest change:

```sh
cargo fmt --all -- --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

When differential testing against Python `cleanco` v2.3 is active (Stage 1+), run tests against the pinned upstream commit (`6567188f77e979edc2ea627b04d339144c9c02ae`) rather than `master` (which has post-2.3 changes).
