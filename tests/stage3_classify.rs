use std::collections::BTreeSet;

use cleanco_rs::termdata::{TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use cleanco_rs::{countrysources, matches, typesources};

#[test]
fn differential_typesources_matches_python_v2_3() {
    let fixture: Vec<(String, String)> =
        serde_json::from_str(include_str!("fixtures/typesources.json"))
            .expect("valid typesources.json");
    assert_eq!(fixture.len(), 203);

    let actual: Vec<(String, String)> = typesources()
        .iter()
        .map(|&(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
    assert_eq!(actual, fixture);
}

#[test]
fn differential_countrysources_matches_python_v2_3() {
    let fixture: Vec<(String, String)> =
        serde_json::from_str(include_str!("fixtures/countrysources.json"))
            .expect("valid countrysources.json");
    assert_eq!(fixture.len(), 417);

    let actual: Vec<(String, String)> = countrysources()
        .iter()
        .map(|&(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
    assert_eq!(actual, fixture);
}

#[test]
fn differential_matches_all_fixtures() {
    let fixture: Vec<(String, Vec<String>, Vec<String>)> =
        serde_json::from_str(include_str!("fixtures/classify.json")).expect("valid classify.json");
    assert_eq!(fixture.len(), 2585);

    let ts = typesources();
    let cs = countrysources();

    for (input, expected_types, expected_countries) in &fixture {
        let actual_types = matches(input, ts);
        assert_eq!(
            actual_types,
            expected_types
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            "type matches mismatch for {input:?}"
        );

        let actual_countries = matches(input, cs);
        assert_eq!(
            actual_countries,
            expected_countries
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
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
    assert_eq!(matches("Acme Ltd", typesources()), vec!["Limited"]);
    assert!(matches("Acme Ltd.", typesources()).is_empty());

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

    // Custom slices matching the exact lengths of typesources() (203) and countrysources() (417)
    // must not trigger the default-source pointer fast path.
    let custom_203 = vec![("Custom203", "gmbh"); 203];
    assert_eq!(matches("Acme GmbH", &custom_203).len(), 203);
    let custom_417 = vec![("Custom417", "oy"); 417];
    assert_eq!(matches("Acme Oy", &custom_417).len(), 417);
}
