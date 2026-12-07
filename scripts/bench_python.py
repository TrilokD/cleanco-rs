#!/usr/bin/env python3
"""Reproducible Python benchmark against pinned cleanco v2.3.

Usage:
    python scripts/bench_python.py --upstream-dir <path-to-cleanco-v2.3>
"""

from __future__ import annotations

import argparse
import json
import pathlib
import statistics
import subprocess
import sys
import time

EXPECTED_COMMIT = "6567188f77e979edc2ea627b04d339144c9c02ae"


def verify_upstream_commit(upstream_dir: pathlib.Path) -> None:
    commit = subprocess.check_output(
        ["git", "-C", str(upstream_dir), "rev-parse", "HEAD"],
        text=True,
    ).strip()
    if commit != EXPECTED_COMMIT:
        raise RuntimeError(
            f"Upstream commit mismatch: expected {EXPECTED_COMMIT}, found {commit}"
        )


def bench_single(name: str, fn, iterations: int = 10_000, rounds: int = 10) -> dict:
    for _ in range(500):
        fn()
    samples_ns: list[float] = []
    for _ in range(rounds):
        t0 = time.perf_counter_ns()
        for _ in range(iterations):
            fn()
        t1 = time.perf_counter_ns()
        samples_ns.append((t1 - t0) / iterations)
    return {
        "name": name,
        "median_ns": statistics.median(samples_ns),
        "mean_ns": statistics.mean(samples_ns),
        "min_ns": min(samples_ns),
        "max_ns": max(samples_ns),
    }


def bench_batch(name: str, fn, inputs: list[str], rounds: int = 7) -> dict:
    fn(inputs[:50])
    samples_ms: list[float] = []
    for _ in range(rounds):
        t0 = time.perf_counter_ns()
        fn(inputs)
        t1 = time.perf_counter_ns()
        samples_ms.append((t1 - t0) / 1_000_000.0)
    med_ms = statistics.median(samples_ms)
    return {
        "name": name,
        "count": len(inputs),
        "median_ms": med_ms,
        "mean_ms": statistics.mean(samples_ms),
        "throughput_elem_per_s": len(inputs) / (med_ms / 1000.0),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--module",
        choices=("cleanco", "cleanco_rs"),
        default="cleanco",
        help="Python module to benchmark (default: cleanco)",
    )
    parser.add_argument(
        "--upstream-dir",
        type=pathlib.Path,
        default=None,
        help="Path to local cleanco git checkout at tag 2.3 (required for --module cleanco)",
    )
    parser.add_argument(
        "--fixtures",
        type=pathlib.Path,
        default=pathlib.Path("tests/fixtures/normalization.json"),
        help="Path to normalization.json fixture file",
    )
    args = parser.parse_args()

    if args.module == "cleanco":
        if args.upstream_dir is None:
            raise RuntimeError("--upstream-dir is required when --module cleanco")
        verify_upstream_commit(args.upstream_dir)
        sys.path.insert(0, str(args.upstream_dir))
        from cleanco import basename, countrysources, matches, typesources  # type: ignore
        from cleanco.clean import remove_accents  # type: ignore
    else:
        from cleanco_rs import basename, countrysources, matches, typesources  # type: ignore

        remove_accents = None

    ts = typesources()
    cs = countrysources()

    rows = json.loads(args.fixtures.read_text(encoding="utf-8"))
    batch_inputs = [row[0] for row in rows]

    single_results = [
        bench_single("basename_ascii_suffix", lambda: basename("Some Big Pharma, LLC")),
        bench_single("basename_unicode_suffix", lambda: basename("Łoś spółka z o.o.")),
        bench_single(
            "basename_with_all_flags",
            lambda: basename(
                "Oy Hello Pty. Ltd. World Ab", suffix=True, prefix=True, middle=True
            ),
        ),
        bench_single(
            "matches_typesources", lambda: matches("Some Big Pharma, LLC", ts)
        ),
        bench_single("matches_countrysources", lambda: matches("MyCompany Ltd", cs)),
    ]
    if remove_accents is not None:
        single_results.extend(
            [
                bench_single(
                    "remove_accents_ascii",
                    lambda: remove_accents("Some Big Pharma, LLC"),
                ),
                bench_single(
                    "remove_accents_unicode",
                    lambda: remove_accents("Säätämö Straße Łoś ОАО"),
                ),
            ]
        )

    batch_results = [
        bench_batch(
            "batch_basename_2022",
            lambda items: [basename(s) for s in items],
            batch_inputs,
        ),
        bench_batch(
            "batch_matches_typesources_2022",
            lambda items: [matches(s, ts) for s in items],
            batch_inputs,
        ),
        bench_batch(
            "batch_matches_countrysources_2022",
            lambda items: [matches(s, cs) for s in items],
            batch_inputs,
        ),
    ]

    print(
        json.dumps(
            {
                "module": args.module,
                "python_version": sys.version.split()[0],
                "upstream_commit": EXPECTED_COMMIT if args.module == "cleanco" else None,
                "single": single_results,
                "batch": batch_results,
            },
            indent=2,
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
