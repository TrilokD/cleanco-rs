# `cleanco-rs`

An unofficial, compatibility-first, native Rust port of the Python [`cleanco`](https://github.com/psolin/cleanco) library for cleaning and classifying organization/company names.

> **Disclaimer:** `cleanco-rs` is an **unofficial** port and is not affiliated with or endorsed by the upstream `cleanco` authors.

## Target Compatibility

- **Upstream Repository:** <https://github.com/psolin/cleanco>
- **Target Version:** `cleanco` v2.3 (commit `6567188f77e979edc2ea627b04d339144c9c02ae`)
- **Status:** Stage 0 — Repository initialization and upstream audit complete. Normalization and classification algorithms are not yet implemented.

## Design Goals

- **Pure Rust core** with no Python runtime dependency.
- **Functional parity before optimization** — exact match with `cleanco` v2.3 Unicode normalization, punctuation stripping, term ordering, and classification semantics.
- **Minimal dependencies** and **safe Rust** (`#![forbid(unsafe_code)]`).
- **Deterministic results** across platforms and runs.

## Documentation

- [`AGENTS.md`](AGENTS.md) — Architecture, development rules, compatibility requirements, and verification procedures.
- [`docs/UPSTREAM.md`](docs/UPSTREAM.md) — Upstream v2.3 audit (files, dictionaries, tests, dependencies, licensing).
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — API parity specification and edge cases.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — Staged development plan.

## Upstream Attribution & License

`cleanco-rs` is licensed under the MIT License (see [`LICENSE`](LICENSE)), preserving the upstream copyright notice of Paul Solin (`cleanco`, MIT License).
