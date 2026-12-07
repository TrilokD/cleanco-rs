use std::collections::BTreeSet;

use cleanco_rs::termdata::{TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use cleanco_rs::{
    CleanOptions, basename, basename_with, countrysources, custom_basename, matches, normalized,
    prepare_terms, remove_accents, strip_punct, strip_tail, typesources,
};
use proptest::prelude::*;

fn arb_clean_options() -> impl Strategy<Value = CleanOptions> {
    (any::<bool>(), any::<bool>(), any::<bool>()).prop_map(|(suffix, prefix, middle)| {
        CleanOptions {
            suffix,
            prefix,
            middle,
        }
    })
}

fn arb_malformed_terms() -> impl Strategy<Value = Vec<(usize, Vec<String>)>> {
    let term_size = prop_oneof![
        any::<usize>(),
        Just(0usize),
        Just(1usize),
        Just(usize::MAX),
        Just(usize::MAX - 1),
        0usize..=8,
    ];
    prop::collection::vec(
        (term_size, prop::collection::vec("\\PC{0,16}", 0..=4)),
        0..=12,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn prop_cleaning_never_panics_on_arbitrary_utf8(
        s in "\\PC{0,128}",
        opts in arb_clean_options(),
    ) {
        let _ = remove_accents(&s);
        let _ = normalized(&s);
        let _ = strip_punct(&s);
        let _ = strip_tail(&s);
        let _ = basename(&s);
        let _ = basename_with(&s, opts);
    }

    #[test]
    fn prop_custom_basename_never_panics_with_malformed_terms(
        s in "\\PC{0,128}",
        terms in arb_malformed_terms(),
        opts in arb_clean_options(),
    ) {
        let _ = custom_basename(&s, &terms, opts);
    }

    #[test]
    fn prop_matches_never_panics_and_returns_known_classifiers(s in "\\PC{0,128}") {
        let ts = typesources();
        let cs = countrysources();
        let valid_types: BTreeSet<&str> = TERMS_BY_TYPE.iter().map(|&(k, _)| k).collect();
        let valid_countries: BTreeSet<&str> = TERMS_BY_COUNTRY.iter().map(|&(k, _)| k).collect();

        for t in matches(&s, ts) {
            prop_assert!(valid_types.contains(t));
        }
        for c in matches(&s, cs) {
            prop_assert!(valid_countries.contains(c));
        }
        let empty: [(&str, &str); 0] = [];
        prop_assert!(matches(&s, &empty).is_empty());
    }

    #[test]
    fn prop_strip_punct_removes_all_target_punctuation(s in "\\PC{0,128}") {
        let out = strip_punct(&s);
        prop_assert!(!out.contains('.'));
        prop_assert!(!out.contains(','));
        prop_assert!(!out.contains('-'));
    }

    #[test]
    fn prop_strip_tail_is_a_prefix_and_idempotent(s in "\\PC{0,128}") {
        let once = strip_tail(&s);
        prop_assert!(s.starts_with(once));
        prop_assert_eq!(strip_tail(once), once);
    }

    #[test]
    fn prop_remove_accents_ascii_is_lowercase(s in "[\\x00-\\x7f]{0,128}") {
        let out = remove_accents(&s);
        prop_assert_eq!(out, s.to_ascii_lowercase());
    }

    #[test]
    fn prop_prepare_terms_is_permutation_invariant(
        terms in prop::collection::vec("[a-zA-Z0-9 .,-]{1,20}", 1..=16),
    ) {
        let mut rev = terms.clone();
        rev.reverse();
        let forward_refs: Vec<&str> = terms.iter().map(String::as_str).collect();
        let rev_refs: Vec<&str> = rev.iter().map(String::as_str).collect();
        prop_assert_eq!(prepare_terms(forward_refs), prepare_terms(rev_refs));
    }
}
