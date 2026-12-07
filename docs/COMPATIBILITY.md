# Compatibility Specification — `cleanco` v2.3

`cleanco-rs` targets behavioral parity with Python `cleanco` v2.3 (`6567188f77e979edc2ea627b04d339144c9c02ae`).

## Public API Surface (Upstream v2.3)

From `cleanco/__init__.py`:
- `prepare_default_terms()` -> list of `(usize, Vec<String>)` (or equivalent Rust representation)
- `basename(name)` (with default prepared terms, `suffix=true, prefix=false, middle=false`)
- `typesources()` -> list of `(type_name, term)` sorted by `term.len()` descending
- `countrysources()` -> list of `(country_name, term)` sorted by `term.len()` descending
- `matches(name, sources)` -> list of matching classifier names

From `cleanco/clean.py` (internal/extended helpers also useful in Rust API):
- `custom_basename(name, terms, suffix, prefix, middle)`
- `normalized(text)`
- `strip_tail(name)`
- `strip_punct(text)`
- `remove_accents(text)`

## Normalization & Matching Semantics

1. **`strip_tail(name)`**
   - Uses regex `r"[^\.\w]+$"` with Unicode semantics: removes trailing characters that are neither `.` nor Unicode word characters (`\w`: letters, digits, `_`).
   - Preserves trailing `.` (e.g., `"Hello World ltd."` keeps `.` until term matching).

2. **`remove_accents(t)` / `normalized(t)`**
   - Step 1: Unicode `casefold()` (full Unicode casefolding, e.g., `ß` -> `ss`, `Ł` -> `ł`, `İ` -> `i\u{0307}`).
   - Step 2: Unicode `NFKD` normalization.
   - Step 3: Filter out characters whose Unicode General Category is `Mn` (Nonspacing_Mark).
   - Step 4: Replace any remaining character present in `NON_NFKD_MAP` with its mapped string.
   - Note: Because `casefold()` runs first, uppercase keys in `NON_NFKD_MAP` (such as `\u{0141}` `'Ł'`) are normally already folded (e.g., to `\u{0142}` `'ł'`), while `\u{0142}` maps to `'l'`.

3. **`strip_punct(t)`**
   - Removes `.`, `,`, and `-` (`t.replace(".", "").replace(",", "").replace("-", "")`).

4. **`prepare_default_terms()`**
   - Collects all unique raw strings from `terms_by_type` and `terms_by_country` (321 unique terms in v2.3).
   - Applies `strip_punct(remove_accents(term))` and splits on Unicode whitespace (`split()`).
   - Sorts deterministically by `(-token_count, tokens_lexicographical_asc)`.

5. **`custom_basename(name, terms, suffix=True, prefix=False, middle=False)`**
   - Calls `strip_tail(name)`.
   - Splits original `name` by whitespace (`nparts`) and normalized `name` by whitespace + `strip_punct` (`nnparts`).
   - Captures `nnsize = len(nnparts)` before deletions.
   - **Suffix pass** (if `suffix`): iterates `terms` in prepared order; if `nnparts` ends with `termparts`, deletes those trailing elements from both `nnparts` and `nparts`. Note: multiple suffixes can be stripped in a single call if a shorter suffix appears later in `terms`.
   - **Prefix pass** (if `prefix`): iterates `terms` in prepared order; if `nnparts` starts with `termparts`, deletes those leading elements from both `nnparts` and `nparts`.
   - **Middle pass** (if `middle`): iterates `terms` in prepared order;
     - If `termsize > 1`: checks `sizediff = nnsize - termsize > 1` (using initial `nnsize`), scans `i` in `0..=(nnsize - termsize)` and deletes matching slice from `nnparts` and `nparts`.
     - If `termsize == 1`: searches `nnparts[1..len-1]` for `termparts[0]` and deletes the first match from `nnparts` and `nparts`.
   - Joins remaining `nparts` with `" "` and applies `strip_tail(...)`.

