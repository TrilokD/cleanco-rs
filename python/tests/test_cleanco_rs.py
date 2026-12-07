"""Python test suite for cleanco_rs bindings against upstream Cleanco v2.3 & JSON fixtures."""

from __future__ import annotations

import json
import pathlib
import sys

import cleanco_rs

FIXTURES_DIR = pathlib.Path(__file__).resolve().parents[2] / "tests" / "fixtures"


def test_upstream_basic_cleanups() -> None:
    cases = {
        "name w/ suffix": "Hello World Oy",
        "name w/ ', ltd.'": "Hello World, ltd.",
        "name w/ ws suffix ws": "Hello    World ltd",
        "name w/ suffix ws": "Hello World ltd ",
        "name w/ suffix dot ws": "Hello World ltd. ",
        "name w/ ws suffix dot ws": " Hello World ltd. ",
    }
    for name, value in cases.items():
        assert cleanco_rs.basename(value) == "Hello World", name


def test_upstream_multi_type_cleanups() -> None:
    cases = {
        "name + suffix": "Hello World Oy",
        "name + suffix (without punct)": "Hello World sro",
        "prefix + name": "Oy Hello World",
        "prefix + name + suffix": "Oy Hello World Ab",
        "name w/ term in middle": "Hello Oy World",
        "name w/ complex term in middle": "Hello pty ltd World",
        "name w/ mid + suffix": "Hello Oy World Ab",
    }
    for name, value in cases.items():
        assert (
            cleanco_rs.basename(value, prefix=True, suffix=True, middle=True)
            == "Hello World"
        ), name


def test_upstream_double_cleanups() -> None:
    cases = {
        "name + two prefix": "Ab Oy Hello World",
        "name + two suffix": "Hello World Ab Oy",
        "name + two in middle": "Hello Ab Oy World",
    }
    for name, value in cases.items():
        first = cleanco_rs.basename(value, prefix=True, suffix=True, middle=True)
        second = cleanco_rs.basename(first, prefix=True, suffix=True, middle=True)
        assert second == "Hello World", name


def test_upstream_preserving_cleanups() -> None:
    assert cleanco_rs.basename("Hello, World, ltd.") == "Hello, World"
    assert cleanco_rs.basename("Hello. World, Oy") == "Hello. World"


def test_upstream_unicode_and_accents() -> None:
    unicode_cases = [
        ("Säätämö Oy", "Säätämö"),
        ("Säätämö, Oy", "Säätämö"),
        ("Säätämo Oy", "Säätämo"),
        ("Äätämo Oy", "Äätämo"),
        ("Äätämö", "Äätämö"),
        (
            "ОАО Новороссийский морской торговый порт",
            "Новороссийский морской торговый порт",
        ),
    ]
    for variation, expected in unicode_cases:
        assert cleanco_rs.basename(variation, prefix=True) == expected

    assert cleanco_rs.basename("Łoś spółka z o.o", suffix=True) == "Łoś"
    assert cleanco_rs.basename("Łoś spolka z o.o", suffix=True) == "Łoś"


def test_prepare_default_terms_fixture() -> None:
    expected = json.loads((FIXTURES_DIR / "prepared_terms.json").read_text("utf-8"))
    actual = cleanco_rs.prepare_default_terms()
    assert [list(x) for x in actual] == expected
    # Deterministic across repeated calls
    assert actual == cleanco_rs.prepare_default_terms()


def test_custom_basename_and_kwargs() -> None:
    terms = [(2, ["foo", "bar"]), (1, ["baz"])]
    assert cleanco_rs.custom_basename("Acme Foo Bar", terms) == "Acme"
    assert (
        cleanco_rs.custom_basename(
            "Baz Acme Foo Bar", terms, prefix=True, suffix=True, unused_kwarg=123
        )
        == "Acme"
    )
    assert cleanco_rs.basename("Acme Foo Bar", terms=terms) == "Acme"
    # R-01 regression: usize::MAX and malformed terms from Python must not panic or hang
    usize_max = (1 << 64) - 1
    malformed = [(usize_max, ["acme"]), (usize_max - 1, ["a", "b"]), (0, []), (1, [])]
    assert (
        cleanco_rs.custom_basename(
            "Acme Holdings Ltd", malformed, suffix=False, prefix=False, middle=True
        )
        == "Acme Holdings Ltd"
    )
    assert (
        cleanco_rs.basename(
            "Acme Holdings Ltd", terms=malformed, suffix=False, prefix=False, middle=True
        )
        == "Acme Holdings Ltd"
    )


def test_differential_basename_fixtures() -> None:
    cases = json.loads((FIXTURES_DIR / "basename.json").read_text("utf-8"))
    assert len(cases) == 6066
    for s, suffix, prefix, middle, expected in cases:
        assert (
            cleanco_rs.basename(s, suffix=suffix, prefix=prefix, middle=middle)
            == expected
        )


def test_differential_classify_fixtures() -> None:
    ts_expected = json.loads((FIXTURES_DIR / "typesources.json").read_text("utf-8"))
    cs_expected = json.loads((FIXTURES_DIR / "countrysources.json").read_text("utf-8"))
    ts = cleanco_rs.typesources()
    cs = cleanco_rs.countrysources()
    assert [list(x) for x in ts] == ts_expected
    assert [list(x) for x in cs] == cs_expected

    cases = json.loads((FIXTURES_DIR / "classify.json").read_text("utf-8"))
    assert len(cases) == 2585
    for s, expected_types, expected_countries in cases:
        assert cleanco_rs.matches(s, ts) == expected_types
        assert cleanco_rs.matches(s, cs) == expected_countries

    assert cleanco_rs.matches("Acme GmbH", [("Tech", "gmbh")]) == ["Tech"]


def test_upstream_test_suite_compat_runner() -> None:
    # Verify cleanco_rs exposes all top-level cleanco v2.3 symbols
    for sym in (
        "basename",
        "prepare_default_terms",
        "typesources",
        "countrysources",
        "matches",
    ):
        assert hasattr(cleanco_rs, sym)
    assert sys.version_info >= (3, 10)
