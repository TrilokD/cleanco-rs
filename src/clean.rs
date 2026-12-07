//! Unicode normalization, punctuation stripping, and term preparation
//! matching Python `cleanco` v2.3 (`cleanco/clean.py`).

use std::collections::BTreeSet;
use unicode_casefold::UnicodeCaseFold;
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

use crate::termdata::{NON_NFKD_MAP, TERMS_BY_COUNTRY, TERMS_BY_TYPE};

/// Look up a character in the sorted `NON_NFKD_MAP` table.
fn lookup_non_nfkd(c: char) -> Option<&'static str> {
    NON_NFKD_MAP
        .binary_search_by_key(&c, |&(k, _)| k)
        .ok()
        .map(|idx| NON_NFKD_MAP[idx].1)
}

/// Returns `true` if `c` matches Python's `re.UNICODE` `\w` character class
/// (`L*`, `N*`, or `Pc`).
fn is_python_word_char(c: char) -> bool {
    matches!(
        get_general_category(c),
        GeneralCategory::UppercaseLetter
            | GeneralCategory::LowercaseLetter
            | GeneralCategory::TitlecaseLetter
            | GeneralCategory::ModifierLetter
            | GeneralCategory::OtherLetter
            | GeneralCategory::DecimalNumber
            | GeneralCategory::LetterNumber
            | GeneralCategory::OtherNumber
            | GeneralCategory::ConnectorPunctuation
    )
}

/// Perform caseless Unicode normalization and accent/non-NFKD removal,
/// matching `cleanco.clean.remove_accents`:
/// `casefold` -> `NFKD` -> filter out `Mn` -> `NON_NFKD_MAP`.
#[must_use]
pub fn remove_accents(text: &str) -> String {
    let folded: String = text.chars().flat_map(UnicodeCaseFold::case_fold).collect();
    let mut out = String::with_capacity(folded.len());
    for c in folded.nfkd() {
        if get_general_category(c) != GeneralCategory::NonspacingMark {
            if let Some(mapped) = lookup_non_nfkd(c) {
                out.push_str(mapped);
            } else {
                out.push(c);
            }
        }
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
    text.replace(['.', ',', '-'], "")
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
                .split_whitespace()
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
