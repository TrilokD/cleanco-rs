# Release Procedure — `cleanco-rs` `v0.1.0`

This document describes the manual steps for publishing `cleanco-rs` `v0.1.0` to crates.io and creating the corresponding GitHub release.

## Pre-Release Verification Checklist

Run all checks on a clean working tree before tagging or publishing:

```sh
cargo fmt --all -- --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --release
cargo +1.85.0 test --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo package --list
cargo package --locked
cargo publish --dry-run --locked
```

## Automated Release & Maintenance

### Trusted Publishing (`.github/workflows/release.yml`)

Releases are automated via OIDC Trusted Publishing (zero stored API tokens or passwords):

- **Triggers:**
  - Pushing a unified `vX.Y.Z` tag (publishes both `crates.io` and `TestPyPI` -> `PyPI`).
  - Manual `workflow_dispatch` (defaults to `dry_run: true` for build + artifact validation without publishing). Live publication via `workflow_dispatch` is restricted to `refs/heads/main`, requires `dry_run: false` and `confirm_release: true`, and requires an exact `version` matching all four manifests (`Cargo.toml`, `python/Cargo.toml`, `python/pyproject.toml`, `python/python/cleanco_rs/__init__.py`).
  - Normal branch pushes and pull requests cannot trigger publication.
- **Reliability & Recovery Controls:**
  - `concurrency` (`release-${{ inputs.version || github.ref_name }}`, `cancel-in-progress: false`) prevents concurrent releases for the same version.
  - Partial publication recovery: if `crates.io` succeeds and `PyPI` fails, re-run `workflow_dispatch` on `main` with `target: pypi-only`, `dry_run: false`, `confirm_release: true`. If `TestPyPI` already contains the version, `publish-testpypi` is skipped and `verify-testpypi-install` -> `publish-pypi` proceeds.
- **Security Controls:**
  - All third-party actions are pinned to verified commit SHAs.
  - Top-level `permissions: contents: read`; `id-token: write` is granted **only** to `publish-crates-io`, `publish-testpypi`, and `publish-pypi`.
  - Pre-publish checks block duplicate publication if the version already exists on the target registry (`crates.io` or `PyPI`).
  - All Rust tests (debug, release, MSRV `1.85.0`), Clippy, rustdoc, `cargo package --locked`, and `cargo publish --dry-run --locked` must pass before publishing.
- **crates.io Trusted Publisher Settings:**
  - **Repository owner:** `TrilokD`
  - **Repository name:** `cleanco-rs`
  - **Workflow filename:** `release.yml`
  - **Environment:** `crates-io` (create this environment in GitHub **Settings -> Environments**; recommended: require manual reviewer approval and restrict to `v*.*.*` tags / `main`).

### Weekly Maintenance Automation

- **Security & License Audit (`.github/workflows/security-audit.yml`):** Runs weekly on Mondays (`17 4 * * 1`) and via `workflow_dispatch`, executing `cargo audit` on `Cargo.lock` and `python/Cargo.lock` plus `cargo deny check`.
- **Bounded Fuzzing (`.github/workflows/fuzz.yml`):** Runs weekly on Sundays (`37 5 * * 0`) and via `workflow_dispatch`, executing `cargo +nightly fuzz run` for 60s on all 4 fuzz targets (`fuzz_basename`, `fuzz_custom_basename`, `fuzz_matches`, `fuzz_normalize`).
- **Dependabot (`.github/dependabot.yml`):** Opens weekly Cargo dependency PRs for `/`, `/python`, and `/fuzz` (ignoring `unicode-normalization`, which is intentionally pinned to `=0.1.26` for Unicode 15.1.0 parity), plus GitHub Actions updates for `/`.

---

## Manual Publication Steps (Fallback)

1. **Commit and push** the `v0.1.0` release preparation changes to `main` and confirm all GitHub Actions CI jobs (`ubuntu-latest`, `windows-latest`, `macos-latest`, and `msrv` `1.85.0`) pass.
2. **Authenticate Cargo** locally (via `cargo login` in an interactive terminal; never store or commit tokens in the repository).
3. **Publish to crates.io**:
   ```sh
   cargo publish --locked
   ```
4. **Create and push the Git tag**:
   ```sh
   git tag -a v0.1.0 -m "cleanco-rs v0.1.0"
   git push origin v0.1.0
   ```
5. **Create the GitHub Release** for tag `v0.1.0` using the draft release notes below.

---

## Draft GitHub Release Notes (`v0.1.0`)

### `cleanco-rs` v0.1.0

Initial public release of `cleanco-rs`, an unofficial, compatibility-first, native Rust port of Python [`cleanco`](https://github.com/psolin/cleanco) targeting **v2.3** (`6567188f77e979edc2ea627b04d339144c9c02ae`).

#### Highlights
- **Core Cleaning APIs:** `basename`, `basename_with`, `custom_basename`, `CleanOptions`, `default_terms`, `prepare_default_terms`, `prepare_terms`, `remove_accents`, `normalized`, `strip_punct`, and `strip_tail`.
- **Classification APIs:** `typesources`, `countrysources`, and `matches` matching upstream `cleanco` v2.3 ordering, character-length sorting, and duplicate-preserving behavior.
- **Embedded Upstream Data:** 16 organization types (203 entries), 67 country keys (417 entries), 321 unique prepared terms, and 172 `NON_NFKD_MAP` mappings.
- **Unicode 15.1.0 Parity:** Pinned Unicode 15.1.0 tables (`CASEFOLD_15_1`, `MN_RANGES_15_1`, `WORD_RANGES_15_1`, `NFKD_OVERRIDES_15_1`) and Python `str.split()` whitespace semantics (`0` differences across all 1,112,064 non-surrogate single scalar values, 16 combining-mark reordering sequences, and 10,673 differential fixtures).
- **Safety & Dependencies:** `#![forbid(unsafe_code)]`, Rust edition 2024, MSRV `1.85`, no Python runtime dependency, and a single runtime crate (`unicode-normalization`).
- **Native Rust Performance:** Measured **21x–49x** faster cleaning and **295x–606x** faster classification vs Python `cleanco` v2.3 (see `docs/BENCHMARKS.md`).
