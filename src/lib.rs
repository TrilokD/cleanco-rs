#![forbid(unsafe_code)]

//! `cleanco-rs` is an unofficial, compatibility-first, native Rust port of the
//! Python `cleanco` library (target compatibility: v2.3).
//!
//! # Example
//!
//! ```
//! use cleanco_rs::{CleanOptions, basename, basename_with, matches, typesources};
//!
//! assert_eq!(basename("Some Big Pharma, LLC"), "Some Big Pharma");
//! assert_eq!(
//!     basename_with("Oy Hello World Ab", CleanOptions::all()),
//!     "Hello World"
//! );
//! assert_eq!(matches("Some Big Pharma, LLC", typesources()), vec!["Limited Liability Company"]);
//! ```

pub mod classify;
pub mod clean;
pub mod termdata;
mod unicode_15_1;

pub use classify::{countrysources, matches, typesources};
pub use clean::{
    CleanOptions, basename, basename_with, custom_basename, default_terms, get_unique_terms,
    normalized, prepare_default_terms, prepare_terms, remove_accents, strip_punct, strip_tail,
};
