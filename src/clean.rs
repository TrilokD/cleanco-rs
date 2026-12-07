//! Unicode normalization, punctuation stripping, and term preparation
//! matching Python `cleanco` v2.3 (`cleanco/clean.py`).

use std::collections::BTreeSet;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

use crate::termdata::{NON_NFKD_MAP, TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use crate::unicode_15_1::{casefold_char, is_mn, is_python_word_char, nfkd_override};

static DEFAULT_TERMS: LazyLock<Vec<(usize, Vec<String>)>> = LazyLock::new(prepare_default_terms);

/// Options controlling which term positions [`custom_basename`] and
/// [`basename_with`] strip from an organization name.
///
/// Matches the default parameters of Python `cleanco.clean.custom_basename`:
/// `suffix = true`, `prefix = false`, `middle = false`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanOptions {
    /// Strip matching legal terms from the end of the name.
    pub suffix: bool,
    /// Strip matching legal terms from the start of the name.
    pub prefix: bool,
    /// Strip matching legal terms from the middle of the name.
    pub middle: bool,
}

impl Default for CleanOptions {
    fn default() -> Self {
        Self {
            suffix: true,
            prefix: false,
            middle: false,
        }
    }
}

impl CleanOptions {
    /// Returns [`CleanOptions`] with `suffix`, `prefix`, and `middle` all enabled.
    #[must_use]
    pub const fn all() -> Self {
        Self {
            suffix: true,
            prefix: true,
            middle: true,
        }
    }
}

/// Look up a character in the sorted `NON_NFKD_MAP` table.
fn lookup_non_nfkd(c: char) -> Option<&'static str> {
    NON_NFKD_MAP
        .binary_search_by_key(&c, |&(k, _)| k)
        .ok()
        .map(|idx| NON_NFKD_MAP[idx].1)
}

/// Returns `true` if `c` is whitespace according to Python's `str.split()`.
#[inline]
pub(crate) fn is_python_whitespace(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{001c}'..='\u{001f}')
}

/// Split `s` on Python whitespace, collapsing consecutive whitespace and
/// omitting empty tokens, matching Python's `str.split()`.
#[inline]
pub(crate) fn split_python_whitespace(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_python_whitespace)
        .filter(|part| !part.is_empty())
}

fn push_nfkd_filtered<I>(chars: I, out: &mut String)
where
    I: Iterator<Item = char>,
{
    for nc in chars {
        if !is_mn(nc) {
            if let Some(mapped) = lookup_non_nfkd(nc) {
                out.push_str(mapped);
            } else {
                out.push(nc);
            }
        }
    }
}

/// Perform caseless Unicode normalization and accent/non-NFKD removal,
/// matching `cleanco.clean.remove_accents` on Python 3.13 / Unicode 15.1.0:
/// `casefold` -> `NFKD` -> filter out `Mn` -> `NON_NFKD_MAP`.
#[must_use]
pub fn remove_accents(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }

    let mut folded = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            folded.push(c.to_ascii_lowercase());
        } else if let Some(mapped) = casefold_char(c) {
            folded.push_str(mapped);
        } else {
            folded.push(c);
        }
    }

    let mut out = String::with_capacity(folded.len());
    if !folded.chars().any(|c| nfkd_override(c).is_some()) {
        push_nfkd_filtered(folded.nfkd(), &mut out);
        return out;
    }

    // All 125 `NFKD_OVERRIDES_15_1` characters have `ccc == 0` (starters) in
    // Unicode 15.1.0, so splitting only at override boundaries preserves full
    // cross-character canonical combining-mark reordering on every non-override
    // segment.
    let mut seg_start = 0;
    for (idx, c) in folded.char_indices() {
        if let Some(override_str) = nfkd_override(c) {
            if seg_start < idx {
                push_nfkd_filtered(folded[seg_start..idx].nfkd(), &mut out);
            }
            push_nfkd_filtered(override_str.chars(), &mut out);
            seg_start = idx + c.len_utf8();
        }
    }
    if seg_start < folded.len() {
        push_nfkd_filtered(folded[seg_start..].nfkd(), &mut out);
    }
    out
}

/// Caseless Unicode normalization (alias for [`remove_accents`], matching
/// `cleanco.clean.normalized`).
#[must_use]
pub fn normalized(text: &str) -> String {
    remove_accents(text)
}

/// Strip `.`, `,`, and `-` characters, matching `cleanco.clean.strip_punct`.
#[must_use]
pub fn strip_punct(text: &str) -> String {
    if !text.contains(['.', ',', '-']) {
        return text.to_owned();
    }
    text.chars()
        .filter(|&c| !matches!(c, '.' | ',' | '-'))
        .collect()
}

/// Remove trailing non-word characters except `.`, matching
/// `cleanco.clean.strip_tail` (`r"[^\.\w]+$"` with `re.UNICODE`).
#[must_use]
pub fn strip_tail(name: &str) -> &str {
    name.trim_end_matches(|c: char| c != '.' && !is_python_word_char(c))
}

/// Collect all unique raw terms from [`TERMS_BY_TYPE`] and [`TERMS_BY_COUNTRY`].
#[must_use]
pub fn get_unique_terms() -> BTreeSet<&'static str> {
    let mut terms = BTreeSet::new();
    for &(_, group) in TERMS_BY_TYPE {
        for &term in group {
            terms.insert(term);
        }
    }
    for &(_, group) in TERMS_BY_COUNTRY {
        for &term in group {
            terms.insert(term);
        }
    }
    terms
}

