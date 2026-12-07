#![forbid(unsafe_code)]

//! `cleanco-rs` is an unofficial, compatibility-first, native Rust port of the
//! Python `cleanco` library (target compatibility: v2.3).
//!
//! Stage 1 implements the embedded `cleanco` v2.3 term dictionaries,
//! `NON_NFKD_MAP`, Unicode normalization (`remove_accents` / `normalized`),
//! `strip_punct`, `strip_tail`, and `prepare_default_terms`.

pub mod clean;
pub mod termdata;

pub use clean::{
    get_unique_terms, normalized, prepare_default_terms, prepare_terms, remove_accents,
    strip_punct, strip_tail,
};
