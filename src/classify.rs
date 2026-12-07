//! Organization type and country classification matching Python `cleanco` v2.3
//! (`cleanco/classify.py`).

use std::sync::LazyLock;

use crate::clean::{normalized, split_python_whitespace, strip_tail};
use crate::termdata::{TERMS_BY_COUNTRY, TERMS_BY_TYPE};

static TYPE_SOURCES: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| build_sorted_sources(TERMS_BY_TYPE));

static COUNTRY_SOURCES: LazyLock<Vec<(&'static str, &'static str)>> =
    LazyLock::new(|| build_sorted_sources(TERMS_BY_COUNTRY));

static TYPE_SOURCES_NORMALIZED: LazyLock<Vec<(&'static str, String)>> = LazyLock::new(|| {
    TYPE_SOURCES
        .iter()
        .map(|&(c, t)| (c, normalized(t)))
        .collect()
});

static COUNTRY_SOURCES_NORMALIZED: LazyLock<Vec<(&'static str, String)>> = LazyLock::new(|| {
    COUNTRY_SOURCES
        .iter()
        .map(|&(c, t)| (c, normalized(t)))
        .collect()
});

fn build_sorted_sources(
    groups: &[(&'static str, &'static [&'static str])],
) -> Vec<(&'static str, &'static str)> {
    let mut entries = Vec::new();
    for &(classifier, terms) in groups {
        for &term in terms {
            entries.push((classifier, term));
        }
    }
    // Python's `sorted(..., key=lambda part: len(part[1]), reverse=True)` is stable
    // and sorts by Unicode character count descending.
    entries.sort_by_key(|a| std::cmp::Reverse(a.1.chars().count()));
    entries
}

/// Return `(business_type, term)` pairs sorted stably by `term` character length
/// descending, matching `cleanco.classify.typesources()`.
///
/// # Examples
///
/// ```
/// use cleanco_rs::{matches, typesources};
///
/// let res = matches("MyCompany Ltd", typesources());
/// assert_eq!(res, vec!["Limited"]);
/// ```
#[must_use]
pub fn typesources() -> &'static [(&'static str, &'static str)] {
    &TYPE_SOURCES
}

/// Return `(country, term)` pairs sorted stably by `term` character length
/// descending, matching `cleanco.classify.countrysources()`.
///
/// # Examples
///
/// ```
/// use cleanco_rs::{countrysources, matches};
///
/// let res = matches("MyCompany Ltd", countrysources());
/// assert_eq!(
///     res,
///     vec![
///         "Hong Kong",
///         "Israel",
///         "New Zealand",
///         "Pakistan",
///         "United Kingdom",
///         "United States of America",
///     ]
/// );
/// ```
#[must_use]
pub fn countrysources() -> &'static [(&'static str, &'static str)] {
    &COUNTRY_SOURCES
}

/// Return classifiers matching legal terms in `name`, preserving `sources`
/// iteration order and duplicate classifiers, matching `cleanco.classify.matches()`.
///
/// Note: matching upstream `cleanco` v2.3, `matches` normalizes whitespace-delimited
/// tokens via [`normalized`] **without** calling [`crate::strip_punct`], and compares
/// each normalized `term` against individual tokens.
///
/// # Examples
///
/// ```
/// use cleanco_rs::matches;
///
/// let custom = [("Custom Entity", "gmbh")];
/// assert_eq!(matches("Acme GmbH", &custom), vec!["Custom Entity"]);
/// ```
#[must_use]
pub fn matches<'a, C, T>(name: &str, sources: &'a [(C, T)]) -> Vec<&'a str>
where
    C: AsRef<str>,
    T: AsRef<str>,
{
    let name = strip_tail(name);
    let nparts: Vec<String> = split_python_whitespace(name).map(normalized).collect();

    let mut result = Vec::new();
    let ptr = sources.as_ptr() as usize;
    if ptr == TYPE_SOURCES.as_ptr() as usize && sources.len() == TYPE_SOURCES.len() {
        for &(classifier, ref nterm) in TYPE_SOURCES_NORMALIZED.iter() {
            if nparts.iter().any(|part| part == nterm) {
                result.push(classifier);
            }
        }
        return result;
    }
    if ptr == COUNTRY_SOURCES.as_ptr() as usize && sources.len() == COUNTRY_SOURCES.len() {
        for &(classifier, ref nterm) in COUNTRY_SOURCES_NORMALIZED.iter() {
            if nparts.iter().any(|part| part == nterm) {
                result.push(classifier);
            }
        }
        return result;
    }

    for (classifier, term) in sources {
        let nterm = normalized(term.as_ref());
        if nparts.iter().any(|part| part == &nterm) {
            result.push(classifier.as_ref());
        }
    }
    result
}
