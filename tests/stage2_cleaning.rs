use cleanco_rs::{CleanOptions, basename, basename_with, custom_basename, prepare_terms};

#[test]
fn upstream_basic_cleanups() {
    let cases = [
        ("name w/ suffix", "Hello World Oy"),
        ("name w/ ', ltd.'", "Hello World, ltd."),
        ("name w/ ws suffix ws", "Hello    World ltd"),
        ("name w/ suffix ws", "Hello World ltd "),
        ("name w/ suffix dot ws", "Hello World ltd. "),
        ("name w/ ws suffix dot ws", " Hello World ltd. "),
    ];
    for (label, input) in cases {
        assert_eq!(basename(input), "Hello World", "cleanup of {label} failed");
    }
}

#[test]
fn upstream_multi_type_cleanups() {
    let cases = [
        ("name + suffix", "Hello World Oy"),
        ("name + suffix (without punct)", "Hello World sro"),
        ("prefix + name", "Oy Hello World"),
        ("prefix + name + suffix", "Oy Hello World Ab"),
        ("name w/ term in middle", "Hello Oy World"),
        ("name w/ complex term in middle", "Hello pty ltd World"),
        ("name w/ mid + suffix", "Hello Oy World Ab"),
    ];
    for (label, input) in cases {
        assert_eq!(
            basename_with(input, CleanOptions::all()),
            "Hello World",
            "cleanup of {label} failed"
        );
    }
}

#[test]
fn upstream_double_cleanups() {
    let cases = [
        ("name + two prefix", "Ab Oy Hello World"),
        ("name + two suffix", "Hello World Ab Oy"),
        ("name + two in middle", "Hello Ab Oy World"),
    ];
    for (label, input) in cases {
        let first = basename_with(input, CleanOptions::all());
        let second = basename_with(&first, CleanOptions::all());
        assert_eq!(second, "Hello World", "double cleanup of {label} failed");
    }
}

#[test]
fn upstream_preserving_cleanups() {
    assert_eq!(basename("Hello, World, ltd."), "Hello, World");
    assert_eq!(basename("Hello. World, Oy"), "Hello. World");
}

#[test]
fn upstream_unicode_umlauts_and_cyrillic() {
    let cases = [
        ("name with umlaut in end", "Säätämö Oy", "Säätämö"),
        ("name with umlauts & comma", "Säätämö, Oy", "Säätämö"),
        ("name with no ending umlaut", "Säätämo Oy", "Säätämo"),
        ("name with beginning umlaut", "Äätämo Oy", "Äätämo"),
        ("name with just umlauts", "Äätämö", "Äätämö"),
        (
            "cyrillic name",
            "ОАО Новороссийский морской торговый порт",
            "Новороссийский морской торговый порт",
        ),
    ];
    let opts = CleanOptions {
        prefix: true,
        ..CleanOptions::default()
    };
    for (label, input, expected) in cases {
        assert_eq!(
            basename_with(input, opts),
            expected,
            "preserving cleanup of {label} failed"
        );
    }
}

#[test]
fn upstream_terms_with_accents() {
    assert_eq!(basename("Łoś spółka z o.o"), "Łoś");
    assert_eq!(basename("Łoś spolka z o.o"), "Łoś");
}

#[test]
fn custom_prepared_terms_and_order_sensitivity() {
    let terms = prepare_terms(["foo", "foo bar", "baz"]);
    assert_eq!(
        custom_basename("Acme Foo Bar", &terms, CleanOptions::default()),
        "Acme"
    );
    assert_eq!(
        custom_basename("Baz Acme Foo", &terms, CleanOptions::all()),
        "Acme"
    );
    assert_eq!(basename("Hello World Oy Ab"), "Hello World");
    assert_eq!(basename("Hello World Ab Oy"), "Hello World Ab");
    assert_eq!(basename(&basename("Hello World Ab Oy")), "Hello World");
}

#[test]
fn malformed_custom_terms_never_panic() {
    let malformed = vec![
        (0, vec![]),
        (1, vec![]),
        (2, vec!["onlyone".to_owned()]),
        (1, vec!["a".to_owned(), "b".to_owned()]),
        (usize::MAX, vec!["acme".to_owned()]),
        (
            usize::MAX - 1,
            vec!["acme".to_owned(), "holdings".to_owned()],
        ),
        (10_000, vec!["oversized".to_owned()]),
    ];
    assert_eq!(
        custom_basename("Acme Corp Ltd", &malformed, CleanOptions::all()),
        "Acme Corp Ltd"
    );
    assert_eq!(custom_basename("", &malformed, CleanOptions::all()), "");
    assert_eq!(
        custom_basename(
            "Acme Holdings Ltd",
            &[(usize::MAX, vec!["acme".to_owned()])],
            CleanOptions {
                suffix: false,
                prefix: false,
                middle: true,
            }
        ),
        "Acme Holdings Ltd"
    );
}

#[test]
fn python_whitespace_and_unicode_15_1_cleaning() {
    assert_eq!(basename("Acme\u{001c}Oy"), "Acme");
    assert_eq!(
        basename("\u{1c90}\u{1c91}\u{1c92} Oy"),
        "\u{1c90}\u{1c91}\u{1c92}"
    );
}

#[test]
fn differential_basename_matches_python_v2_3() {
    let fixture: Vec<(String, bool, bool, bool, String)> =
        serde_json::from_str(include_str!("fixtures/basename.json")).expect("valid basename.json");
    assert_eq!(fixture.len(), 6066);

    for (input, suffix, prefix, middle, expected) in &fixture {
        let actual = basename_with(
            input,
            CleanOptions {
                suffix: *suffix,
                prefix: *prefix,
                middle: *middle,
            },
        );
        assert_eq!(
            &actual, expected,
            "basename_with({input:?}, suffix={suffix}, prefix={prefix}, middle={middle}) mismatch"
        );
    }
}
