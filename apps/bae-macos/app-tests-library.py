#!/usr/bin/env python3
"""Write the Mac smoke bundle's fixture library in its test directory.

The test host opens six albums and tracks that outlast the playback check.
"""
import json
import os
import struct
import zlib

root = os.environ["TEST_TMPDIR"]
os.mkdir(f"{root}/home")


def flat_png(path, red, green, blue):
    """Write a 64 by 64 cover in one colour."""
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
        "tracks": [
            f"Album {index:02d} Track {track}"
            for track in range(1, 61 if index == 0 else 9)
        ],
    }
    for index in range(6)
]

fixture = {
    "albums": albums,
    "watched_folders": [],
    "playlists": [],
    "works": [],
    "track_seconds": 30,
}
with open(f"{root}/library.json", "w") as file:
    json.dump(fixture, file)
