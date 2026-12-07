# Quality, Security & Reliability Audit Report — `cleanco-rs` (`v0.1.0`)

**Audit Date:** 2026-12-07  
**Target Crate:** `cleanco-rs` `v0.1.0` (published on [crates.io](https://crates.io/crates/cleanco-rs) and [PyPI](https://pypi.org/project/cleanco-rs/0.1.0/))  
**Pinned Reference:** Python [`cleanco`](https://github.com/psolin/cleanco) v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`) on Python 3.13.14 / Unicode 15.1.0  
**Host Environment:** Windows 11 (`rustc 1.100.0`, `rustc 1.85.0`) + WSL 2 `FedoraLinux-42` (`rustc 1.102.0-nightly`, `gcc`/`g++`), AMD Ryzen AI 9 HX 370 (12 cores / 24 threads), 32 GiB RAM.

---

## 1. Executive Summary

No panics, memory safety violations (`#![forbid(unsafe_code)]`), security advisories, or behavioral parity regressions against `cleanco` v2.3 were discovered across **1,240,565** libFuzzer runs, **3,584+** Proptest cases, **32-thread** concurrency stress, **10,000,000** throughput iterations, **10,341** real-world SEC EDGAR company names, and an independent **crates.io `=0.1.0`** consumer project.

---

## 2. Fuzz Testing (`cargo-fuzz` / libFuzzer in WSL Linux)

- **Targets ([`fuzz/`](../fuzz/)):**
  - `fuzz_basename`: arbitrary valid UTF-8 + `CleanOptions` bitmask (`basename`, `basename_with`)
  - `fuzz_custom_basename`: arbitrary valid UTF-8 + malformed `(termsize, termparts)` slices + `CleanOptions`
  - `fuzz_matches`: arbitrary valid UTF-8 against `typesources()`, `countrysources()`, and arbitrary custom sources
  - `fuzz_normalize`: `remove_accents`, `normalized`, `strip_punct`, `strip_tail`, `prepare_terms`
- **Configuration:** Bounded runs (`-max_total_time=10 -max_len=4096`) with AddressSanitizer enabled under `cargo +nightly fuzz run` (`cargo-fuzz 0.13.2`, `rustc 1.102.0-nightly`).

| Target | Executions | Duration | Crashes / Panics / Timeouts |
| --- | ---: | ---: | --- |
| `fuzz_basename` | **242,296** | 11s | **0** |
| `fuzz_custom_basename` | **408,562** | 11s | **0** |
| `fuzz_matches` | **279,278** | 11s | **0** |
| `fuzz_normalize` | **310,429** | 11s | **0** |
| **Total** | **1,240,565** | **44s** | **0** |

---

## 3. Property-Based Testing (`proptest 1.11.0`)

Executed in [`tests/stage8_proptest.rs`](../tests/stage8_proptest.rs) (`512` cases per property = **3,584** generated cases) on both `rustc 1.100.0` and MSRV `rustc 1.85.0`:

- `prop_cleaning_never_panics_on_arbitrary_utf8`: **passed**
- `prop_custom_basename_never_panics_with_malformed_terms`: **passed**
- `prop_matches_never_panics_and_returns_known_classifiers`: **passed**
- `prop_strip_punct_removes_all_target_punctuation`: **passed**
- `prop_strip_tail_is_a_prefix_and_idempotent`: **passed**
- `prop_remove_accents_ascii_is_lowercase`: **passed**
- `prop_prepare_terms_is_permutation_invariant`: **passed**

Note: `basename()` idempotence is intentionally **not** asserted as a property because upstream `cleanco` v2.3 is not idempotent for repeated out-of-order suffixes (e.g., `"Hello World Ab Oy"` requires two passes).

---

## 4. Concurrency Testing

Executed in [`tests/stage8_concurrency.rs`](../tests/stage8_concurrency.rs) using `std::sync::Barrier` to trigger simultaneous first-use initialization of all `LazyLock` caches (`DEFAULT_TERMS`, `TYPE_SOURCES`, `COUNTRY_SOURCES`, `TYPE_SOURCES_NORMALIZED`, `COUNTRY_SOURCES_NORMALIZED`):

- Tested thread counts: **1, 2, 4, 8, 16, and 32** threads.
- **Result:** All threads produced identical outputs for `default_terms()`, `basename()`, `basename_with()`, `matches(..., typesources())`, and `matches(..., countrysources())` with **0** panics or deadlocks.

---

## 5. Stress & Memory Testing

Executed in release mode via [`examples/stress_audit.rs`](../examples/stress_audit.rs) with external Windows `PeakWorkingSet64` monitoring:

| Workload | Scale / Size | Elapsed | Throughput |
| --- | ---: | ---: | ---: |
| `basename` batch | 10,000 | 10.49 ms | 953,307 elem/s |
| `basename` batch | 100,000 | 98.04 ms | 1,019,995 elem/s |
| `basename` batch | 1,000,000 | 967.23 ms | 1,033,883 elem/s |
| `basename` batch | 10,000,000 | 9,616.65 ms | 1,039,863 elem/s |
| `matches` (`typesources` + `countrysources`) | 10,000 (20k calls) | 22.93 ms | 872,323 calls/s |
| `matches` (`typesources` + `countrysources`) | 100,000 (200k calls) | 223.14 ms | 896,286 calls/s |
| `matches` (`typesources` + `countrysources`) | 1,000,000 (2M calls) | 2,194.00 ms | 911,577 calls/s |
| Single 1 MiB ASCII input | 1,048,516 bytes | 12.99 ms | — |
| Single 1 MiB Unicode input | 1,170,000 bytes | 51.02 ms | — |
| Single 1 MiB repeated `"Oy "` terms | 1,048,575 bytes | 127.70 ms | — |

- **Peak Working Set:** **32.51 MiB** (`34,086,912` bytes) across the entire stress run.
- **Scaling:** Linear `O(N)` scaling from `10k` to `10M` names with no throughput degradation or memory growth.

---

## 6. Coverage & Mutation Testing

### Code Coverage (`cargo llvm-cov --locked --summary-only`)

Generated data tables (`termdata.rs` and the static slices in `unicode_15_1.rs`) are excluded from handwritten logic metrics:

| File | Regions | Functions | Lines |
| --- | ---: | ---: | ---: |
| `src/classify.rs` | **100.00%** (64/64) | **100.00%** (14/14) | **100.00%** (61/61) |
| `src/clean.rs` | **98.06%** (202/206) | **100.00%** (30/30) | **97.85%** (182/186) |
| `src/unicode_15_1.rs` (lookup helpers) | **100.00%** (28/28) | **100.00%** (8/8) | **100.00%** (26/26) |
| **Total (handwritten logic)** | **98.66%** (294/298) | **100.00%** (52/52) | **98.53%** (269/273) |

### Mutation Testing (`cargo mutants --file src/clean.rs --file src/classify.rs`)

- **Mutants tested:** **139** (`126` caught, `12` missed, `1` unviable) -> **91.3% mutation score** (`126 / 138` viable).
- **Analysis of the 12 missed mutants:**
  - `src/classify.rs` (6 mutants on the `TYPE_SOURCES` / `COUNTRY_SOURCES` pointer fast path): **Added regression tests** in [`tests/stage3_classify.rs`](../tests/stage3_classify.rs) with custom slices of exact length `203` and `417` to catch `!=` / `||` pointer-check mutations; remaining fallback-only mutations are equivalent for correctness.
  - `src/clean.rs` (1 mutant deleting `!` in `remove_accents` NFKD fast path; 5 mutants in `custom_basename` bounds checks): All 6 are **equivalent mutants** due to defensive bounds checks (`nnparts.get(...)`, `nparts.drain(i..i)`, and `nnparts[1..1]` being empty when `len == 2`).

---

## 7. Security & Dependency Audit

- **`cargo audit`:**
  - `Cargo.lock` (73 total packages including dev-dependencies): **0 vulnerabilities**.
  - `python/Cargo.lock` (18 total packages): **0 vulnerabilities**.
- **`cargo deny check` ([`deny.toml`](../deny.toml)):** `advisories ok, bans ok, licenses ok, sources ok`.
- **Runtime dependency footprint:** Only `unicode-normalization = "0.1.26"` (plus transitive `tinyvec = "1.13.3"`), all OSI-approved (`MIT`, `Apache-2.0`, `Unicode-3.0`, `Zlib`).
- **Unsafe code:** `#![forbid(unsafe_code)]` enforced at the crate root (`src/lib.rs` and `python/src/lib.rs`).

---

## 8. Real-World Dataset Validation

- **Dataset:** Public domain US SEC EDGAR company index (`https://www.sec.gov/files/company_tickers.json`), **10,341** company names.
- **Parity vs Python `cleanco` v2.3:** **0 differences** across all **10,341** names (`basename`, `basename(prefix=True, suffix=True, middle=True)`, `matches(..., typesources())`, and `matches(..., countrysources())`). `8,570` names (`82.9%`) had suffixes stripped by default `basename()`.
- **Upstream Parity vs Business-Name Correctness:**
  - `'BANK OF AMERICA CORP /DE/'` -> `'BANK OF AMERICA CORP /DE'` (state-of-incorporation suffix `/DE/` prevents `CORP` stripping in `cleanco` v2.3).
  - `'TAIWAN SEMICONDUCTOR MANUFACTURING CO LTD'` -> `'TAIWAN SEMICONDUCTOR MANUFACTURING CO'` (single-pass term order strips `LTD` before `CO` is checked; a second `basename()` call strips `CO`).
  - Both behaviors match upstream `cleanco` v2.3 identically and are preserved intentionally.

---

## 9. Published Crate Consumer Validation (`crates.io`)

- Created an independent temporary binary crate outside the repository depending on `cleanco-rs = "=0.1.0"` from `crates.io`.
- Verified all principal public APIs (`basename`, `basename_with`, `custom_basename`, `CleanOptions`, `default_terms`, `prepare_default_terms`, `prepare_terms`, `get_unique_terms`, `remove_accents`, `normalized`, `strip_punct`, `strip_tail`, `typesources`, `countrysources`, `matches`, `termdata::*`).
- **Result:** Passed on both `rustc 1.100.0` and MSRV `rustc 1.85.0`.

---

## 10. Findings, Severity Classifications & Recommended Fixes

| ID | Finding | Severity | Status / Recommendation |
| --- | --- | --- | --- |
| `Q-01` | Custom slices of length `203` or `417` were not explicitly tested against the `matches()` pointer fast path | **Low** (test gap only; no bug in code) | **Fixed** in `tests/stage3_classify.rs`. |
| `Q-02` | `custom_basename` `middle` pass uses initial `nnsize` (upstream `cleanco` v2.3 quirk) | **Info** (upstream parity) | Documented in `docs/COMPATIBILITY.md`; preserve in v0.1.x. |
| `Q-03` | Multi-word terms in `matches()` never match whitespace-split tokens (upstream `cleanco` v2.3 quirk) | **Info** (upstream parity) | Documented in `docs/COMPATIBILITY.md`; preserve in v0.1.x. |
| `Q-04` | `cargo-fuzz` was run for 10s/target (1.24M total runs) due to bounded audit budget | **Info** (limitation) | Run longer continuous fuzzing in scheduled CI if desired. |
