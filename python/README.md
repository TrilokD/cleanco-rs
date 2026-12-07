# `cleanco-rs` (Python Bindings)

Unofficial, compatibility-first, Rust-backed Python bindings for [`cleanco`](https://github.com/psolin/cleanco) v2.3.

> **Disclaimer:** `cleanco-rs` is an **unofficial** port and is not affiliated with or endorsed by the upstream `cleanco` authors.

## Installation

```sh
pip install cleanco-rs
```

## Usage

```python
from cleanco_rs import basename, typesources, countrysources, matches

assert basename("Some Big Pharma, LLC") == "Some Big Pharma"
assert basename("Oy Hello World Ab", prefix=True, suffix=True, middle=True) == "Hello World"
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

## License

MIT License (see `LICENSE`), preserving upstream `cleanco` copyright (`Copyright (c) 2015 Paul Solin`). Embedded Unicode 15.1.0 Character Database tables are additionally subject to the Unicode License v3 (see `LICENSE-UNICODE`).