/// Normalize and sort an arbitrary iterator of terms into `(token_count, tokens)`
/// ordered by descending token count, then ascending lexicographical order.
#[must_use]
pub fn prepare_terms<'a, I>(terms: I) -> Vec<(usize, Vec<String>)>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut term_parts: Vec<Vec<String>> = terms
        .into_iter()
        .map(|term| {
            strip_punct(&remove_accents(term))
                .split(is_python_whitespace)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .collect();

    term_parts.sort_by(|a, b| a.len().cmp(&b.len()).reverse().then_with(|| a.cmp(b)));
    term_parts
        .into_iter()
        .map(|parts| (parts.len(), parts))
        .collect()
}

/// Construct the deterministic prepared term structure from the embedded
/// upstream `cleanco` v2.3 dictionaries.
#[must_use]
pub fn prepare_default_terms() -> Vec<(usize, Vec<String>)> {
    prepare_terms(get_unique_terms())
}

/// Return a cached reference to the default prepared terms from `cleanco` v2.3.
#[must_use]
pub fn default_terms() -> &'static [(usize, Vec<String>)] {
    &DEFAULT_TERMS
}

/// Return a cleaned base version of `name` by stripping matching legal entity
/// terms using the provided `terms` and `options`.
///
/// Mirrors `cleanco.clean.custom_basename` in Python `cleanco` v2.3.
/// Malformed `terms` entries (such as `termsize == 0` or `termparts.len() != termsize`)
/// are safely ignored without panicking.
///
/// # Examples
///
/// ```
/// use cleanco_rs::{CleanOptions, custom_basename, default_terms};
///
/// let cleaned = custom_basename("Oy Hello World Ab", default_terms(), CleanOptions::all());
/// assert_eq!(cleaned, "Hello World");
/// ```
#[must_use]
pub fn custom_basename(
    name: &str,
    terms: &[(usize, Vec<String>)],
    options: CleanOptions,
) -> String {
    let name = strip_tail(name);
    let mut nparts: Vec<&str> = split_python_whitespace(name).collect();
    let nname = normalized(name);
    let mut nnparts: Vec<String> = split_python_whitespace(&nname).map(strip_punct).collect();
    let nnsize = nnparts.len();

    if options.suffix {
        for (termsize, termparts) in terms {
            let termsize = *termsize;
            if termsize != termparts.len() {
                continue;
            }
            if termsize == 0 {
                if nnparts.is_empty() {
                    nnparts.clear();
                    nparts.clear();
                }
            } else if nnparts.len() >= termsize
                && slices_eq(&nnparts[nnparts.len() - termsize..], termparts)
            {
                nnparts.truncate(nnparts.len() - termsize);
                nparts.truncate(nparts.len().saturating_sub(termsize));
            }
        }
    }

    if options.prefix {
        for (termsize, termparts) in terms {
            let termsize = *termsize;
            if termsize != termparts.len() {
                continue;
            }
            if nnparts.len() >= termsize && slices_eq(&nnparts[..termsize], termparts) {
                nnparts.drain(..termsize);
                let n_end = termsize.min(nparts.len());
                nparts.drain(..n_end);
            }
        }
    }

    if options.middle {
        for (termsize, termparts) in terms {
            let termsize = *termsize;
            if termsize != termparts.len() {
                continue;
            }
            if termsize > 1 {
                if nnsize.saturating_sub(termsize) > 1 {
                    for i in 0..=(nnsize - termsize) {
                        if let Some(end) = i.checked_add(termsize) {
                            if nnparts
                                .get(i..end)
                                .is_some_and(|slice| slices_eq(slice, termparts))
                            {
                                nnparts.drain(i..end);
                                let n_end = end.min(nparts.len());
                                if i < n_end {
                                    nparts.drain(i..n_end);
                                }
                            }
                        }
                    }
                }
            } else if termsize == 1 && nnparts.len() > 2 {
                let target = &termparts[0];
                if let Some(idx) = nnparts[1..nnparts.len() - 1]
                    .iter()
                    .position(|part| part == target)
                {
                    nnparts.remove(idx + 1);
                    if idx + 1 < nparts.len() {
                        nparts.remove(idx + 1);
                    }
                }
            }
        }
    }

    let joined = nparts.join(" ");
    strip_tail(&joined).to_owned()
}

/// Return a cleaned base version of `name` using the cached default `cleanco`
/// v2.3 terms and custom [`CleanOptions`].
///
/// # Examples
///
/// ```
/// use cleanco_rs::{CleanOptions, basename_with};
///
/// let cleaned = basename_with("Daddy & Sons, Ltd.", CleanOptions::all());
/// assert_eq!(cleaned, "Daddy & Sons");
/// ```
#[must_use]
pub fn basename_with(name: &str, options: CleanOptions) -> String {
    custom_basename(name, default_terms(), options)
}

/// Return a cleaned base version of `name` by stripping trailing legal entity
/// suffixes using the cached default `cleanco` v2.3 terms.
///
/// Equivalent to `basename_with(name, CleanOptions::default())`.
///
/// # Examples
///
/// ```
/// use cleanco_rs::basename;
///
/// assert_eq!(basename("Some Big Pharma, LLC"), "Some Big Pharma");
/// assert_eq!(basename("Hello, World, ltd."), "Hello, World");
/// ```
#[must_use]
pub fn basename(name: &str) -> String {
    basename_with(name, CleanOptions::default())
}

fn slices_eq(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
}
