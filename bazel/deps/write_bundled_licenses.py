"""Writes the licenses folder of the app of one platform (bundled_licenses.bzl).

Each library of the manifest gets one text file, and the overview lists them.
An archive is read as data: nothing is extracted from it.
"""

import argparse
import json
from pathlib import Path
import sys
import tarfile


def comment_with(source, words, name):
    """The one C comment of `source` that has `words`."""
    found = source.find(words)
    start = source.rfind(b"/*", 0, found)
    end = source.find(b"*/", found)
    if found < 0 or start < 0 or end < 0:
        sys.exit(f"{name} has no comment with '{words.decode()}'")
    return source[start:end + 2] + b"\n"


def archive_texts(path, entries):
    """Each entry's text in the archive at `path`, under the name of its file."""
    with tarfile.open(path) as archive:
        # A source archive has one top folder.
        members = {member.name.partition("/")[2]: member for member in archive.getmembers()}
        for entry in entries:
            name = entry["path"] if isinstance(entry, dict) else entry
            if name not in members:
                sys.exit(f"{path.name} has no {name}")
            # extractfile follows a link, as GLib's COPYING is one.
            text = archive.extractfile(members[name]).read()
            if isinstance(entry, dict):
                text = comment_with(text, entry["comment"].encode(), name)
            yield name, text


def library_text(library, downloads):
    source = library.get("text_file") or library["archive"]
    if source not in downloads:
        sys.exit(f"{library['name']} names {source}, which is not a download of the build")
    if "text_file" in library:
        return downloads[source].read_bytes()
    return b"\n".join(
        b"== " + name.encode() + b" ==\n\n" + text
        for name, text in archive_texts(downloads[source], library["files"])
    )


def overview(libraries):
    paragraphs = [
        "This app uses the libraries below. The licence of each is in the file named with it.",
        "The source of the libraries under the GNU Lesser General Public License (LGPL) is "
        "attached to the app's release on https://github.com/bae-fm/bae/releases.",
    ]
    for library in libraries:
        title = library["name"]
        if "version" in library:
            title += f" {library['version']}"
        if "inside" in library:
            title += f", built into {library['inside']}"
        paragraphs.append(f"{title}\nLicence: {library['licence']}\nText: {library['text']}")
    paragraphs += [library["acknowledgment"] for library in libraries if "acknowledgment" in library]
    return "\n\n".join(paragraphs) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--downloads", type=Path, nargs="+", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text())
    downloads = {path.name: path for path in args.downloads}
    for library in manifest["libraries"]:
        (args.out / library["text"]).write_bytes(library_text(library, downloads))
    (args.out / manifest["overview"]).write_text(overview(manifest["libraries"]))


if __name__ == "__main__":
    main()
