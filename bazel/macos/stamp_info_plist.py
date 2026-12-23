"""Writes a release app's Info.plist.

Usage: stamp_info_plist.py TEMPLATE STATUS OUT [--set KEY=VALUE]... [--replace OLD=NEW]...

TEMPLATE is the Info.plist to start from. STATUS is Bazel's stable status file,
whose lines are `STABLE_NAME value`
(bazel/workspace_status.sh): each stamp that it holds goes to its key (STAMPS),
and one it lacks, as every build with no `--stamp` does, leaves the key empty.
Each `--replace` replaces a text in every string of the plist. The version keys
come out, since the app's `version` sets them.
"""

import argparse
import plistlib
import sys

# The status file's name for each stamp, and the Info.plist key it fills.
STAMPS = {
    "BAE_GIT_COMMIT": "BaeGitCommit",
    "BAE_COVEN_REV": "BaeCovenRev",
    "BAE_ENVIRONMENT": "BaeEnvironment",
    "BAE_DATADOG_SITE": "BaeDatadogSite",
    "BAE_DATADOG_CLIENT_TOKEN": "BaeDatadogClientToken",
    "BAE_SENTRY_DSN": "BaeSentryDsn",
}

VERSION_KEYS = ["CFBundleShortVersionString", "CFBundleVersion"]


def status(path):
    """The status file's names and values."""
    values = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            name, _, value = line.rstrip("\n").partition(" ")
            values[name.removeprefix("STABLE_")] = value
    return values


def replaced(value, replacements):
    """`value` with each replacement made in every string inside it."""
    if isinstance(value, str):
        for old, new in replacements:
            value = value.replace(old, new)
        return value
    if isinstance(value, list):
        return [replaced(item, replacements) for item in value]
    if isinstance(value, dict):
        return {key: replaced(item, replacements) for key, item in value.items()}
    return value


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("template")
    parser.add_argument("status")
    parser.add_argument("out")
    parser.add_argument("--set", action="append", default=[])
    parser.add_argument("--replace", action="append", default=[])
    args = parser.parse_args()

    with open(args.template, "rb") as template:
        plist = plistlib.load(template)
    for key in VERSION_KEYS:
        plist.pop(key, None)
    stamped = status(args.status)
    for name, key in STAMPS.items():
        plist[key] = stamped.get(name, "")
    for entry in args.set:
        key, _, value = entry.partition("=")
        if key not in plist:
            sys.exit(f"{key} is no key of {args.template}")
        plist[key] = value
    replacements = [tuple(entry.split("=", 1)) for entry in args.replace]
    with open(args.out, "wb") as out:
        plistlib.dump(replaced(plist, replacements), out)


if __name__ == "__main__":
    main()
