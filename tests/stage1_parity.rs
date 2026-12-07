#[path = "common/fixtures_data.rs"]
mod fixtures_data;

use cleanco_rs::termdata::{NON_NFKD_MAP, TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use cleanco_rs::{
    get_unique_terms, normalized, prepare_default_terms, prepare_terms, remove_accents,
    strip_punct, strip_tail,
};
use fixtures_data::{NORMALIZATION_FIXTURES, PREPARED_TERMS_FIXTURE};

#[test]
fn data_integrity_counts() {
    assert_eq!(TERMS_BY_TYPE.len(), 16);
    let type_entries: usize = TERMS_BY_TYPE.iter().map(|(_, terms)| terms.len()).sum();
    assert_eq!(type_entries, 203);

    assert_eq!(TERMS_BY_COUNTRY.len(), 67);
    let country_entries: usize = TERMS_BY_COUNTRY.iter().map(|(_, terms)| terms.len()).sum();
    assert_eq!(country_entries, 417);

    assert_eq!(NON_NFKD_MAP.len(), 172);
    assert!(
        NON_NFKD_MAP.windows(2).all(|w| w[0].0 < w[1].0),
        "NON_NFKD_MAP must be strictly sorted by char key"
    );

    assert_eq!(get_unique_terms().len(), 321);
    assert_eq!(prepare_default_terms().len(), 321);
}

#[test]
fn differential_prepare_default_terms_matches_python_v2_3() {
    let actual = prepare_default_terms();
    assert_eq!(actual.len(), PREPARED_TERMS_FIXTURE.len());

    for (idx, ((actual_len, actual_parts), &(expected_len, expected_parts))) in
        actual.iter().zip(PREPARED_TERMS_FIXTURE.iter()).enumerate()
    {
        assert_eq!(
            *actual_len, expected_len,
            "token count mismatch at index {idx}: actual={actual_parts:?}, expected={expected_parts:?}"
        );
        let actual_refs: Vec<&str> = actual_parts.iter().map(String::as_str).collect();
        assert_eq!(
            actual_refs.as_slice(),
            expected_parts,
            "tokens mismatch at index {idx}"
        );
    }
}

#[test]
fn differential_normalization_and_stripping_match_python_v2_3() {
    for &(input, expected_norm, expected_punct, expected_tail) in NORMALIZATION_FIXTURES {
        let actual_norm = normalized(input);
        assert_eq!(actual_norm, expected_norm, "normalized({input:?}) mismatch");

        let actual_punct = strip_punct(&actual_norm);
        assert_eq!(
            actual_punct, expected_punct,
            "strip_punct(normalized({input:?})) mismatch"
        );

        let actual_tail = strip_tail(input);
        assert_eq!(actual_tail, expected_tail, "strip_tail({input:?}) mismatch");
    }
}

#[test]
fn prepare_terms_is_deterministic_regardless_of_input_order() {
    let forward = ["aaa", "bbb", "ccc", "b b", "a a", "a b c"];
    let backward = ["a b c", "a a", "b b", "ccc", "bbb", "aaa"];

    let res1 = prepare_terms(forward);
    let res2 = prepare_terms(backward);
    assert_eq!(res1, res2);
    assert_eq!(
        res1,
        vec![
            (3, vec!["a".into(), "b".into(), "c".into()]),
            (2, vec!["a".into(), "a".into()]),
            (2, vec!["b".into(), "b".into()]),
            (1, vec!["aaa".into()]),
            (1, vec!["bbb".into()]),
            (1, vec!["ccc".into()]),
        ]
    );
}

#[test]
fn edge_cases_empty_whitespace_punctuation_and_unicode() {
    assert_eq!(remove_accents(""), "");
    assert_eq!(strip_punct(""), "");
    assert_eq!(strip_tail(""), "");

    assert_eq!(strip_tail("   \t\n "), "");
    assert_eq!(strip_tail("..."), "...");
    assert_eq!(strip_tail("---"), "");
    assert_eq!(strip_tail("Company.\n"), "Company.");
    assert_eq!(strip_tail("Company_123!!!"), "Company_123");
    // Non-underscore Unicode Pc connector punctuation is NOT \w in Python `re`.
    assert_eq!(strip_tail("Company\u{203f}"), "Company");
    assert_eq!(strip_tail("Company\u{ff3f}"), "Company");

    assert_eq!(strip_punct("a.b,c-d"), "abcd");
    assert_eq!(normalized("Straße GmbH"), "strasse gmbh");
    assert_eq!(normalized("Łoś spółka z o.o."), "los spolka z o.o.");
    assert_eq!(normalized("Säätämö Oy"), "saatamo oy");
    assert_eq!(normalized("İstanbul"), "istanbul");
    assert_eq!(normalized("ﬁrm ﬀ"), "firm ff");
    assert_eq!(normalized("ОАО Порт"), "оао порт");
}
