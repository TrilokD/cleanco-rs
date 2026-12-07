# Roadmap — `cleanco-rs`

All planned `v0.1.0` stages (Stages 0–7) are **complete**, and both the native Rust crate (`cleanco-rs` `v0.1.0` on crates.io) and Python package (`cleanco-rs` `0.1.0` on PyPI) are published.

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

## Stage 2 — `basename` & `custom_basename` (Complete)
- Implement `custom_basename` (suffix, prefix, middle), `basename_with`, `basename`, `CleanOptions`, and `default_terms` (`LazyLock` cache) with exact v2.3 semantics.
- Port all upstream `tests/test_cleanname.py` cases to Rust tests.
- Build a differential test suite comparing `cleanco-rs` against Python `cleanco` v2.3 on `tests/companies.csv`, all flag combinations, all 321 terms in all positions, and seeded randomized inputs.

## Stage 3 — Classification (`typesources`, `countrysources`, `matches`) (Complete)
- Implement `typesources`, `countrysources`, and `matches` with exact v2.3 ordering, character-length sorting, and duplicate-preserving matching semantics.
- Add unit and differential tests for classification parity across all 16 types, 67 countries, `tests/companies.csv`, custom sources, and randomized inputs.

## Stage 4 — Compatibility Hardening & Repository Hygiene (Complete)
- Pin Unicode 15.1.0 tables (`casefold`, `Mn`, `\w`, NFKD overrides) and Python whitespace semantics (`0` diffs across 1,112,064 Unicode scalar values).
- Restructure generated fixtures into JSON files under `tests/fixtures/`.
- Harden `custom_basename` against malformed custom terms.
- Add GitHub Actions CI (Linux, Windows, macOS + MSRV `1.85.0`), `.gitattributes`, and `cargo package --list` hygiene.

## Stage 5 — Benchmarks & Optimization (Complete)
- Add MSRV-compatible Criterion benchmarks (`benches/cleanco_bench.rs`) and reproducible Python reference benchmarks (`scripts/bench_python.py`), documented in `docs/BENCHMARKS.md`.
- Add parity-safe ASCII fast paths in `remove_accents`/`strip_punct` and cached normalized default sources in `classify`.
- Fix Rust 1.85 MSRV compatibility (`let` chains -> 1.85 control flow) and upgrade GitHub Actions to `actions/checkout@v6` (Node.js 24).
- Ergonomic Rust API wrappers (while keeping v2.3-compatible defaults).
- Benchmarks (Criterion) and zero-allocation / precomputed-term optimizations that preserve 100% behavioral parity.
- Comprehensive rustdoc examples and CI workflow.

## Stage 6 — `v0.1.0` Release Preparation (Complete)
- Audit public APIs, rustdoc (`RUSTDOCFLAGS="-D warnings"`), `Cargo.toml` metadata, and MIT + Unicode License v3 notices.
- Prepare `README.md`, `CHANGELOG.md` (`v0.1.0`), and `docs/RELEASE.md` with manual publication checklist and draft release notes.
- Verify `cargo package --list`, `cargo package`, and `cargo publish --dry-run`.

## Stage 7 — Python Bindings & PyPI Integration (Complete)
- Add isolated PyO3 + Maturin crate in `python/` (`cleanco-rs` distribution, `cleanco_rs` import, `abi3-py310`, `v0.1.0`).
- Verify `basename`, `custom_basename`, `prepare_default_terms`, `typesources`, `countrysources`, and `matches` against upstream `tests/test_cleanname.py` and JSON differential fixtures in a clean venv.
- Configure cross-platform wheel CI (`.github/workflows/wheels.yml`) and document Python usage & binding benchmarks in `docs/PYTHON.md`.

## Deferred (Post-1.0 / Separate Crates)
- Parallel batch processing helpers.
- Opt-in term dictionary fixes beyond upstream v2.3.
