#!/usr/bin/env python3
"""Fails when a release bridge exports what its kind or edition leaves out,
or when the dev bridge lacks a name that the release check looks for.

A release build has no dev reset, no test keyring and no test hooks, and the baeium edition
has neither OAuth nor CloudKit. Each name below is a bridge function that a
feature adds, as its Swift binding names it. The dev bindings must export every
name, so a rename fails instead of leaving the release check testing nothing.

Usage: release_exports_test.py --dev FILE...
       release_exports_test.py --bae FILE... --baeium FILE...
The first form checks the dev bridge and the second the release editions. Each
list is the Swift bindings of one configuration.
"""

import argparse
import re
import sys

# What the `dev-reset`, `test-keyring` and `test-hooks` features add.
DEV_ONLY = [
    "devReset",
    "readDevResetProfile",
    "withTestKeyring",
    # What the `test-hooks` feature adds.
    "initAppOnFixture",
    "coreWorkCount",
    "undeliveredLiveQueryChanges",
    "bridgeAlbumGridScrollInsideContent",
    "bridgeAlbumGridCardsInOwnRows",
    "bridgeAlbumGridHeldCardStays",
    "bridgeAlbumGridCardsFollowPath",
    "bridgeAlbumGridDetailMovesItsHeight",
    "bridgeAlbumGridDetailShrinks",
    "bridgeAlbumGridRowsFollowDetail",
    "bridgeAlbumGridDetailStays",
    "bridgeAlbumGridArrivalsMoveUp",
    "bridgeAlbumGridHeadingFollowsCard",
    "bridgeAlbumGridRegroupShowsOneGrid",
]

# What the `oauth-providers` and `cloudkit` features add. availableCloudProviders
# stays in every edition.
CLOUD = [
    "useCloudkit",
    "signIn",
    "signInAgain",
    "setupOauthStorage",
    "onedriveRoot",
    "onedriveFolders",
    "createOnedriveFolder",
    "dropboxSharedFolders",
    "createDropboxSharedFolder",
    "setOauthClients",
]


def read(paths):
    """The text of the Swift files among `paths`."""
    return "".join(open(path, encoding="utf-8").read() for path in paths if path.endswith(".swift"))


def exports(bindings, name):
    # `func`, because an enum case of the same name, such as BridgeSyncFix's
    # signIn, is in every edition's bindings.
    return re.search(r"\bfunc\s+%s\(" % re.escape(name), bindings) is not None


def dev_failures(dev):
    return [
        f"the dev bindings no longer export {name}: update this list"
        for name in DEV_ONLY + CLOUD
        if not exports(dev, name)
    ]


def release_failures(bae, baeium):
    failures = []
    for name in DEV_ONLY:
        for edition, bindings in (("bae", bae), ("baeium", baeium)):
            if exports(bindings, name):
                failures.append(f"the {edition} release exports {name}, which only a dev build has")
    for name in CLOUD:
        if not exports(bae, name):
            failures.append(f"the bae release lacks {name}")
        if exports(baeium, name):
            failures.append(f"the baeium release exports {name}, which its edition leaves out")
    return failures


def main():
    parser = argparse.ArgumentParser()
    for configuration in ("dev", "bae", "baeium"):
        parser.add_argument("--" + configuration, nargs="+")
    args = parser.parse_args()

    given = (args.dev is not None, args.bae is not None, args.baeium is not None)
    if given == (True, False, False):
        failures = dev_failures(read(args.dev))
    elif given == (False, True, True):
        failures = release_failures(read(args.bae), read(args.baeium))
    else:
        parser.error("give --dev, or both --bae and --baeium")
    if failures:
        sys.exit("\n".join(failures))


if __name__ == "__main__":
    main()
