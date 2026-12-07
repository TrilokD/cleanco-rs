#![forbid(unsafe_code)]

use cleanco_rs::CleanOptions;
use pyo3::prelude::*;
use pyo3::types::PyDict;

/// Return a cleaned base version of `name` using default (or custom) prepared terms.
#[pyfunction]
#[pyo3(signature = (name, terms=None, suffix=true, prefix=false, middle=false, **_kwargs))]
fn basename(
    name: &str,
    terms: Option<Vec<(usize, Vec<String>)>>,
    suffix: bool,
    prefix: bool,
    middle: bool,
    _kwargs: Option<&Bound<'_, PyDict>>,
) -> String {
    let options = CleanOptions {
        suffix,
        prefix,
        middle,
    };
    match terms {
        Some(custom_terms) => cleanco_rs::custom_basename(name, &custom_terms, options),
        None => cleanco_rs::basename_with(name, options),
    }
}

/// Return a cleaned base version of `name` using explicitly provided prepared `terms`.
#[pyfunction]
#[pyo3(signature = (name, terms, suffix=true, prefix=false, middle=false, **_kwargs))]
fn custom_basename(
    name: &str,
    terms: Vec<(usize, Vec<String>)>,
    suffix: bool,
    prefix: bool,
    middle: bool,
    _kwargs: Option<&Bound<'_, PyDict>>,
) -> String {
    cleanco_rs::custom_basename(
        name,
        &terms,
        CleanOptions {
            suffix,
            prefix,
            middle,
        },
    )
}

/// Construct the deterministic prepared term structure from the embedded Cleanco v2.3 dictionaries.
#[pyfunction]
fn prepare_default_terms() -> Vec<(usize, Vec<String>)> {
    cleanco_rs::prepare_default_terms()
}

/// Return `(business_type, term)` pairs sorted stably by `term` character length descending.
#[pyfunction]
fn typesources() -> Vec<(&'static str, &'static str)> {
    cleanco_rs::typesources().to_vec()
}

/// Return `(country, term)` pairs sorted stably by `term` character length descending.
#[pyfunction]
fn countrysources() -> Vec<(&'static str, &'static str)> {
    cleanco_rs::countrysources().to_vec()
}

/// Return classifiers matching legal terms in `name`, preserving `sources` order and duplicates.
#[pyfunction]
fn matches(name: &str, sources: Vec<(String, String)>) -> Vec<String> {
    cleanco_rs::matches(name, &sources)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[pymodule]
fn _cleanco_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(basename, m)?)?;
    m.add_function(wrap_pyfunction!(custom_basename, m)?)?;
    m.add_function(wrap_pyfunction!(prepare_default_terms, m)?)?;
    m.add_function(wrap_pyfunction!(typesources, m)?)?;
    m.add_function(wrap_pyfunction!(countrysources, m)?)?;
    m.add_function(wrap_pyfunction!(matches, m)?)?;
    Ok(())
}
