# Benchmarks — `cleanco-rs` vs Python `cleanco` v2.3

All benchmarks below were measured on identical inputs and datasets against pinned Python `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`).

## Environment & Hardware

- **CPU:** AMD Ryzen AI 9 HX 370 w/ Radeon 890M (12 cores / 24 logical processors)
- **Memory:** 32 GiB (33,413,771,264 bytes)
- **OS:** Windows
- **Rust Toolchain:** `rustc 1.100.0 (0ef1bc386 2026-11-09)` (`--release` / `bench` profile)
- **Python Runtime:** `Python 3.13.14` (pinned `cleanco` v2.3)

## Methodology

- **Native Rust vs Future Python Bindings:** All Rust numbers below measure direct **native Rust** library calls. They do **not** represent performance of future Python bindings (e.g., PyO3), which would add FFI boundary and string-marshaling overhead.
- **Harness differences:** Rust uses Criterion (`0.7.0`, statistical sampling over 100 samples after 3.0s warmup), whereas Python uses `time.perf_counter_ns()` (10 rounds × 10,000 iterations for single-name latency; 7 rounds for batch throughput). Both measure steady-state in-process execution on identical inputs; `cleanco-rs` `v0.1.1` post-remediation quick Criterion check (`--quick`) confirmed `batch_basename_2022` at `1.340 ms` (`1.511 Melem/s`), `remove_accents_ascii` at `34.3 ns`, and `matches_countrysources` at `637.9 ns`.
- **Python (`cleanco` v2.3):** Measured with [`scripts/bench_python.py`](../scripts/bench_python.py) using `time.perf_counter_ns()` (500 warmup calls, 10 rounds × 10,000 iterations for single-name latency; 7 rounds for batch throughput).
- **Batch dataset:** All **2,022** strings from [`tests/fixtures/normalization.json`](../tests/fixtures/normalization.json) (comprising SEC `companies.csv` entries, all 321 unique legal terms, `NON_NFKD_MAP` keys, and Unicode/whitespace edge cases).

## Single-Name Latency (Median / Point Estimate)

| Workload | Python `cleanco` v2.3 | `cleanco-rs` (Stage 4 pre-opt) | `cleanco-rs` (Stage 5) | Speedup vs Python | Speedup vs Stage 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `basename_ascii_suffix` | 19,997.7 ns | 1,088.4 ns | **562.0 ns** | **35.6x** | 1.94x |
| `basename_unicode_suffix` | 20,408.5 ns | 1,088.8 ns | **969.2 ns** | **21.1x** | 1.12x |
| `basename_with_all_flags` | 58,834.7 ns | 1,889.6 ns | **1,196.4 ns** | **49.2x** | 1.58x |
| `remove_accents_ascii` | 1,914.9 ns | 500.0 ns | **34.2 ns** | **56.0x** | 14.62x |
| `remove_accents_unicode` | 2,937.6 ns | 643.5 ns | **552.0 ns** | **5.3x** | 1.17x |
| `matches_typesources` | 193,775.0 ns | 30,195.0 ns | **655.2 ns** | **295.7x** | 46.08x |
| `matches_countrysources` | 378,356.1 ns | 59,477.0 ns | **623.6 ns** | **606.7x** | 95.38x |

## Batch Throughput (2,022 Inputs)

| Workload | Python `cleanco` v2.3 | `cleanco-rs` (Stage 4 pre-opt) | `cleanco-rs` (Stage 5) | Speedup vs Python | Speedup vs Stage 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `batch_basename_2022` | 40.17 ms (50.33 Kelem/s) | 2.239 ms (903.3 Kelem/s) | **1.338 ms (1.511 Melem/s)** | **30.0x** | 1.67x |
| `batch_matches_typesources_2022` | 391.34 ms (5.17 Kelem/s) | 60.763 ms (33.3 Kelem/s) | **0.873 ms (2.316 Melem/s)** | **448.2x** | 69.59x |
| `batch_matches_countrysources_2022` | 773.34 ms (2.61 Kelem/s) | 120.730 ms (16.7 Kelem/s) | **1.451 ms (1.394 Melem/s)** | **533.0x** | 83.21x |

## Reproducing Locally

```sh
# Rust Criterion benchmarks
cargo bench --locked

# Python reference benchmarks (requires a local checkout of cleanco at tag 2.3)
python scripts/bench_python.py --upstream-dir <path-to-cleanco-v2.3>
```
