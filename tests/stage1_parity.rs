use cleanco_rs::termdata::{NON_NFKD_MAP, TERMS_BY_COUNTRY, TERMS_BY_TYPE};
use cleanco_rs::{
    get_unique_terms, normalized, prepare_default_terms, prepare_terms, remove_accents,
    strip_punct, strip_tail,
};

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
    let fixture: Vec<(usize, Vec<String>)> =
        serde_json::from_str(include_str!("fixtures/prepared_terms.json"))
            .expect("valid prepared_terms.json");
    assert_eq!(fixture.len(), 321);

    let actual = prepare_default_terms();
    assert_eq!(actual, fixture);
}

#[test]
fn differential_normalization_and_stripping_match_python_v2_3() {
    let fixture: Vec<(String, String, String, String)> =
        serde_json::from_str(include_str!("fixtures/normalization.json"))
            .expect("valid normalization.json");
    assert_eq!(fixture.len(), 2025);

    for (input, expected_norm, expected_punct, expected_tail) in &fixture {
        let actual_norm = normalized(input);
        assert_eq!(
            &actual_norm, expected_norm,
            "normalized({input:?}) mismatch"
        );

        let actual_punct = strip_punct(&actual_norm);
        assert_eq!(
            &actual_punct, expected_punct,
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
fn edge_cases_empty_whitespace_punctuation_and_unicode_15_1() {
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

    // Georgian Mtavruli (Unicode 11+ / 15.1.0 casefold)
    assert_eq!(
        normalized("\u{1c90}\u{1c91}\u{1c92}"),
        "\u{10d0}\u{10d1}\u{10d2}"
    );
    // Unicode 15.1.0 vs 16.0 NFKD preservation
    assert_eq!(
        normalized("\u{0558}\u{209d}\u{a7f1}"),
        "\u{0558}\u{209d}\u{a7f1}"
    );
    // Canonical combining mark reordering + Mn filtering
    assert_eq!(normalized("a\u{0323}\u{0302}"), "a");
    assert_eq!(normalized("a\u{0302}\u{0323}"), "a");
    assert_eq!(normalized("\u{0142}\u{0301}"), "l");
    assert_eq!(
        normalized("\u{0915}\u{093c}\u{094d}\u{0937}"),
        "\u{0915}\u{0937}"
    );
    // R-02 regression: NFKD override char followed by non-Mn combining marks (ccc 226 then 224)
    assert_eq!(
        normalized("\u{0558}\u{1D16D}\u{302E}"),
        "\u{0558}\u{302E}\u{1D16D}"
    );
    assert_eq!(
        normalized("\u{209d}\u{1D16D}\u{302E}\u{a7f1}"),
        "\u{209d}\u{302E}\u{1D16D}\u{a7f1}"
    );
}
