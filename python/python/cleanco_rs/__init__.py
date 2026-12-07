"""Unofficial, compatibility-first Rust-backed Python bindings for Cleanco v2.3."""

from __future__ import annotations

from typing import Any, Optional, Sequence

from . import _cleanco_rs

PreparedTerms = Sequence[tuple[int, Sequence[str]]]
ClassificationSources = Sequence[tuple[str, str]]

__all__ = [
    "basename",
    "custom_basename",
    "prepare_default_terms",
    "typesources",
    "countrysources",
    "matches",
]
__version__ = "0.1.1"


def prepare_default_terms() -> list[tuple[int, list[str]]]:
    """Construct the deterministic prepared term structure for basename extraction."""
    return _cleanco_rs.prepare_default_terms()


def custom_basename(
    name: str,
    terms: PreparedTerms,
    suffix: bool = True,
    prefix: bool = False,
    middle: bool = False,
    **kwargs: Any,
) -> str:
    """Return a cleaned base version of ``name`` using custom prepared ``terms``."""
    return _cleanco_rs.custom_basename(
        name, terms, suffix=suffix, prefix=prefix, middle=middle, **kwargs
    )


def basename(
    name: str,
    terms: Optional[PreparedTerms] = None,
    suffix: bool = True,
    prefix: bool = False,
    middle: bool = False,
    **kwargs: Any,
) -> str:
    """Return a cleaned base version of ``name`` using default (or custom) terms."""
    return _cleanco_rs.basename(
        name, terms=terms, suffix=suffix, prefix=prefix, middle=middle, **kwargs
    )


def typesources() -> list[tuple[str, str]]:
    """Return ``(business_type, term)`` pairs sorted by term length descending."""
    return _cleanco_rs.typesources()


def countrysources() -> list[tuple[str, str]]:
    """Return ``(country, term)`` pairs sorted by term length descending."""
    return _cleanco_rs.countrysources()


def matches(name: str, sources: ClassificationSources) -> list[str]:
    """Return business types or countries matching legal terms in ``name``."""
    return _cleanco_rs.matches(name, sources)
