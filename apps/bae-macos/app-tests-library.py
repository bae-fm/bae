#!/usr/bin/env python3
"""Writes the library that a bundle of the started bae's tests opens.

The `baeApp` schemes start the host app on a fresh home, <root>/home, and the
library written here (apps/bae-macos/bae/project.yml), which the bundle's tests read
and none writes, but the playing bundle's Previous test, which moves playback
and so leaves its other tests to read the playing track from the bar: 40 albums
of 8 tracks, the oldest of 60, each with a cover of one flat colour; in the
baeAppTests and library-change bundles two of them perform a work each. The bundle
that plays an album adds one, a CUE image of 40 tracks paused five seconds into
the 38th, which has two seconds of pregap and follows a track of three. The
short library's bundle keeps the first six albums alone, two rows of cards at
each window size of the grid tests. The library-change bundle credits one album
to three artists and four albums to a fourth, and adds an album of twelve
discs, 147 tracks in all, older than the 40, and the albums and playlists of
the album page's tests. The window tests' bundle gives one album a second
release and a work. Every bundle but the playing and smoke ones
adds a watched folder of 200 import candidates, each stored state in turn.
The storage bundle's library has storage. The smoke bundle's library is the
short library's six albums, with tracks of half a minute and no watched
folder, since the app scans a watched folder again when it opens a library a
second time.

baeAppTests looks catalogs up, so for it the script also writes the address its
tests answer the lookups on (TestCatalogs) to the run's bae folder, and the app
sends every outbound request there.

The script removes <root> first, so each run starts from the same library.
apps/bae-macos/test.sh runs it before a run of such a bundle, and Bazel's test of
the bundle runs it before xcodebuild (apps/bae-macos/bae/BUILD.bazel).

Usage: app-tests-library.py <root> <bundle>
"""
import json
import os
import shutil
import socket
import struct
import sys
import wave
import zlib

root, bundle = sys.argv[1], sys.argv[2]
shutil.rmtree(root, ignore_errors=True)
os.makedirs(f"{root}/home")
folder = root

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
    path = f"{folder}/cover-{index:02d}.png"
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
    for index in range(40)
]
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
if bundle == "baeAppSmokeTests":
    # Six albums, enough for the grid to show, one to rate and one to play.
    albums = albums[:6]
if bundle == "baeAppShortLibraryTests":
    # Two rows of cards: five and one in the landscape window, three and three
    # in the portrait one.
    albums = albums[:6]
if bundle == "baeAppLibraryChangeTests":
    # One album in three artists' groups, one after another, and a group after
    # them, so that a scroll goes past its three cards both ways.
    albums[20]["artists"] = ["Guest One", "Guest Three", "Guest Two"]
    for index in range(4):
        albums[index + 1]["artists"] = ["Singer"]
    # The oldest album, so the 40 above keep their places from the grid's
    # top. It is numbered 40 for its cover's colour.
    discs = [16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13]
    albums.insert(
        0,
        {
            "title": "Album 40",
            "cover": cover(40),
            "artists": ["Artist"],
            "discs": [
                [f"Album 40 Track {disc}-{track:02d}" for track in range(1, count + 1)]
                for disc, count in enumerate(discs, start=1)
            ],
        },
    )
# Two works for the composers view and search: a track of the sixth and of the
# seventh album each performs one, by a composer of its own. The short
# library holds no seventh album, and no test of it reads a composer.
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
if bundle not in ("baeAppTests", "baeAppLibraryChangeTests"):
    works = []
fixture = {"albums": albums, "watched_folders": [], "playlists": [], "works": works}
if bundle == "baeAppTests":
    # A second release and a work for an album no other test reads: the album
    # page's release picker, credits and Details.
    fixture["releases"] = [
        {"album": "Album 30", "tracks": [f"Album 30 Other {track}" for track in range(1, 4)]}
    ]
    works += [
        {
            "title": "Work Title",
            "composers": ["Composer"],
            "tracks": [{"album": "Album 30", "track": "Album 30 Track 1"}],
        }
    ]
if bundle == "baeAppLibraryChangeTests":
    # The albums of the album page's tests, each read by one of them or by
    # tests that leave it as it was: added just above the oldest, so that the
    # cards at the grid's top stay. Their tracks outlast a test that plays one.
    page = [
        {
            "title": f"Album {index}",
            "cover": cover(index),
            "artists": ["Artist"],
            "tracks": [f"Album {index} Track {track}" for track in range(1, 5)],
        }
        for index in range(41, 50)
    ]
    albums[1:1] = page
    fixture["releases"] = [
        {"album": title, "tracks": [f"{title} Other {track}" for track in range(1, 3)]}
        for title in ["Album 47", "Album 48"]
    ]
    fixture["playlists"] = [
        {"name": "Row Playlist", "tracks": []},
        {"name": "Picked Playlist", "tracks": []},
    ]
    fixture["track_seconds"] = 30

if bundle == "baeAppSmokeTests":
    # Tracks that outlast the test that plays one.
    fixture["track_seconds"] = 30

if bundle == "baeAppPlayingTests":
    # (title, seconds, pregap seconds) of each track of the playing album.
    tracks = [
        (f"Deep Track {number:02d}", 1, 0) for number in range(1, 37)
    ] + [("Opening Track", 3, 0), ("Pregap Track", 10, 2)] + [
        (f"Deep Track {number:02d}", 1, 0) for number in range(39, 41)
    ]
    sheet = 'FILE "disc.wav" WAVE\n'
    seconds = 0

    def position(total):
        return f"{total // 60:02d}:{total % 60:02d}:00"

    for number, (title, length, pregap) in enumerate(tracks, start=1):
        sheet += f"  TRACK {number:02d} AUDIO\n    TITLE \"{title}\"\n"
        if pregap > 0:
            sheet += f"    INDEX 00 {position(seconds)}\n"
            seconds += pregap
        sheet += f"    INDEX 01 {position(seconds)}\n"
        seconds += length
    # Silent CD audio: 44.1 kHz, 16 bits, two channels.
    with wave.open(f"{root}/disc.wav", "wb") as disc:
        disc.setnchannels(2)
        disc.setsampwidth(2)
        disc.setframerate(44100)
        disc.writeframes(bytes(seconds * 44100 * 4))
    with open(f"{root}/disc.cue", "w") as file:
        file.write(sheet)
    fixture["playing"] = {
        "title": "Playing Album",
        "artists": ["Artist"],
        "cue_sheet": f"{root}/disc.cue",
        "track": 38,
        "position_ms": 7000,
    }
elif bundle != "baeAppSmokeTests":
    fixture["watched_folders"] = [
        {"path": f"{root}/music", "candidates": candidates}
    ]

if bundle == "baeAppStorageTests":
    # The library has storage, which the app keeps in memory.
    fixture["storage"] = True

with open(f"{root}/library.json", "w") as file:
    json.dump(fixture, file)
