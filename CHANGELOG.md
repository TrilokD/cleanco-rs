# Changelog

All notable changes to `cleanco-rs` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-07

### Fixed
- **R-01 (`High`):** Fixed integer overflow (`termsize + 1`) in `custom_basename` (`middle: true`) when `termsize == usize::MAX` ([`src/clean.rs`](src/clean.rs)), validating `termsize == termparts.len()` and using `saturating_sub` / `checked_add`.
- **R-02 (`Medium`):** Fixed canonical combining-mark reordering in `remove_accents` when `NFKD_OVERRIDES_15_1` characters are present ([`src/clean.rs`](src/clean.rs)), splitting only at override boundaries so non-override segments run whole-slice `.nfkd()`.
- **R-03 (`Medium`):** Pinned `unicode-normalization = "=0.1.26"` in [`Cargo.toml`](Cargo.toml) to prevent downstream Unicode 17.0+ NFKD drift.

### Changed
- **R-04 (`Low`):** Updated [`examples/stress_audit.rs`](examples/stress_audit.rs) to cycle over the diverse 2,025-entry `tests/fixtures/normalization.json` corpus and documented Rust vs Python timing harness differences in [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md).
- **R-05 (`Low`):** Switched Linux ARM64 wheel CI ([`.github/workflows/wheels.yml`](.github/workflows/wheels.yml)) to native `ubuntu-24.04-arm` (`test: true`) and explicitly documented `macOS Intel (x86_64)` as build-only.
- Bumped both Rust and Python package versions to `0.1.1` (prepared for release; not yet published).

## [python-v0.1.0] - 2026-12-07

