#!/usr/bin/env python3
"""Refuse a SwiftUI animation of the Mac app, the iOS app or BaeKit that no
debug count sees.

Every SwiftUI animation in the Mac app's sources (apps/bae-macos/bae/Modules), the
iOS app's (apps/bae-ios/bae/bae) and BaeKit's (apps/BaeKit/Sources) starts through
`withCountedAnimation` or `.countedAnimation(_:value:)`, which in debug builds
count it until SwiftUI removes it (an animation that repeats until its view
goes starts through `withRepeatingAnimation`, which no count sees), so a test that waits for the app to settle knows when the views
it moves stand still. The check refuses a call of `withAnimation` and a call
of `.animation(_:value:)` whose animation is not `nil`, which turns animation
off and starts none. Core Animation's calls, whose first argument has a
label, are no SwiftUI animation.

Every Core Animation transaction there with a completion commits through
`commitCountedTransaction`, which in debug builds counts it until its
completion has run, so a test that waits for the app to settle also waits for
the work the completion does. The check refuses a call of
`CATransaction.setCompletionBlock` outside the file that defines that helper.
The check reads the tracked Swift files there, or the files named as
arguments.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from source_tokens import Token, bracket_pairs, listed_files, tokenize

SOURCES = ("apps/bae-macos/bae/Modules/", "apps/bae-ios/bae/Modules/", "apps/BaeKit/Sources/")
# The file of `commitCountedTransaction`, the one caller of
# `CATransaction.setCompletionBlock`.
COUNTED_TRANSACTION = "apps/BaeKit/Sources/BaeKitViews/RunningAnimations.swift"


def is_call(tokens: list[Token], index: int) -> bool:
    following = index + 1
    return (
        following < len(tokens)
        and tokens[following].kind == "punct"
        and tokens[following].text == "("
    )


def top_level_labels(
    tokens: list[Token], opening: int, closing: int, pairs: dict[int, int]
) -> tuple[list[str], int]:
    """The labels of the call's arguments between `opening` and `closing`,
    with an empty label for an unlabeled argument, and the token count of
    the first argument."""
    labels: list[str] = []
    first_length = 0
    start = opening + 1
    index = start
    while index <= closing:
        token = tokens[index]
        at_end = index == closing
        if at_end or (token.kind == "punct" and token.text == ","):
            if index > start:
                labeled = (
                    tokens[start].kind == "id"
                    and start + 1 < index
                    and tokens[start + 1].kind == "punct"
                    and tokens[start + 1].text == ":"
                )
                labels.append(tokens[start].text if labeled else "")
                if len(labels) == 1:
                    first_length = index - start
            start = index + 1
        elif token.kind == "punct" and token.text in "([{" and index in pairs:
            index = pairs[index]
        index += 1
    return labels, first_length


def problems_in(
    tokens: list[Token], counts_transactions: bool = False
) -> list[tuple[int, str]]:
    """The uncounted animations of `tokens`; `counts_transactions` when the
    tokens are those of `commitCountedTransaction`'s file."""
    pairs = bracket_pairs(tokens)
    problems = []
    for index, token in enumerate(tokens):
        if token.kind != "id":
            continue
        if (
            token.text == "setCompletionBlock"
            and not counts_transactions
            and index > 1
            and tokens[index - 1].text == "."
            and tokens[index - 2].text == "CATransaction"
        ):
            problems.append(
                (token.line, "`CATransaction.setCompletionBlock` ends a "
                 "transaction no count sees; call `commitCountedTransaction`")
            )
            continue
        if not is_call(tokens, index):
            continue
        if token.text == "withAnimation":
            problems.append(
                (token.line, "`withAnimation` starts an animation no count sees; "
                 "call `withCountedAnimation`")
            )
            continue
        dotted = index > 0 and tokens[index - 1].text == "."
        if token.text != "animation" or not dotted:
            continue
        opening = index + 1
        labels, first_length = top_level_labels(
            tokens, opening, pairs[opening], pairs
        )
        if not labels or labels[0] != "" or "value" not in labels:
            continue
        turns_off = first_length == 1 and tokens[opening + 1].text == "nil"
        if not turns_off:
            problems.append(
                (token.line, "`.animation(_:value:)` starts an animation no "
                 "count sees; use `.countedAnimation(_:value:)`")
            )
    return problems


def check(root: Path, names: list[str] | None = None) -> list[str]:
    """The uncounted animations in the tracked Swift files of SOURCES, or in
    `names` alone."""
    violations = []
    for relative in names if names else listed_files(root, *SOURCES):
        if not relative.startswith(SOURCES) or not relative.endswith(".swift"):
            continue
        path = root / relative
        if not path.is_file():
            continue
        tokens = tokenize(path.read_text(), "swift")
        for line, problem in problems_in(
            tokens, counts_transactions=relative == COUNTED_TRANSACTION
        ):
            violations.append(f"{relative}:{line}: {problem}")
    return violations


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).absolute().parent.parent,
        help="repository root",
    )
    parser.add_argument(
        "files",
        nargs="*",
        help="repo-relative files to check; every tracked file when none",
    )
    args = parser.parse_args()
    violations = check(args.root, args.files)
    for violation in violations:
        print(violation)
    return 1 if violations else 0


if __name__ == "__main__":
    sys.exit(main())
