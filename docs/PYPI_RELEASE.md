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
