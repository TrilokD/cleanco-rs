# PyPI Release Procedure — `cleanco-rs` (`0.1.0`)

This document describes the manual steps for building, verifying, and publishing the `cleanco-rs` Python distributions (`sdist` and `abi3-py310` wheels) to TestPyPI and PyPI.

## Pre-Release Checklist

1. Ensure the working tree is clean and all Rust, MSRV (`1.85.0`), and Python checks pass:
   ```sh
   cargo fmt --all -- --check
   cargo fmt --manifest-path python/Cargo.toml -- --check
   cargo test --locked
   cargo +1.85.0 test --locked
   cargo +1.85.0 check --manifest-path python/Cargo.toml --locked
   ```
2. Build the source distribution and wheel locally (or download wheel artifacts from the `Python Wheels` GitHub Actions workflow):
   ```sh
   maturin sdist --manifest-path python/Cargo.toml --out dist
   maturin build --release --locked --manifest-path python/Cargo.toml --out dist
   ```
3. Verify metadata and licenses with `twine check`:
   ```sh
   twine check dist/*
   ```
4. Smoke-test installing the `sdist` outside the repository in a clean Python 3.10+ virtual environment:
   ```sh
   python -m venv .venv-sdist-check
   .venv-sdist-check/bin/pip install dist/cleanco_rs-0.1.0.tar.gz
   .venv-sdist-check/bin/python -c "import cleanco_rs; assert cleanco_rs.basename('Some Big Pharma, LLC') == 'Some Big Pharma'"
   ```

## Manual TestPyPI Verification

1. Authenticate interactively with `twine` (never store or commit API tokens in the repository).
2. Upload to TestPyPI:
   ```sh
   twine upload --repository testpypi dist/*
   ```
3. Install from TestPyPI into a fresh virtual environment and run a smoke test:
   ```sh
   python -m venv .venv-testpypi
   .venv-testpypi/bin/pip install --index-url https://test.pypi.org/simple/ cleanco-rs==0.1.0
   .venv-testpypi/bin/python -c "import cleanco_rs; print(cleanco_rs.__version__, cleanco_rs.basename('Some Big Pharma, LLC'))"
   ```

## Publication Status

- **TestPyPI:** <https://test.pypi.org/project/cleanco-rs/0.1.0/> (published and verified)
- **PyPI:** <https://pypi.org/project/cleanco-rs/0.1.0/> (published, clean-venv install and smoke tests passed)

## Manual PyPI Publication

1. Download all cross-platform wheels (`Windows x86_64`, `Linux x86_64`, `Linux ARM64`, `macOS x86_64`, `macOS arm64`) from the passing `Python Wheels` GitHub Actions run into `dist/` alongside `cleanco_rs-0.1.0.tar.gz`.
2. Re-run `twine check dist/*`.
3. Upload to PyPI:
   ```sh
   twine upload dist/*
   ```
4. Verify installation from PyPI in a clean virtual environment:
   ```sh
   pip install cleanco-rs==0.1.0
   ```
5. Tag and create the GitHub Release for `python-v0.1.0`:
   ```sh
   git tag -a python-v0.1.0 -m "cleanco-rs Python bindings v0.1.0"
   git push origin python-v0.1.0
   ```

---

## Draft GitHub Release Notes (`python-v0.1.0`)

### `cleanco-rs` Python Bindings (`python-v0.1.0`)

Initial public PyPI release of `cleanco-rs` (`import cleanco_rs`), providing Rust-backed Python bindings for [`cleanco`](https://github.com/psolin/cleanco) v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`).

- **PyPI:** <https://pypi.org/project/cleanco-rs/0.1.0/>
- **Crates.io (core):** <https://crates.io/crates/cleanco-rs>

#### Highlights
- **Drop-in `cleanco` v2.3 API:** `basename`, `custom_basename`, `prepare_default_terms`, `typesources`, `countrysources`, and `matches` with Python type hints, docstrings, and `py.typed`.
- **`abi3-py310` Wheels & Standalone `sdist`:** `requires-python >= 3.10`, prebuilt cross-platform wheels (`Windows x86_64`, `Linux x86_64`/`ARM64`, `macOS Intel`/`Apple Silicon`), and standalone `sdist` verified via `twine check` and clean-environment builds.
- **Verified Compatibility:** `6 / 6` applicable upstream `tests/test_cleanname.py` tests pass (`test_deterministic_terms` deselected as a Python-internal mock test; determinism verified directly) and `10 / 10` differential tests pass on Python `3.10.0` and `3.13.14` across all `6,066` `basename`, `2,585` `classify`, `321` `prepared_terms`, `203` `typesources`, and `417` `countrysources` fixtures.
- **Performance (PyO3 vs Python `cleanco` v2.3):** Measured **13.3x–32.5x** faster cleaning and **7.8x–7.9x** faster classification (see `docs/PYTHON.md`).

