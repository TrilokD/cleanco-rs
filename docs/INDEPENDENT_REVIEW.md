# Independent Adversarial Code Review — `cleanco-rs` (`v0.1.0` & `main`)

**Reviewer Role:** Independent, adversarial Rust library reviewer  
**Scope:** Tag `v0.1.0` and current `main` working tree (`src/` is identical between `v0.1.0` and `HEAD`)  
**Method:** Direct source inspection, targeted reproduction binaries against `cleanco-rs` and Python 3.13 / `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`), and audit of APIs, dependencies, Python bindings, benchmarks, and CI.

---

## Executive Recommendation: **GO for `v0.1.1` promotion** (all `High` and `Medium` findings remediated and verified)

In `v0.1.0`, one reproducible debug-mode panic (`R-01`) and two Unicode parity/drift defects (`R-02`, `R-03`) were identified. All three have been **FIXED** in `v0.1.1` (alongside `R-04` and `R-05`), and verified with 120s/target libFuzzer runs (`5,374,666` executions), `proptest` over full `usize`, `cargo-mutants` (93.4% score), `cargo-llvm-cov` (99.04% regions / 100% functions / 98.95% lines), and 2,000 randomized multi-character differential tests against Python 3.13 `cleanco` v2.3.

---

## Summary of Findings & Remediation Status

| ID | Severity | Status (`v0.1.1`) | Location | Summary |
| --- | --- | --- | --- | --- |
| `R-01` | **High** | **FIXED** | `src/clean.rs:250-308` | Integer overflow (`termsize + 1`) in `custom_basename` (`middle: true`) when `termsize == usize::MAX` |
| `R-02` | **Medium** | **FIXED** | `src/clean.rs:116-143` | Canonical combining-mark reordering in `remove_accents` NFKD override fallback |
| `R-03` | **Medium** | **FIXED** | `Cargo.toml:16` | Exact pin `unicode-normalization = "=0.1.26"` prevents Unicode 17.0+ NFKD drift |
| `R-04` | **Low** | **FIXED** | `examples/stress_audit.rs`, `docs/BENCHMARKS.md` | Diverse 2,025-input stress corpus + documented Rust vs Python timing harnesses |
| `R-05` | **Low** | **FIXED** | `.github/workflows/wheels.yml`, `docs/PYTHON.md` | Native `ubuntu-24.04-arm` (`test: true`); `macOS Intel` explicitly documented build-only |
| `R-06` | **Informational** | **DEFERRED** | `src/clean.rs:282-298` | `O(T * N)` middle-term scan & `Vec::drain` shifting on pathological 1 MiB inputs |

---

## Detailed Findings & Reproducible Evidence

### `R-01` (High) — Integer Overflow in `custom_basename` when `termsize == usize::MAX`

