# `cleanco-rs`

[![CI](https://github.com/TrilokD/cleanco-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/TrilokD/cleanco-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/cleanco-rs.svg)](https://crates.io/crates/cleanco-rs)
[![PyPI](https://img.shields.io/pypi/v/cleanco-rs.svg)](https://pypi.org/project/cleanco-rs/0.1.0/)
[![Docs.rs](https://docs.rs/cleanco-rs/badge.svg)](https://docs.rs/cleanco-rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

An unofficial, compatibility-first, native Rust port of the Python [`cleanco`](https://github.com/psolin/cleanco) library for cleaning and classifying organization/company names, with Rust-backed Python bindings.

> **Disclaimer:** `cleanco-rs` is an **unofficial** port and is not affiliated with or endorsed by the upstream `cleanco` authors. Both the native Rust crate ([crates.io](https://crates.io/crates/cleanco-rs)) and Python package ([PyPI](https://pypi.org/project/cleanco-rs/0.1.0/)) are published at `v0.1.0`.

## Target Compatibility & Scope

- **Upstream Repository:** <https://github.com/psolin/cleanco>
- **Target Version:** `cleanco` v2.3 (commit `6567188f77e979edc2ea627b04d339144c9c02ae`)
- **Unicode Target:** Unicode 15.1.0 (matching Python 3.13)
- **MSRV:** Rust `1.85` (Rust 2024 edition)
- **Safety & Runtime:** `#![forbid(unsafe_code)]`, pure Rust core with no Python runtime dependency, single runtime dependency (`unicode-normalization`).

### Compatibility Guarantees & Limitations

- Verified against Python 3.13 / `cleanco` v2.3 across all **1,112,064** non-surrogate single Unicode scalar values (`remove_accents`, `strip_tail` `\w`, and `str.split()` whitespace), **16** canonical combining-mark reordering sequences, and **10,673** differential fixtures (`2,022` normalization, `6,066` `basename`, `2,585` `matches`, plus `321` prepared terms, `203` `typesources`, and `417` `countrysources`).
- These checks do **not** constitute an exhaustive proof over all arbitrary multi-codepoint strings; if an edge case is discovered, please open an issue with a minimal reproduction against `cleanco` v2.3.
- Upstream v2.3 dictionary quirks (e.g., `'Columbia'`, `'Luxemborg'`, `' i/s'`, and `matches()` not stripping punctuation) are preserved verbatim for compatibility.

## Installation

### Rust

Add `cleanco-rs` to your `Cargo.toml`:

```toml
[dependencies]
cleanco-rs = "0.1.0"
```

### Python (`>= 3.10`)

Install from [PyPI](https://pypi.org/project/cleanco-rs/0.1.0/):

```sh
pip install cleanco-rs
```

```python
from cleanco_rs import basename, matches, typesources

assert basename("Some Big Pharma, LLC") == "Some Big Pharma"
assert matches("Some Big Pharma, LLC", typesources()) == ["Limited Liability Company"]
```

See [`docs/PYTHON.md`](docs/PYTHON.md) for full Python API usage and PyO3 binding benchmarks.

## Usage

### Cleaning Company Names

```rust
use cleanco_rs::{CleanOptions, basename, basename_with, custom_basename, prepare_terms};

// Default cleaning (strips trailing legal suffixes)
assert_eq!(basename("Some Big Pharma, LLC"), "Some Big Pharma");
assert_eq!(basename("Hello, World, ltd."), "Hello, World");

// Strip prefix, middle, and suffix terms
assert_eq!(
    basename_with("Oy Hello World Ab", CleanOptions::all()),
    "Hello World"
);

// Custom prepared terms
let terms = prepare_terms(["foo bar", "baz"]);
assert_eq!(
    custom_basename("Baz Acme Foo Bar", &terms, CleanOptions::all()),
    "Acme"
);
```

### Classifying by Entity Type or Country

```rust
use cleanco_rs::{countrysources, matches, typesources};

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

## Benchmarks (Native Rust vs Python `cleanco` v2.3)

Measured on AMD Ryzen AI 9 HX 370 (Windows, `rustc 1.100.0`, `Python 3.13.14`) using identical inputs and the 2,022-item batch dataset from `tests/fixtures/normalization.json`. See [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) for full tables, hardware specs, and reproduction commands.

> **Note:** These results compare **native Rust** calls against **Python `cleanco` v2.3**; they do not represent performance of future Python bindings (e.g., PyO3), which would include FFI/marshaling overhead.

| Workload | Python `cleanco` v2.3 | `cleanco-rs` (`0.1.0`) | Speedup |
| --- | ---: | ---: | ---: |
| `basename_ascii_suffix` | 19,997.7 ns | **562.0 ns** | **35.6x** |
| `basename_unicode_suffix` | 20,408.5 ns | **969.2 ns** | **21.1x** |
| `basename_with_all_flags` | 58,834.7 ns | **1,196.4 ns** | **49.2x** |
| `matches_typesources` | 193,775.0 ns | **655.2 ns** | **295.7x** |
| `matches_countrysources` | 378,356.1 ns | **623.6 ns** | **606.7x** |
| `batch_basename_2022` | 40.17 ms (50.3 Kelem/s) | **1.34 ms (1.51 Melem/s)** | **30.0x** |
| `batch_matches_countrysources_2022` | 773.34 ms (2.61 Kelem/s) | **1.45 ms (1.39 Melem/s)** | **533.0x** |

## Comparison with Existing Rust Crates

- **`aat-company`**: An existing Rust crate for company name cleaning/normalization. `cleanco-rs` differs by targeting **strict behavioral compatibility with Python `cleanco` v2.3**—preserving its exact Unicode normalization pipeline (`casefold` -> `NFKD` -> `Mn` removal -> `NON_NFKD_MAP`), legal term dictionaries (`terms_by_type`, `terms_by_country`), deterministic term ordering, and classification semantics so users migrating from Python `cleanco` get identical results.

## Documentation

- [`AGENTS.md`](AGENTS.md) — Architecture, development rules, compatibility requirements, and verification procedures.
- [`docs/UPSTREAM.md`](docs/UPSTREAM.md) — Upstream v2.3 audit (files, dictionaries, tests, dependencies, licensing).
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — API parity specification and edge cases.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) — Measured Criterion vs Python `cleanco` v2.3 benchmarks and reproducibility guide.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) — Staged development plan.
- [`docs/PYTHON.md`](docs/PYTHON.md) — Python bindings (`PyO3` + `Maturin`), API usage, `abi3`, and binding benchmarks.
- [`docs/QUALITY_REPORT.md`](docs/QUALITY_REPORT.md) — Fuzzing, Proptest, concurrency, stress, coverage, mutation, and security audit results.
- [`docs/INDEPENDENT_REVIEW.md`](docs/INDEPENDENT_REVIEW.md) — Independent adversarial review and `v0.1.1` remediation status.
- [`docs/RELEASE.md`](docs/RELEASE.md) — Rust crate release procedure and `v0.1.0` release notes.
- [`docs/PYPI_RELEASE.md`](docs/PYPI_RELEASE.md) — PyPI release procedure and `python-v0.1.0` release notes.

## Upstream Attribution & License

`cleanco-rs` is licensed under the MIT License (see [`LICENSE`](LICENSE)), preserving the upstream copyright notice of Paul Solin (`cleanco`, MIT License). Embedded Unicode 15.1.0 Character Database tables in [`src/unicode_15_1.rs`](src/unicode_15_1.rs) are additionally subject to the Unicode License v3 (see [`LICENSE-UNICODE`](LICENSE-UNICODE)).
