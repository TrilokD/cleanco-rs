# Roadmap — `cleanco-rs`

## Stage 0 — Upstream Audit & Repository Initialization (Complete)
- Verify toolchain (Rust, Cargo, Python, Git) and crate/package name availability (`cleanco-rs`).
- Pin upstream `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`) and run upstream Python tests.
- Initialize Cargo library crate (Rust edition 2024, `#![forbid(unsafe_code)]`).
- Establish documentation (`AGENTS.md`, `README.md`, `CHANGELOG.md`, `LICENSE`, `CONTRIBUTING.md`, `docs/UPSTREAM.md`, `docs/COMPATIBILITY.md`, `docs/ROADMAP.md`).

## Stage 1 — Term Data & Unicode Normalization Core (Complete)
- Embed `terms_by_type`, `terms_by_country`, and `NON_NFKD_MAP` from `cleanco` v2.3 via reproducible export script.
- Implement `remove_accents` / `normalized` (`casefold` + `NFKD` + `Mn` removal + `NON_NFKD_MAP`).
- Implement `strip_punct` and `strip_tail` (Unicode-aware `[^\.\w]+$`).
- Implement `prepare_default_terms` with deterministic ordering.
- Add unit and differential tests verifying term counts, `NON_NFKD_MAP` coverage, and normalization parity.

## Stage 2 — `basename` & `custom_basename` (Next)
- Implement `custom_basename` (suffix, prefix, middle) and `basename` with exact v2.3 semantics.
- Port all 7 upstream `tests/test_cleanname.py` cases to Rust tests.
- Build a differential test harness comparing `cleanco-rs` against Python `cleanco` v2.3 on `tests/companies.csv` and edge-case corpora.

## Stage 3 — Classification (`typesources`, `countrysources`, `matches`)
- Implement `typesources`, `countrysources`, and `matches` with exact v2.3 ordering and matching semantics.
- Add unit and differential tests for classification parity.

## Stage 4 — Public API Polish, Benchmarks & Optimization
- Ergonomic Rust API wrappers (while keeping v2.3-compatible defaults).
- Benchmarks (Criterion) and zero-allocation / precomputed-term optimizations that preserve 100% behavioral parity.
- Comprehensive rustdoc examples and CI workflow.

## Deferred (Post-1.0 / Separate Crates)
- Python bindings (PyO3) as a separate binding crate/package.
- Parallel batch processing helpers.
- Opt-in term dictionary fixes beyond upstream v2.3.
