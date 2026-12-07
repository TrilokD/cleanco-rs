#!/usr/bin/env python3
"""Generate differential test fixtures from pinned Python cleanco v2.3.

Usage:
    python scripts/generate_fixtures.py --upstream-dir <path-to-cleanco-v2.3>
"""

from __future__ import annotations

import argparse
import csv
import itertools
import pathlib
import random
import subprocess
import sys

EXPECTED_COMMIT = "6567188f77e979edc2ea627b04d339144c9c02ae"


def rust_str_literal(s: str) -> str:
    out = ['"']
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif ord(ch) < 0x20:
            out.append(f"\\u{{{ord(ch):x}}}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def verify_upstream_commit(upstream_dir: pathlib.Path) -> None:
    commit = subprocess.check_output(
        ["git", "-C", str(upstream_dir), "rev-parse", "HEAD"],
        text=True,
    ).strip()
    if commit != EXPECTED_COMMIT:
        raise RuntimeError(
            f"Upstream commit mismatch: expected {EXPECTED_COMMIT}, found {commit}"
        )


def load_companies_csv(upstream_dir: pathlib.Path) -> list[str]:
    companies_csv = upstream_dir / "tests" / "companies.csv"
    rows: list[str] = []
    if companies_csv.exists():
        with companies_csv.open("r", encoding="utf-8", newline="") as f:
            reader = csv.reader(f)
            for row in reader:
                if row:
                    rows.append(row[0])
    return rows


def collect_test_inputs(upstream_dir: pathlib.Path, clean_mod) -> list[str]:
    inputs: list[str] = [
        "",
        " ",
        "   \t\n ",
        "...",
        "---",
        ".,-",
        "Hello World Oy",
        "Hello World, ltd.",
        "Hello    World ltd",
        "Hello World ltd ",
        "Hello World ltd. ",
        " Hello World ltd. ",
        "Hello, World, ltd.",
        "Hello. World, Oy",
        "Säätämö Oy",
        "Säätämö, Oy",
        "Säätämo Oy",
        "Äätämo Oy",
        "Äätämö",
        "ОАО Новороссийский морской торговый порт",
        "Łoś spółka z o.o",
        "Łoś spolka z o.o",
        "Straße GmbH & Co. KG!",
        "İstanbul A.Ş.\n",
        "Société Générale S.A. — Paris",
        "A/S Øresundsbron...",
        "Company_123!!!",
        "Company.\n",
        "Company!\n",
        "Company\r\n",
        "Company\u203f",
        "Company\uff3f",
        "ﬁrm ﬀ GmbH",
        "veř. obch. spol.",
        " i/s",
    ]

    from cleanco.non_nfkd_map import NON_NFKD_MAP

    for ch in sorted(NON_NFKD_MAP.keys(), key=ord):
        inputs.append(ch)
        inputs.append(f"X{ch}Y.")

    for term in sorted(clean_mod.get_unique_terms()):
        inputs.append(term)

    inputs.extend(load_companies_csv(upstream_dir))

    seen: set[str] = set()
    unique_inputs: list[str] = []
    for item in inputs:
        if item not in seen:
            seen.add(item)
            unique_inputs.append(item)
    return unique_inputs


def collect_basename_cases(upstream_dir: pathlib.Path, clean_mod) -> list[tuple[str, bool, bool, bool]]:
    cases: list[tuple[str, bool, bool, bool]] = []

    edge_inputs = [
        "",
        " ",
        "   \t\n ",
        "...",
        "---",
        ".,-",
        "Oy",
        "Ltd.",
        "Ab Oy",
        "Oy Ab",
        "Hello World Oy",
        "Hello World, ltd.",
        "Hello    World ltd",
        "Hello World ltd ",
        "Hello World ltd. ",
        " Hello World ltd. ",
        "Oy Hello World",
        "Oy Hello World Ab",
        "Hello Oy World",
        "Hello pty ltd World",
        "Hello Oy World Ab",
        "Ab Oy Hello World",
        "Hello World Ab Oy",
        "Hello World Oy Ab",
        "Hello Ab Oy World",
        "Hello, World, ltd.",
        "Hello. World, Oy",
        "Säätämö Oy",
        "Säätämö, Oy",
        "Säätämo Oy",
        "Äätämo Oy",
        "Äätämö",
        "ОАО Новороссийский морской торговый порт",
        "Łoś spółka z o.o",
        "Łoś spolka z o.o",
        "Acme GmbH & Co. KG",
        "Acme GmbH & Co. KG!",
        "Acme Pty. Ltd. Inc.",
        "Acme S.A.S.U. S.A.",
        "Acme Sp. z o.o. Sp.k.",
        "Straße GmbH & Co. KG",
        "Company\u203f",
        "Company\uff3f",
        "Company_123!!!",
    ]

    for s in edge_inputs:
        for suffix, prefix, middle in itertools.product((False, True), repeat=3):
            cases.append((s, suffix, prefix, middle))

    # All companies.csv entries with default basename and all-flags basename
    for company in load_companies_csv(upstream_dir):
        cases.append((company, True, False, False))
        cases.append((company, True, True, True))

    # Every unique term in prefix, middle, suffix, and standalone positions
    for term in sorted(clean_mod.get_unique_terms()):
        stripped = term.strip()
        if not stripped:
            continue
        for candidate in (
            stripped,
            f"{stripped} Acme",
            f"Acme {stripped} Holdings",
            f"Acme {stripped}",
        ):
            cases.append((candidate, True, False, False))
            cases.append((candidate, True, True, True))

    # Deterministic randomized corpus
    rng = random.Random(20261207)
    base_words = [
        "Acme",
        "Global",
        "Säätämö",
        "Łoś",
        "Straße",
        "Société",
        "Порт",
        "Tech",
        "Ventures,",
        "Holdings.",
        "Nordic-Group",
        "A&B",
    ]
    terms_list = sorted(t.strip() for t in clean_mod.get_unique_terms() if t.strip())
    tails = ["", " ", ".", "!", "...", ", ", " - "]
    flag_combos = list(itertools.product((False, True), repeat=3))

    for _ in range(500):
        parts: list[str] = []
        if rng.random() < 0.4:
            parts.append(rng.choice(terms_list))
        n_base = rng.randint(1, 3)
        for idx in range(n_base):
            parts.append(rng.choice(base_words))
            if idx == 0 and n_base > 1 and rng.random() < 0.35:
                parts.append(rng.choice(terms_list))
        if rng.random() < 0.65:
            parts.append(rng.choice(terms_list))
        if rng.random() < 0.25:
            parts.append(rng.choice(terms_list))
        sep = "  " if rng.random() < 0.15 else " "
        name = sep.join(parts) + rng.choice(tails)
        if rng.random() < 0.1:
            name = " " + name
        suffix, prefix, middle = rng.choice(flag_combos)
        cases.append((name, suffix, prefix, middle))

    # Deduplicate preserving order
    seen: set[tuple[str, bool, bool, bool]] = set()
    unique_cases: list[tuple[str, bool, bool, bool]] = []
    for c in cases:
        if c not in seen:
            seen.add(c)
            unique_cases.append(c)
    return unique_cases


def collect_classify_inputs(upstream_dir: pathlib.Path, clean_mod) -> list[str]:
    inputs: list[str] = [
        "",
        " ",
        "   \t\n ",
        "...",
        "---",
        "Acme Widgets",
        "Unmatched Organization Name",
        "MyCompany Ltd",
        "MyCompany Ltd.",
        "Some Big Pharma, LLC",
        "Acme LLC Inc",
        "Acme inc. inc corp.",
        "Acme Oy Ab",
        "Ab Oy Acme",
        "Acme GmbH & Co. KG",
        "Acme Pty. Ltd.",
        "ОАО Новороссийский морской торговый порт",
        "Łoś spółka z o.o",
        "Łoś spolka z o.o",
        "Säätämö Oy",
        "Straße GmbH & Co. KG",
        "İstanbul A.Ş.\n",
        "veř. obch. spol.",
    ]

    for term in sorted(clean_mod.get_unique_terms()):
        stripped = term.strip()
        if not stripped:
            continue
        inputs.append(stripped)
        inputs.append(f"{stripped} Acme")
        inputs.append(f"Acme {stripped}")

    inputs.extend(load_companies_csv(upstream_dir))

    rng = random.Random(20261207 + 3)
    base_words = ["Acme", "Global", "Säätämö", "Łoś", "Порт", "Tech", "Holdings"]
    terms_list = sorted(t.strip() for t in clean_mod.get_unique_terms() if t.strip())
    tails = ["", " ", ".", "!", "..."]
    for _ in range(300):
        parts: list[str] = []
        if rng.random() < 0.35:
            parts.append(rng.choice(terms_list))
        parts.append(rng.choice(base_words))
        if rng.random() < 0.7:
            parts.append(rng.choice(terms_list))
        if rng.random() < 0.3:
            parts.append(rng.choice(terms_list))
        inputs.append(" ".join(parts) + rng.choice(tails))

    seen: set[str] = set()
    unique: list[str] = []
    for item in inputs:
        if item not in seen:
            seen.add(item)
            unique.append(item)
    return unique


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--upstream-dir",
        type=pathlib.Path,
        required=True,
        help="Path to local cleanco git checkout at tag 2.3",
    )
    parser.add_argument(
        "--output",
        type=pathlib.Path,
        default=pathlib.Path("tests/common/fixtures_data.rs"),
        help="Output Rust fixture module (default: tests/common/fixtures_data.rs)",
    )
    args = parser.parse_args()

    verify_upstream_commit(args.upstream_dir)
    sys.path.insert(0, str(args.upstream_dir))
    from cleanco import classify, clean  # type: ignore

    prepared = clean.prepare_default_terms()
    inputs = collect_test_inputs(args.upstream_dir, clean)
    basename_cases = collect_basename_cases(args.upstream_dir, clean)
    type_sources = classify.typesources()
    country_sources = classify.countrysources()
    classify_inputs = collect_classify_inputs(args.upstream_dir, clean)

    lines: list[str] = [
        "// @generated by scripts/generate_fixtures.py from cleanco v2.3",
        f"// Upstream commit: {EXPECTED_COMMIT}",
        "// Do not edit manually.",
        "",
        "#![allow(dead_code)]",
        "",
        "/// Expected `prepare_default_terms()` output from Python cleanco v2.3.",
        "pub const PREPARED_TERMS_FIXTURE: &[(usize, &[&str])] = &[",
    ]

    for count, parts in prepared:
        parts_str = ", ".join(rust_str_literal(p) for p in parts)
        lines.append(f"    ({count}, &[{parts_str}]),")

    lines.extend(
        [
            "];",
            "",
            "/// `(input, normalized, strip_punct_of_normalized, strip_tail)` fixtures.",
            "pub const NORMALIZATION_FIXTURES: &[(&str, &str, &str, &str)] = &[",
        ]
    )

    for s in inputs:
        norm = clean.normalized(s)
        sp = clean.strip_punct(norm)
        st = clean.strip_tail(s)
        lines.append(
            f"    ({rust_str_literal(s)}, {rust_str_literal(norm)}, {rust_str_literal(sp)}, {rust_str_literal(st)}),"
        )

    lines.extend(
        [
            "];",
            "",
            "/// `(input, suffix, prefix, middle, expected_basename)` fixtures.",
            "pub const BASENAME_FIXTURES: &[(&str, bool, bool, bool, &str)] = &[",
        ]
    )

    for s, suffix, prefix, middle in basename_cases:
        expected = clean.basename(s, suffix=suffix, prefix=prefix, middle=middle)
        s_bool = "true" if suffix else "false"
        p_bool = "true" if prefix else "false"
        m_bool = "true" if middle else "false"
        lines.append(
            f"    ({rust_str_literal(s)}, {s_bool}, {p_bool}, {m_bool}, {rust_str_literal(expected)}),"
        )

    lines.extend(
        [
            "];",
            "",
            "/// Expected `typesources()` output from Python cleanco v2.3.",
            "pub const TYPESOURCES_FIXTURE: &[(&str, &str)] = &[",
        ]
    )

    for classifier, term in type_sources:
        lines.append(
            f"    ({rust_str_literal(classifier)}, {rust_str_literal(term)}),"
        )

    lines.extend(
        [
            "];",
            "",
            "/// Expected `countrysources()` output from Python cleanco v2.3.",
            "pub const COUNTRYSOURCES_FIXTURE: &[(&str, &str)] = &[",
        ]
    )

    for classifier, term in country_sources:
        lines.append(
            f"    ({rust_str_literal(classifier)}, {rust_str_literal(term)}),"
        )

    lines.extend(
        [
            "];",
            "",
            "/// `(input, expected_type_matches, expected_country_matches)` fixtures.",
            "pub const CLASSIFY_FIXTURES: &[(&str, &[&str], &[&str])] = &[",
        ]
    )

    for s in classify_inputs:
        t_matches = classify.matches(s, type_sources)
        c_matches = classify.matches(s, country_sources)
        t_str = ", ".join(rust_str_literal(m) for m in t_matches)
        c_str = ", ".join(rust_str_literal(m) for m in c_matches)
        lines.append(
            f"    ({rust_str_literal(s)}, &[{t_str}], &[{c_str}]),"
        )

    lines.extend(["];", ""])

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text("\n".join(lines), encoding="utf-8")
    print(
        f"Wrote {args.output}: {len(prepared)} prepared terms, {len(inputs)} normalization fixtures, {len(basename_cases)} basename fixtures, {len(type_sources)} typesources, {len(country_sources)} countrysources, {len(classify_inputs)} classify fixtures"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
