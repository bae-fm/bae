#!/usr/bin/env python3
"""Writes the library that a bundle of the started bae's tests opens.

The test targets start the host app with a fresh home at TEST_TMPDIR/home and
the library this script writes. The screen bundle opens 40 albums with
flat-colour covers and a watched folder of 200 import candidates. The oldest
album has 60 tracks, and the next 39 have eight tracks each. Two albums include
a track that performs a work.
The smoke bundle opens the first six albums with tracks of half a minute.

baeAppTests looks catalogs up, so for it the script also writes the address its
tests answer the lookups on (TestCatalogs) to the run's bae folder, and the app
sends every outbound request there.

Bazel gives the test action its own temporary directory and removes it
after the run. The host reads the fixture from the same directory.

Usage: app-tests-library.py <bundle>
"""
import json
import os
import socket
import struct
import sys
import zlib

root = os.environ["TEST_TMPDIR"]
bundle, = sys.argv[1:]
os.mkdir(f"{root}/home")

if bundle == "baeAppTests":
    # A port that is free now, for the tests' server to listen on.
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    os.makedirs(f"{root}/home/.bae")
    with open(f"{root}/home/.bae/host-test-catalog-server", "w") as file:
        file.write(f"http://127.0.0.1:{port}")


def flat_png(path, red, green, blue):
    """A 64 by 64 picture of one colour, which the grid's pixel checks know
    from the album's number (`GridMotionChecks.fixtureColour`)."""
    row = b"\x00" + bytes([red, green, blue]) * 64

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    with open(path, "wb") as file:
        file.write(b"\x89PNG\r\n\x1a\n")
        file.write(chunk(b"IHDR", struct.pack(">IIBBBBB", 64, 64, 8, 2, 0, 0, 0)))
        file.write(chunk(b"IDAT", zlib.compress(row * 64)))
        file.write(chunk(b"IEND", b""))


def cover(index):
    # Distinct colours, none near the page, the panel or the text.
    path = f"{root}/cover-{index:02d}.png"
    flat_png(path, 40 + index * 53 % 190, 60 + index * 97 % 170, 90 + index * 29 % 150)
    return path


albums = [
    {
        "title": f"Album {index:02d}",
        "cover": cover(index),
        "artists": ["Artist"],
        # The oldest album has tracks enough for a detail taller than any
        # window of the grid tests.
        "tracks": [
            f"Album {index:02d} Track {track}"
            for track in range(1, 61 if index == 0 else 9)
        ],
    }
    for index in range(6 if bundle == "baeAppSmokeTests" else 40)
]
# Two works for the composers view and search: a track of the sixth and of the
# seventh album each performs one, by a composer of its own.
works = [
    {
        "title": f"Work {number:02d}",
        "composers": [f"Composer {number:02d}"],
        "tracks": [
            {"album": f"Album {index:02d}", "track": f"Album {index:02d} Track 1"}
        ],
        "part_of": None,
    }
    for number, index in enumerate([5, 6], start=1)
]
if bundle == "baeAppSmokeTests":
    works = []
fixture = {"albums": albums, "watched_folders": [], "playlists": [], "works": works}
if bundle == "baeAppSmokeTests":
    # Tracks that outlast the test that plays one.
    fixture["track_seconds"] = 30

if bundle == "baeAppTests":
    # The import list tests read one watched folder of 200 candidates, each
    # state of Found's in turn, with no files on disk: enough rows to page, scroll
    # and select all.
    states = [
        "not_looked_up",
        "needs_you",
        "identified",
        "unmatched",
        "lookup_error",
        "error",
        "import_error",
    ]
    candidates = [
        {
            "folder": f"Release {index:03d}",
            "tracks": ["01 Track.flac", "02 Track.flac"],
            "state": states[index % len(states)],
        }
        for index in range(200)
    ]
    fixture["watched_folders"] = [
        {"path": f"{root}/music", "candidates": candidates}
    ]

with open(f"{root}/library.json", "w") as file:
    json.dump(fixture, file)
