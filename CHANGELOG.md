# Changelog

All notable changes to `cleanco-rs` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Stage 1 — Term Data & Unicode Normalization Core**:
  - Reproducible Python export script ([`scripts/export_upstream_data.py`](scripts/export_upstream_data.py)) generating [`src/termdata.rs`](src/termdata.rs) from pinned `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`): 16 organization types (203 entries), 67 country keys (417 entries), and 172 `NON_NFKD_MAP` mappings.
  - Unicode normalization and term preparation in [`src/clean.rs`](src/clean.rs): `remove_accents`, `normalized`, `strip_punct`, `strip_tail`, `get_unique_terms`, `prepare_terms`, and `prepare_default_terms` (321 prepared unique terms).
  - Differential fixture generator ([`scripts/generate_fixtures.py`](scripts/generate_fixtures.py)) and Stage 1 parity/unit test suite ([`tests/stage1_parity.rs`](tests/stage1_parity.rs)) verifying 321 prepared terms and 2,017 normalization/stripping fixtures against Python `cleanco` v2.3.
  - Minimal dependencies: `unicode-casefold`, `unicode-general-category`, `unicode-normalization`.
- **Stage 0 — Repository Initialization**:
  - Cargo library crate (`cleanco-rs`, Rust edition 2024, `#![forbid(unsafe_code)]`).
  - Upstream v2.3 audit (`docs/UPSTREAM.md`), compatibility specification (`docs/COMPATIBILITY.md`), and staged roadmap (`docs/ROADMAP.md`).
  - Project governance and documentation (`AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `LICENSE`, `.gitignore`).
