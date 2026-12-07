# Upstream Audit — `cleanco` v2.3

## Pinned Upstream Reference

- **Repository:** <https://github.com/psolin/cleanco>
- **Tag / Release:** `2.3`
- **Commit:** `6567188f77e979edc2ea627b04d339144c9c02ae`
- **Commit Date:** `2024-05-15T19:17:03+03:00`
- **Commit Author:** Petri Savolainen `<petri@koodaamo.fi>`
- **Commit Message:** `update tox.ini for 3.8-3.12, bump to 2.3`

> **Note:** Upstream `master` has commits after tag `2.3` (e.g. `0c10684`, `21f29a8`, `3e482f0`). `cleanco-rs` targets tag `2.3` (`6567188f77e979edc2ea627b04d339144c9c02ae`) specifically.

## Licensing

- **Upstream License:** MIT License (`LICENSE.txt`)
- **Upstream Copyright:** `Copyright (c) 2015 Paul Solin <paul@paulsolin.com>`
- **Unicode Data Attribution:** Unicode 15.1.0 Character Database tables in [`src/unicode_15_1.rs`](../src/unicode_15_1.rs) are derived from Python 3.13 `unicodedata` (Unicode License v3).
- **Compatibility:** MIT allows porting and redistribution provided the copyright notice and permission notice are preserved. `cleanco-rs/LICENSE` preserves the upstream copyright notice.

## Upstream File Inventory (at tag `2.3`)

| File | Purpose |
| --- | --- |
| `cleanco/__init__.py` | Public exports: `prepare_default_terms`, `basename`, `typesources`, `countrysources`, `matches`. |
| `cleanco/clean.py` | Name normalization, term preparation, `custom_basename`, `basename` (`functools.partial`). |
| `cleanco/classify.py` | `typesources`, `countrysources`, `matches`. |
| `cleanco/termdata.py` | `terms_by_type` and `terms_by_country` dictionaries. |
| `cleanco/non_nfkd_map.py` | `NON_NFKD_MAP` dictionary mapping non-NFKD-decomposable Latin-like characters to ASCII equivalents. |
| `tests/test_cleanname.py` | Pytest suite (7 test functions). |
| `tests/companies.csv` | Sample company names dataset (from SEC `alpha2002.htm`, referenced in `tests/README.txt`). |
| `setup.py`, `setup.cfg`, `tox.ini` | Packaging and test configuration (Python 3.8–3.12, `pytest`). |

## Dependencies

- **Runtime dependencies:** None beyond the Python standard library (`functools`, `operator`, `collections`, `re`, `unicodedata`). Note: `OrderedDict` is imported in `clean.py` but unused.
- **Test dependencies:** `pytest` (and `tox` for multi-version matrix).

## Dictionary & Mapping Audit

Measured directly on `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`):

- `terms_by_type`: **16** business entity types, **203** total entries (contains some duplicate entries within/across types, e.g., `'s. en c.'` appears twice in `Limited Partnership`, `'s.a.'` appears in multiple types).
- `terms_by_country`: **67** country/jurisdiction keys, **417** total entries (contains some duplicate entries and upstream spelling quirks such as `'Columbia'`, `'Luxemborg'`, `' i/s'` with a leading space, and `'veř. obch. spol.'`).
- `get_unique_terms()`: **321** unique raw terms.
- `prepare_default_terms()`: **321** prepared `(token_count, tokens)` entries.
- `NON_NFKD_MAP`: **172** character mappings (adapted from StackOverflow `https://stackoverflow.com/a/51230541`).

## Upstream Test Suite Results

Executed in an isolated Python 3.13.14 virtual environment with `pytest 9.2.0` on tag `2.3`:

- **Command:** `pytest -v`
- **Result:** **7 passed in 0.05s**
  - `test_deterministic_terms` — PASSED
  - `test_basic_cleanups` — PASSED
  - `test_multi_type_cleanups` — PASSED
  - `test_double_cleanups` — PASSED
  - `test_preserving_cleanups` — PASSED
  - `test_with_unicode_umlauted_name` — PASSED
  - `test_terms_with_accents` — PASSED

Note: `cleanco/classify.py` (`typesources`, `countrysources`, `matches`) has no unit tests in `tests/test_cleanname.py` (only doctest-style examples in its module docstring and `README.md`).
