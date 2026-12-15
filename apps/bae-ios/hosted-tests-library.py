#!/usr/bin/env python3
"""Writes the library that the app hosting the iOS hosted tests (baeAppTests)
opens, into the folder named first, as the test bundle's build does: the `bae`
scheme's test environment names the folder's library.json, which names each
audio file beside it by a relative path, so the bundle carries the library
into the app's sandbox wherever the app runs.
The tests read it, and each test that changes it changes only what no other
test reads:

- 16 albums by each of Ivo Dane and Mara Quill, enough to scroll the grouped
  grid under Ivo Dane's heading, added first, so the newest-first grid shows
  the others on top;
- Salt Meadow Sessions, whose twelve tracks perform Wren Calloway's Salt Meadow
  Suite, a work page long enough to scroll its header out of view;
- Paper Lanterns and Low Tide Hours, which the grid, Search and the album page
  read;
- Ines Harrow's Tidewater Suite in two parts, which Paper Lanterns' tracks
  perform, one part each;
- Album To Delete, which the album page's test deletes;
- Twelve Discs, 147 tracks on twelve discs, which the album detail's budget
  test opens;
- the playlists Night Drive, whose entries a test moves, and Playlist To Edit,
  which a test renames and deletes;
- the playing album, added last, five tracks of 20 s of silence paused at the
  start of the first, whose queue's last three tracks a test changes.

Usage: hosted-tests-library.py <folder>
"""

import json
import sys
import wave
from pathlib import Path


def album(title, artist, tracks):
    return {"title": title, "artists": [artist], "tracks": tracks}


# The tracks of the album whose tracks all perform the fixture's one work.
MOVEMENTS = [f"Movement {number}" for number in range(1, 13)]


def main(folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    albums = [
        album(f"Album {number}", artist, ["Track 1", "Track 2"])
        for artist in ["Ivo Dane", "Mara Quill"]
        for number in range(1, 17)
    ] + [
        album("Salt Meadow Sessions", "Salt Meadow Ensemble", MOVEMENTS),
        album("Paper Lanterns", "The Cold Assassins", ["First Light", "Lantern Song"]),
        album("Low Tide Hours", "Mara Quill", ["Harbor Lights", "Second Floor"]),
        album("Album To Delete", "Third Artist", ["Only Track"]),
        {
            "title": "Twelve Discs",
            "artists": ["Wilder Fenn"],
            "discs": [
                [f"Track {disc}-{track:02d}" for track in range(1, count + 1)]
                for disc, count in enumerate(
                    [16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13], start=1
                )
            ],
        },
    ]
    playlists = [
        {
            "name": "Night Drive",
            "tracks": [
                {"album": "Low Tide Hours", "track": "Harbor Lights"},
                {"album": "Low Tide Hours", "track": "Second Floor"},
            ],
        },
        {
            "name": "Playlist To Edit",
            "tracks": [{"album": "Low Tide Hours", "track": "Harbor Lights"}],
        },
    ]
    track_files = []
    for number, title in enumerate(
        ["First Track", "Second Track", "Third Track", "Fourth Track", "Fifth Track"],
        start=1,
    ):
        # Silent CD audio: 44.1 kHz, 16 bits, two channels.
        name = f"{number:02d}.wav"
        with wave.open(str(folder / name), "wb") as file:
            file.setnchannels(2)
            file.setsampwidth(2)
            file.setframerate(44100)
            file.writeframes(bytes(20 * 44100 * 4))
        track_files.append({"title": title, "file": name})
    fixture = {
        "albums": albums,
        "playlists": playlists,
        "works": [
            {
                "title": "Salt Meadow Suite",
                "composers": ["Wren Calloway"],
                "tracks": [
                    {"album": "Salt Meadow Sessions", "track": movement} for movement in MOVEMENTS
                ],
            },
            {
                "title": "Tidewater Suite",
                "composers": ["Ines Harrow"],
                "tracks": [
                    {"album": "Paper Lanterns", "track": "First Light"},
                    {"album": "Paper Lanterns", "track": "Lantern Song"},
                ],
            },
            {
                "title": "Tidewater: Ebb",
                "composers": ["Ines Harrow"],
                "part_of": "Tidewater Suite",
                "tracks": [{"album": "Paper Lanterns", "track": "First Light"}],
            },
            {
                "title": "Tidewater: Flow",
                "composers": ["Ines Harrow"],
                "part_of": "Tidewater Suite",
                "tracks": [{"album": "Paper Lanterns", "track": "Lantern Song"}],
            },
        ],
        "playing": {
            "title": "Album Title",
            "artists": ["Playing Artist"],
            "track_files": track_files,
            "track": 1,
            "position_ms": 0,
        },
    }
    with open(folder / "library.json", "w") as file:
        json.dump(fixture, file)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        sys.exit(2)
    main(Path(sys.argv[1]))
