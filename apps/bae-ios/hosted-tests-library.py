#!/usr/bin/env python3
"""Writes the real-core smoke test fixture into the named folder.

The bundle includes library.json and the audio files it names by relative path.
The smoke tests read the albums and play the five-track album. One test changes
the rating of Paper Lanterns, which the other tests read without its rating.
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
