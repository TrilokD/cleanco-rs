# Contributing to `cleanco-rs`

Thank you for your interest in contributing to `cleanco-rs`!

## Guiding Principles

1. **Compatibility First**: `cleanco-rs` targets behavioral parity with Python `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`). Changes to normalization, Unicode handling, or term dictionaries must be evaluated against upstream behavior.
2. **Pure Rust Core**: No Python runtime dependency in the core crate.
3. **Minimal Dependencies & Safe Rust**: Avoid unnecessary external crates. `unsafe` code is forbidden (`#![forbid(unsafe_code)]`) unless explicitly approved.
4. **Correctness Before Optimization**: Establish differential test parity against Python `cleanco` v2.3 before optimizing.

## Development Workflow

1. Read `AGENTS.md`, `docs/UPSTREAM.md`, and `docs/COMPATIBILITY.md` before making changes.
2. Make focused changes with unit and integration tests.
3. Run all verification checks before opening a pull request:
   - `cargo fmt --all -- --check`
   - `cargo check --locked`
   - `cargo clippy --locked --all-targets -- -D warnings`
   - `cargo test --locked`
   - `cargo build --locked`
4. Update `CHANGELOG.md` under `[Unreleased]` for user-visible changes.
