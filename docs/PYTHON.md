# Python Bindings (`cleanco-rs`)

`cleanco-rs` provides Python bindings backed by the native Rust `cleanco-rs` crate via **PyO3** (`0.30.1`) and **Maturin**, targeting behavioral compatibility with Python [`cleanco`](https://github.com/psolin/cleanco) v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`).

## Architecture & Isolation

- **Separate binding crate:** Located in [`python/`](../python/) (`cleanco-rs-py`, `cdylib` module `_cleanco_rs`), depending on the root `cleanco-rs` crate via `path = ".."`.
- **Zero Python dependency in Rust core:** The native Rust `cleanco-rs` crate (`Cargo.toml` at repository root) has no dependency on `pyo3` or Python, and `python/` is excluded from the crates.io package.
- **Distribution vs import name:**
  - PyPI distribution name: `cleanco-rs`
  - Python import name: `cleanco_rs`
  - Version: `0.1.0`

## `abi3` & Minimum Python Version

- The extension is built with **`pyo3` `abi3-py310`** (`requires-python = ">=3.10"`).
- **Justification:** Python 3.9 reached end-of-life in October 2025. Targeting `abi3-py310` drops EOL Python 3.9 while allowing a **single** wheel per OS/architecture to target Python 3.10, 3.11, 3.12, 3.13, and newer CPython releases without building separate wheels per minor Python version.
- **Actually tested vs `abi3` target:**
  - **Tested locally (Windows `x86_64`):** **Python 3.10.0** (exact minimum supported version, both wheel and standalone `sdist` outside the repository) and **Python 3.13.14** (wheel + upstream `test_cleanname.py`).
  - **CI matrix ([`.github/workflows/wheels.yml`](../.github/workflows/wheels.yml)):** Builds and tests natively on Python `3.10` and `3.13` across Windows `x86_64`, Linux `x86_64`, Linux `ARM64` (`ubuntu-24.04-arm`), and macOS Apple Silicon (`arm64`), and cross-compiles `macOS Intel (x86_64)` as build-only (`test: false`). Compatibility on untested minor versions (`3.11`, `3.12`, `3.14+`) relies on CPython's `abi3` stable ABI guarantee.

## Installation

Install from [PyPI](https://pypi.org/project/cleanco-rs/0.1.0/):

```sh
pip install cleanco-rs
```

To build locally from source with Maturin:

```sh
cd python
maturin develop --release
```

## API Usage

```python
from cleanco_rs import (
    basename,
    custom_basename,
    prepare_default_terms,
    typesources,
    countrysources,
    matches,
)

assert basename("Some Big Pharma, LLC") == "Some Big Pharma"
assert basename("Oy Hello World Ab", prefix=True, suffix=True, middle=True) == "Hello World"

terms = prepare_default_terms()
assert custom_basename("Hello, World, ltd.", terms) == "Hello, World"

assert matches("Some Big Pharma, LLC", typesources()) == ["Limited Liability Company"]
assert matches("MyCompany Ltd", countrysources()) == [
    "Hong Kong",
    "Israel",
    "New Zealand",
    "Pakistan",
    "United Kingdom",
    "United States of America",
]
```

Full type annotations and docstrings are provided in [`python/python/cleanco_rs/__init__.py`](../python/python/cleanco_rs/__init__.py) with a `py.typed` marker.

## Compatibility & Limitations

- **Verified parity:**
  - **6 / 6** applicable tests in upstream `cleanco` v2.3 `tests/test_cleanname.py` pass unmodified when aliasing `cleanco` to `cleanco_rs` (`test_deterministic_terms` is deselected because it monkeypatches `cleanco.clean.get_unique_terms`, a Python-internal helper that does not exist in the compiled Rust extension; determinism of `cleanco_rs.prepare_default_terms()` is verified directly in `python/tests/test_cleanco_rs.py`).
  - **10 / 10** tests in [`python/tests/test_cleanco_rs.py`](../python/tests/test_cleanco_rs.py) pass on both Python 3.10.0 and Python 3.13.14 against all `6,066` `basename.json`, `2,585` `classify.json`, `321` `prepared_terms.json`, `203` `typesources.json`, and `417` `countrysources.json` fixtures.
  - **Source distribution (`maturin sdist`):** `cleanco_rs-0.1.0.tar.gz` includes the parent `cleanco-rs` crate, passed `twine check`, and built/installed cleanly outside the repository in a fresh Python 3.10.0 virtual environment.
- **Internal helpers:** Only the public `cleanco` v2.3 API (`basename`, `custom_basename`, `prepare_default_terms`, `typesources`, `countrysources`, `matches`) is exposed.

## Reproducing Python Benchmarks

```sh
# Benchmark upstream Python cleanco v2.3 (requires local checkout at tag 2.3)
python scripts/bench_python.py --module cleanco --upstream-dir <path-to-cleanco-v2.3>

# Benchmark installed cleanco_rs PyO3 wheel
python scripts/bench_python.py --module cleanco_rs
```

## Benchmarks (Python `cleanco` v2.3 vs PyO3 `cleanco_rs`)

Measured on AMD Ryzen AI 9 HX 370 (Windows, `Python 3.13.14`) using [`scripts/bench_python.py`](../scripts/bench_python.py) on identical inputs and the 2,022-item dataset from `tests/fixtures/normalization.json`:

| Workload | Python `cleanco` v2.3 | PyO3 `cleanco_rs` | Speedup |
| --- | ---: | ---: | ---: |
| `basename_ascii_suffix` | 19,997.7 ns | **1,003.1 ns** | **19.9x** |
| `basename_unicode_suffix` | 20,408.5 ns | **1,534.7 ns** | **13.3x** |
| `basename_with_all_flags` | 58,834.7 ns | **1,808.4 ns** | **32.5x** |
| `matches_typesources` | 193,775.0 ns | **24,936.8 ns** | **7.8x** |
| `matches_countrysources` | 378,356.1 ns | **48,068.8 ns** | **7.9x** |
| `batch_basename_2022` | 40.17 ms (50.3 Kelem/s) | **2.21 ms (914.4 Kelem/s)** | **18.2x** |
| `batch_matches_typesources_2022` | 391.34 ms (5.17 Kelem/s) | **49.28 ms (41.0 Kelem/s)** | **7.9x** |
| `batch_matches_countrysources_2022` | 773.34 ms (2.61 Kelem/s) | **97.83 ms (20.7 Kelem/s)** | **7.9x** |

> **Why `matches()` has higher FFI overhead than `basename()`:** `matches(name, sources)` accepts a Python `list[tuple[str, str]]` (203 pairs for `typesources()`, 417 pairs for `countrysources()`), so each call converts those Python string pairs across the PyO3 FFI boundary, whereas `basename(name)` uses the cached Rust `DEFAULT_TERMS` directly.