- **Location:** [`src/clean.rs:270-274`](../src/clean.rs#L270-L274)
  ```rust
  if termsize > 1 {
      if nnsize > termsize + 1 {
          for i in 0..=(nnsize - termsize) {
  ```
- **Why existing tests missed it:** Both `tests/stage8_proptest.rs` (`0usize..=5`) and `fuzz/fuzz_targets/fuzz_custom_basename.rs` (`data[1] % 5`) cap `termsize` to `0..=5`.
- **Reproducible Evidence:**
  Executed a standalone debug binary calling:
  ```rust
  let terms = vec![(usize::MAX, vec!["acme".to_owned()])];
  custom_basename("Acme Holdings", &terms, CleanOptions { suffix: false, prefix: false, middle: true });
  ```
  **Observed output:**
  ```text
  thread 'main' panicked at D:\pyprojects\Rps\cleanco-rs\src\clean.rs:271:29:
  attempt to add with overflow
  ```
- **Impact:**
  - In **debug** builds, any caller (Rust `custom_basename` or Python `cleanco_rs.custom_basename` / `basename(..., terms=[(2**64 - 1, ["acme"])], middle=True)`) triggers a panic.
  - In **release** builds (`overflow-checks = false`), `termsize + 1` wraps to `0`, making `nnsize > 0` evaluate to `true` for any non-empty input and running `0..=(nnsize.wrapping_sub(usize::MAX))` with wrapping `i + termsize` slices.
  - Default `basename()` / `basename_with()` are **not** affected because `DEFAULT_TERMS` only contains `termsize <= 4`.
- **Proposed Fix:**
  Replace `if nnsize > termsize + 1` with `if termsize == termparts.len() && nnsize.saturating_sub(termsize) > 1` (or `if let Some(limit) = termsize.checked_add(1) && nnsize > limit`, using 1.85-compatible syntax) and use `i.checked_add(termsize)` for slicing.

---

### `R-02` (Medium) — Canonical Combining-Mark Reordering Discrepancy in `remove_accents` Per-Char NFKD Fallback

- **Location:** [`src/clean.rs:93-128`](../src/clean.rs#L93-L128)
- **Root Cause:** When `folded` contains any of the 125 `NFKD_OVERRIDES_15_1` characters anywhere in the string, `remove_accents` bypasses whole-string `folded.nfkd()` and runs `c.nfkd()` one `char` at a time. That skips Unicode Canonical Ordering across adjacent combining marks.
- **Reproducible Evidence:**
  Input: `"\u{0558}\u{1D16D}\u{302E}"` (`U+0558` triggers the fallback; `U+1D16D` is `Mc` with `ccc=226`; `U+302E` is `Mc` with `ccc=224`).
  - **Python 3.13 `cleanco.clean.remove_accents`:** `d598e380aef09d85ad` (`\u{0558}\u{302E}\u{1D16D}`, `ccc=224` reordered before `ccc=226`)
  - **`cleanco_rs::remove_accents`:** `d598f09d85ade380ae` (`\u{0558}\u{1D16D}\u{302E}`, **not** reordered)
- **Impact:** Any string containing both an `NFKD_OVERRIDES_15_1` code point and a sequence of non-`Mn` combining marks with descending `ccc` diverges from Python 3.13 / Unicode 15.1.0 NFKD output.
- **Proposed Fix:** Apply `nfkd_override` substitutions to `folded` first (or split only at `NFKD_OVERRIDES_15_1` boundaries if needed) and run whole-string `nfkd()` over the segments, or implement Unicode 15.1.0 NFKD directly.

---

### `R-03` (Medium) — Unicode Dependency Version Drift Risk (`unicode-normalization = "0.1.26"`)

- **Location:** [`Cargo.toml:16`](../Cargo.toml#L16)
- **Root Cause:** `Cargo.toml` specifies `unicode-normalization = "0.1.26"` (caret range `^0.1.26`). `0.1.26` implements Unicode 16.0, which is patched by the 125-entry `NFKD_OVERRIDES_15_1` table. If a future `0.1.27+` release updates to Unicode 17.0+, downstream consumers resolving `cleanco-rs = "0.1.0"` will silently pull in new NFKD decompositions not present in `NFKD_OVERRIDES_15_1`.
- **Impact:** Downstream consumers without our `Cargo.lock` could experience silent Unicode 15.1.0 parity drift on future `unicode-normalization` patch/minor updates.
- **Proposed Fix:** Pin `unicode-normalization = "=0.1.26"` in `Cargo.toml` (or replace with a self-contained Unicode 15.1.0 NFKD table).

---

### `R-04` (Low) — Benchmark & Stress Harness Observations

- **Location:** [`benches/cleanco_bench.rs`](../benches/cleanco_bench.rs), [`scripts/bench_python.py`](../scripts/bench_python.py), [`examples/stress_audit.rs`](../examples/stress_audit.rs)
- **Observation:** Rust benchmarks use Criterion (100 samples, 3s warmup), while Python benchmarks use `time.perf_counter_ns()` (10 rounds × 10,000 iterations). Both measure steady-state in-process latency, which is a reasonable comparison, though different harnesses. In `stress_audit.rs`, the 10M loop cycles over 8 seed strings, which is CPU-cache and branch-predictor friendly.
- **Impact:** Informational/Low — benchmark numbers are accurate for the documented workloads, but not a substitute for profiling on a user's own heterogeneous dataset.

---

### `R-05` (Low) — Cross-Compiled Wheel Targets Not Executed on Native Runners

- **Location:** [`.github/workflows/wheels.yml`](../.github/workflows/wheels.yml)
- **Observation:** `Linux ARM64` and `macOS Intel (x86_64)` have `test: false`, meaning those two wheels are built via cross-compilation without executing `pytest` on native `aarch64` Linux or `x86_64` macOS hardware.
- **Proposed Fix:** Add `ubuntu-24.04-arm` / `macos-15-intel` (when available on GitHub Actions) to run `pytest` on all 5 targets.

---

### `R-06` (Informational) — Quadratic-Shaped `Vec::drain` on Pathological Inputs

- **Location:** [`src/clean.rs:272-283`](../src/clean.rs#L272-L283)
- **Observation:** `custom_basename` with `middle: true` scans `nparts` / `nnparts` for each of the `T = 321` terms and calls `Vec::drain` in-place, which is `O(T * N)` where `N` is token count. On a 1 MiB repeated-term input (`349,525` `"Oy "` tokens), this completed in `127.7 ms`.
- **Impact:** Acceptable for realistic company names and bounded even at 1 MiB; no immediate change required.

---

## Additional Audit Areas Verified Clean

- **Public API Contracts & Rustdoc:** All public items in `src/lib.rs`, `src/clean.rs`, `src/classify.rs`, and `src/termdata.rs` are documented and pass `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`.
- **Classification Cache (`src/classify.rs`):** `TYPE_SOURCES`, `COUNTRY_SOURCES`, `TYPE_SOURCES_NORMALIZED`, and `COUNTRY_SOURCES_NORMALIZED` use `std::sync::LazyLock`; pointer + length checks prevent false-positive fast-path hits on custom slices of length 203 or 417 (`tests/stage3_classify.rs`).
- **Safety & Dependencies:** `#![forbid(unsafe_code)]` enforced; single runtime dependency (`unicode-normalization`); `cargo audit` and `cargo deny check` report 0 vulnerabilities and valid OSI-approved licenses (`MIT`, `Apache-2.0`, `Unicode-3.0`, `Zlib`).
- **Python Bindings (`python/src/lib.rs`):** Preserves `cleanco` v2.3 argument defaults, `**kwargs`, return types, and `abi3-py310` compatibility.
