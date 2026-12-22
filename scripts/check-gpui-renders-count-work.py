#!/usr/bin/env python3
"""Require stateful GPUI app views to count their renders in debug builds."""

from __future__ import annotations

import argparse
from pathlib import Path

from source_tokens import add_package_arguments, bracket_pairs, listed_files, package_of, tokenize

APP = "apps/bae-gpui/"
# The motion recorder and shot staging own their measurements.
MEASUREMENT_CRATES = ("motion/", "shot-staging/", "shots-harness/")
DEBUG = ["#", "[", "cfg", "(", "debug_assertions", ")", "]"]
COUNTER = ["ViewWorkCounter", "::", "render", "("]


def skip_arguments(words: list[str], pairs: dict[int, int], index: int) -> int:
    while words[index] not in ("{", ";", "}"):
        index = pairs[index] + 1 if words[index] in ("(", "[") else index + 1
    return index


def problems(source: str) -> list[tuple[int, str]]:
    tokens = tokenize(source, "rust")
    words = [token.text for token in tokens]
    pairs = bracket_pairs(tokens)
    violations = []
    for index, word in enumerate(words):
        if word != "Render" or words[index + 1 : index + 2] != ["for"]:
            continue
        opening = skip_arguments(words, pairs, index + 2)
        if words[opening] != "{":
            continue
        closing = pairs[opening]
        for method in range(opening + 1, closing):
            if words[method : method + 2] != ["fn", "render"]:
                continue
            body = skip_arguments(words, pairs, method + 2)
            markers = [
                call
                for call in range(body + 1, pairs[body])
                if words[call : call + len(COUNTER)] == COUNTER
            ]
            if len(markers) != 1:
                violations.append(
                    (tokens[method].line, "A GPUI render must call ViewWorkCounter::render once")
                )
                break
            statement = markers[0]
            while words[statement - 1] == "::" and words[statement - 2].isidentifier():
                statement -= 2
            if words[body + 1 : statement] != DEBUG:
                violations.append(
                    (tokens[method].line, "Start render with a counter guarded by debug_assertions")
                )
            break
    return violations


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).absolute().parent.parent)
    add_package_arguments(parser)
    args = parser.parse_args()
    package = package_of(args)
    failed = False
    for name in listed_files(args.root, APP):
        relative = name.removeprefix(APP)
        if relative.startswith(MEASUREMENT_CRATES) or name.endswith("_tests.rs"):
            continue
        if not name.endswith(".rs") or (package is not None and not package.holds(name)):
            continue
        for line, message in problems((args.root / name).read_text()):
            failed = True
            print(f"{name}:{line}: {message}")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