6. **`typesources()`, `countrysources()`, `matches(name, sources)`**
   - `typesources()` / `countrysources()`: flattens `terms_by_type` / `terms_by_country` in dictionary iteration order and stably sorts by Unicode character length of `term` descending (`term.chars().count()`).
   - `matches(name, sources)`:
     - Calls `strip_tail(name)`, splits on whitespace, and normalizes each token with `normalized(p)` (**without** `strip_punct`).
     - For each `(classifier, term)` in `sources`, normalizes `term` with `normalized(term)` and checks if `nterm` is equal to any token in `nparts`.
     - Appends `classifier` for each matching `(classifier, term)` pair (preserving upstream order and duplicate classifiers when multiple entries for the same classifier match).
     - Note: in upstream `cleanco` v2.3, `cleanco/classify.py`'s docstring example for `countrysources()` (`['New Zealand', 'United Kingdom', 'United States of America']`) is outdated; actual v2.3 `matches("MyCompany Ltd", countrysources())` returns `['Hong Kong', 'Israel', 'New Zealand', 'Pakistan', 'United Kingdom', 'United States of America']`, which `cleanco-rs` matches.

## Edge Cases to Verify in Differential Tests

- Names with multiple consecutive suffixes/prefixes (e.g., `"Ab Oy Hello World"`, `"Hello World Ab Oy"`).
- Names with internal punctuation preserved when not stripped as a term (e.g., `"Hello, World, ltd."` -> `"Hello, World"`, `"Hello. World, Oy"` -> `"Hello. World"`).
- Cyrillic and Polish/Nordic characters (`ОАО`, `Łoś spółka z o.o`, `spolka z o.o`, `Säätämö Oy`).
- `casefold()` expansions (e.g. `ß` -> `ss`) and `strip_punct()` producing empty tokens (e.g., standalone `"-"`, `"."`, `","` tokens).
- `matches()` behavior with punctuated terms (e.g. `"MyCompany Ltd"` vs `"MyCompany Ltd."`) since `matches()` does not call `strip_punct()`.
- Empty strings, whitespace-only strings, and punctuation-only strings.

## Audited Unicode & Regex Parity (Python 3.13 / Unicode 15.1.0)

`cleanco-rs` pins Unicode semantics to **Unicode 15.1.0** (matching Python 3.13):

1. **Connector Punctuation (`Pc`) in `strip_tail`**:
   - Python's `re.UNICODE` `\w` matches `L*`, `N*`, and `U+005F` (`_`), and does not match the other 9 `Pc` characters (`U+203F`, `U+FF3F`, etc.). `cleanco-rs` matches this via `WORD_RANGES_15_1`.
2. **Unicode 15.1.0 Lookup Tables ([`src/unicode_15_1.rs`](../src/unicode_15_1.rs))**:
   - `CASEFOLD_15_1` (1,530 entries), `MN_RANGES_15_1` (346 ranges), `WORD_RANGES_15_1` (749 ranges), and `NFKD_OVERRIDES_15_1` (125 entries where `unicode-normalization =0.1.26` Unicode 16.0 differs from Unicode 15.1.0) are generated from Python 3.13 (`unicodedata.unidata_version == "15.1.0"`).
   - `Cargo.toml` pins `unicode-normalization = "=0.1.26"` intentionally. To upgrade `unicode-normalization` in the future, re-run the exhaustive 1,112,064-codepoint NFKD audit against Python 3.13 (Unicode 15.1.0), update `NFKD_16_0_DELTA_CPS` in `scripts/export_unicode_15_1.py` with any new deltas, and regenerate `src/unicode_15_1.rs`.
   - Python `str.split()` whitespace (`is_whitespace()` plus `U+001C..=U+001F`) is matched exactly.
3. **Measured Audit Scope & Limitations**:
   - Verified against Python 3.13 / `cleanco` v2.3 across all **1,112,064** non-surrogate single Unicode scalar values (`remove_accents`, `strip_tail` `\w`, and `str.split()` whitespace), **16** canonical combining-mark reordering sequences, and **10,673** differential fixtures (**2,022** normalization, **6,066** `basename`, **2,585** `matches`, plus **321** prepared terms, **203** `typesources`, and **417** `countrysources`) with **0** discrepancies.
   - Single-scalar and selected multi-mark checks do not constitute exhaustive proof over all arbitrary multi-codepoint strings; any newly discovered multi-codepoint edge case will be added as a regression fixture.