### Added
- **Stage 7 — Python Bindings & PyPI Integration** (published to [PyPI](https://pypi.org/project/cleanco-rs/0.1.0/) and [TestPyPI](https://test.pypi.org/project/cleanco-rs/0.1.0/)):
  - Added isolated PyO3 + Maturin binding crate in [`python/`](python/) (`cleanco-rs` distribution, `cleanco_rs` module, `v0.1.0`, `abi3-py310`, `requires-python >= 3.10`, MSRV `1.85`).
  - Exposed `basename`, `custom_basename`, `prepare_default_terms`, `typesources`, `countrysources`, and `matches` with Python type hints, docstrings, and `py.typed`.
  - Added Python test suite ([`python/tests/test_cleanco_rs.py`](python/tests/test_cleanco_rs.py)) and cross-platform wheel build/test CI ([`.github/workflows/wheels.yml`](.github/workflows/wheels.yml)) for Windows x86_64, Linux x86_64/ARM64, and macOS Intel/Apple Silicon.
  - Added [`docs/PYTHON.md`](docs/PYTHON.md) and [`docs/PYPI_RELEASE.md`](docs/PYPI_RELEASE.md) with measured PyO3 vs Python `cleanco` v2.3 benchmarks, `sdist`/`twine check` verification, and manual TestPyPI/PyPI release steps.

## [0.1.0] - 2026-12-07

### Added
- **Stage 6 — `v0.1.0` Release Preparation**:
  - Added complete Unicode License v3 notice in [`LICENSE-UNICODE`](LICENSE-UNICODE) and updated [`LICENSE`](LICENSE).
  - Updated [`README.md`](README.md) with badges, installation, cleaning/classification examples, measured native Rust benchmarks, Unicode 15.1.0 scope, and attribution.
  - Added [`docs/RELEASE.md`](docs/RELEASE.md) with manual publication steps and draft GitHub release notes.

### Added
- **Stage 5 — Benchmarks & Optimization**:
  - Added MSRV-compatible Criterion benchmarks ([`benches/cleanco_bench.rs`](benches/cleanco_bench.rs)) for single-name latency, batch throughput (2,022 inputs), and classification, plus Python reference benchmark script ([`scripts/bench_python.py`](scripts/bench_python.py)) and report ([`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)).
  - Added ASCII fast paths in [`src/clean.rs`](src/clean.rs) (`remove_accents`, `strip_punct`, and whole-string `folded.nfkd()` when no 15.1 override is present) and `LazyLock`-cached normalized source tables for default `typesources()` / `countrysources()` in [`src/classify.rs`](src/classify.rs), preserving 100% behavioral parity.
  - Completed [`Cargo.toml`](Cargo.toml) metadata (`repository`, `documentation`, `keywords`, `categories`).
  - Updated GitHub Actions CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) to `actions/checkout@v6` (Node.js 24) and added `cargo bench --locked --no-run`.

### Fixed
- Replaced Rust 1.88 `let` chains in [`src/clean.rs`](src/clean.rs) (`E0658`) with Rust 1.85-compatible control flow, verified locally with `rustc 1.85.0` and stable Clippy.

### Added (Earlier in Unreleased)
- **Stage 4 — Compatibility Hardening & Repository Hygiene**:
  - Generated deterministic Unicode 15.1.0 lookup tables ([`src/unicode_15_1.rs`](src/unicode_15_1.rs)) via [`scripts/export_unicode_15_1.py`](scripts/export_unicode_15_1.py) matching Python 3.13 (`Unicode 15.1.0`) for `casefold`, `Mn` category, `\w` word characters, and NFKD overrides, plus Python `str.split()` whitespace semantics (`U+001C..=U+001F`).
  - Restructured generated differential fixtures into deterministic JSON files under `tests/fixtures/` (`prepared_terms.json`, `normalization.json`, `basename.json`, `typesources.json`, `countrysources.json`, `classify.json`) using `serde` / `serde_json` in `[dev-dependencies]`.
  - Added GitHub Actions CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) for Linux, Windows, and macOS plus MSRV `1.85.0` verification.
  - Added [`.gitattributes`](.gitattributes), `rust-version = "1.85"`, and `exclude` rules in [`Cargo.toml`](Cargo.toml).
  - Added regression tests for Georgian Mtavruli, Unicode 15.1.0 vs 16.0 NFKD preservation, Python whitespace separators, and malformed custom prepared terms.

### Changed & Removed
- Removed `unicode-casefold` and `unicode-general-category` runtime dependencies from [`Cargo.toml`](Cargo.toml), leaving `unicode-normalization = "0.1.26"` as the sole runtime dependency.
- Hardened `custom_basename` in [`src/clean.rs`](src/clean.rs) to safely ignore malformed custom term entries (`termsize == 0` or `termparts.len() != termsize`) without panicking.

### Added (Earlier in Unreleased)
- **Stage 3 — Classification APIs**:
  - Implemented `typesources`, `countrysources`, and `matches` in [`src/classify.rs`](src/classify.rs) and re-exported them from [`src/lib.rs`](src/lib.rs), with `LazyLock` caching for default type and country sources.
  - Extended [`scripts/generate_fixtures.py`](scripts/generate_fixtures.py) with `TYPESOURCES_FIXTURE` (203 entries), `COUNTRYSOURCES_FIXTURE` (417 entries), and `CLASSIFY_FIXTURES` (2,584 inputs).
  - Added Stage 3 differential and unit tests in [`tests/stage3_classify.rs`](tests/stage3_classify.rs) covering all 16 organization types, all 67 country keys, duplicate/ambiguous matches, multi-word/punctuation quirks, custom sources, and executable doc-tests.
- **Stage 2 — Core Cleaning Algorithms**:
  - Implemented `CleanOptions`, `default_terms` (cached via `std::sync::LazyLock`), `custom_basename`, `basename_with`, and `basename` in [`src/clean.rs`](src/clean.rs) and re-exported them from [`src/lib.rs`](src/lib.rs).
  - Added executable Rust doc-tests and ported all upstream `tests/test_cleanname.py` cases plus 6,050 differential `basename` fixtures (covering `tests/companies.csv`, all 8 flag combinations, all 321 unique terms in prefix/middle/suffix/standalone positions, and 500 seeded randomized inputs) in [`tests/stage2_cleaning.rs`](tests/stage2_cleaning.rs).
  - Added `Pc` connector punctuation regression test in [`tests/stage1_parity.rs`](tests/stage1_parity.rs).

### Fixed
- Restricted `is_python_word_char` in [`src/clean.rs`](src/clean.rs) so only ASCII `_` (`U+005F`) matches `\w` among `Pc` connector punctuation, matching Python `re.UNICODE` semantics (excluding `U+203F`, `U+FF3F`, etc.).

### Added (Earlier in Unreleased)
- **Stage 1 — Term Data & Unicode Normalization Core**:
  - Reproducible Python export script ([`scripts/export_upstream_data.py`](scripts/export_upstream_data.py)) generating [`src/termdata.rs`](src/termdata.rs) from pinned `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`): 16 organization types (203 entries), 67 country keys (417 entries), and 172 `NON_NFKD_MAP` mappings.
  - Unicode normalization and term preparation in [`src/clean.rs`](src/clean.rs): `remove_accents`, `normalized`, `strip_punct`, `strip_tail`, `get_unique_terms`, `prepare_terms`, and `prepare_default_terms` (321 prepared unique terms).
  - Differential fixture generator ([`scripts/generate_fixtures.py`](scripts/generate_fixtures.py)) and Stage 1 parity/unit test suite ([`tests/stage1_parity.rs`](tests/stage1_parity.rs)) verifying 321 prepared terms and 2,017 normalization/stripping fixtures against Python `cleanco` v2.3.
  - Minimal dependencies: `unicode-casefold`, `unicode-general-category`, `unicode-normalization`.
- **Stage 0 — Repository Initialization**:
  - Cargo library crate (`cleanco-rs`, Rust edition 2024, `#![forbid(unsafe_code)]`).
  - Upstream v2.3 audit (`docs/UPSTREAM.md`), compatibility specification (`docs/COMPATIBILITY.md`), and staged roadmap (`docs/ROADMAP.md`).
  - Project governance and documentation (`AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `LICENSE`, `.gitignore`).
