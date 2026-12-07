#[path = "common/fixtures_data.rs"]
mod fixtures_data;

use std::collections::BTreeSet;

use cleanco_rs::termdata::{TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use cleanco_rs::{countrysources, matches, typesources};
use fixtures_data::{CLASSIFY_FIXTURES, COUNTRYSOURCES_FIXTURE, TYPESOURCES_FIXTURE};

#[test]
fn differential_typesources_matches_python_v2_3() {
    assert_eq!(typesources(), TYPESOURCES_FIXTURE);
}

#[test]
fn differential_countrysources_matches_python_v2_3() {
    assert_eq!(countrysources(), COUNTRYSOURCES_FIXTURE);
}

#[test]
fn differential_matches_all_2584_fixtures() {
    assert_eq!(CLASSIFY_FIXTURES.len(), 2584);
    let ts = typesources();
    let cs = countrysources();

    for &(input, expected_types, expected_countries) in CLASSIFY_FIXTURES {
        let actual_types = matches(input, ts);
        assert_eq!(
            actual_types.as_slice(),
            expected_types,
            "type matches mismatch for {input:?}"
        );

        let actual_countries = matches(input, cs);
        assert_eq!(
            actual_countries.as_slice(),
            expected_countries,
            "country matches mismatch for {input:?}"
        );
    }
}

#[test]
fn covers_all_16_types_and_67_countries() {
    let type_keys: BTreeSet<&str> = typesources().iter().map(|&(k, _)| k).collect();
    assert_eq!(type_keys.len(), 16);
    assert_eq!(type_keys.len(), TERMS_BY_TYPE.len());

    let country_keys: BTreeSet<&str> = countrysources().iter().map(|&(k, _)| k).collect();
    assert_eq!(country_keys.len(), 67);
    assert_eq!(country_keys.len(), TERMS_BY_COUNTRY.len());
}

#[test]
fn preserves_duplicates_and_ambiguity() {
    // "ltd" is ambiguous across 6 countries in cleanco v2.3.
    assert_eq!(
        matches("MyCompany Ltd", countrysources()),
        vec![
            "Hong Kong",
            "Israel",
            "New Zealand",
            "Pakistan",
            "United Kingdom",
            "United States of America",
        ]
    );

    // "inc" appears twice in United States of America in termdata.py,
    // and upstream matches() preserves duplicate classifier entries.
    assert_eq!(
        matches("Acme Inc", countrysources()),
        vec![
            "Philippines",
            "United States of America",
            "United States of America",
        ]
    );
}

#[test]
fn upstream_punctuation_and_multi_word_quirks() {
    // matches() does not strip punctuation, so "ltd" matches "ltd" but not "ltd.".
    assert_eq!(matches("Acme Ltd", typesources()), vec!["Limited"]);
    assert!(matches("Acme Ltd.", typesources()).is_empty());

    // Multi-word terms in sources (e.g. "pty. ltd.") never match single whitespace tokens.
    let multi_only = [("Australian Pty", "pty. ltd.")];
    assert!(matches("Acme Pty. Ltd.", &multi_only).is_empty());
}

#[test]
fn custom_classification_sources_and_empty_inputs() {
    let static_sources = [("Tech", "gmbh"), ("Corp", "ag")];
    assert_eq!(matches("Acme GmbH", &static_sources), vec!["Tech"]);

    let owned_sources = vec![
        (String::from("Nordic"), String::from("oy")),
        (String::from("Nordic"), String::from("ab")),
    ];
    assert_eq!(
        matches("Oy Acme Ab", &owned_sources),
        vec!["Nordic", "Nordic"]
    );

    assert!(matches("", typesources()).is_empty());
    assert!(matches("   \t\n ", countrysources()).is_empty());
    assert!(matches("Unmatched Name", typesources()).is_empty());
}
