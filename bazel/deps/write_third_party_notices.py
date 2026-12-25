"""Writes third-party-notices.txt of one app (third_party_notices.bzl): each
third-party package with its name, version, licence and source, then each
distinct licence text under the names of the packages it is for.

A package's texts are its own licence files and what its row in
third_party_texts.bzl adds. A package with neither gets the Apache License 2.0
when its licence allows that, and fails the build when it does not. Packages
with one name, version and source, such as a crate that two programs link, have
one entry.
"""

import argparse
import io
import json
from pathlib import Path
import runpy
import sys
import tomllib
import zipfile

from write_bundled_licenses import comment_with

# bae's own crates, which are not third-party code.
COVEN = "https://github.com/bae-fm/coven"
# Where bae's forks of third-party code are.
FORKS = "https://github.com/bae-fm/"

# The line of the SPDX MIT text that names the copyright holders.
MIT_HOLDERS = "Copyright (c) <year> <copyright holders>"

OVERVIEW = (
    "This app contains the third-party software, fonts and glyphs that this list names. "
    "Their licence texts follow the list, each once, under the names of the packages it "
    "is for."
)


def allows(licence, allowed):
    """Whether the SPDX expression `licence` can be met with the licences of
    `allowed` alone."""
    # Cargo's older form of OR is a slash.
    words = licence.replace("/", " OR ").replace("(", " ( ").replace(")", " ) ").split()

    def either():
        met = both()
        while words and words[0] == "OR":
            words.pop(0)
            met = both() or met
        return met

    def both():
        met = one()
        while words and words[0] == "AND":
            words.pop(0)
            met = one() and met
        return met

    def one():
        word = words.pop(0)
        if word == "(":
            met = either()
            words.pop(0)  # )
            return met
        # An exception only adds permissions to its licence.
        if words and words[0] == "WITH":
            del words[:2]
        return word in allowed

    return either()


def archive_notices(archive, is_licence_file):
    """The licence texts inside a .jar or .aar, open as a zip file."""
    names = archive.namelist()
    for name in sorted(names):
        if name == "classes.jar" or (name.startswith("libs/") and name.endswith(".jar")):
            with zipfile.ZipFile(io.BytesIO(archive.read(name))) as inner:
                yield from archive_notices(inner, is_licence_file)
        elif (name.startswith("META-INF/") and not name.startswith("META-INF/services/")
              and not name.endswith("/") and is_licence_file(name)):
            yield archive.read(name)
    # Google's libraries have one file of texts, and an index of each text's
    # place in it.
    if "third_party_licenses.json" in names:
        texts = archive.read("third_party_licenses.txt")
        index = json.loads(archive.read("third_party_licenses.json"))
        yield b"\n".join(
            b"== " + name.encode() + b" ==\n"
            + texts[place["start"]:place["start"] + place["length"]] + b"\n"
            for name, place in sorted(index.items())
        )


class Writer:
    def __init__(self, table, downloads, locks):
        self.table = table
        self.downloads = downloads
        self.locks = locks

    def download(self, name):
        if name not in self.downloads:
            sys.exit(f"{name} is not a download of the build")
        return self.downloads[name].read_bytes()

    def crate(self, entry):
        """The crate's package, or None for bae's own."""
        name, version = entry["name"], entry["version"]
        lock = self.locks[entry["hub"]]["crates"][f"{name} {version}"]
        repository = lock["repository"]
        changed = False
        revision = None
        if "Git" in repository:
            git = repository["Git"]
            if git["remote"] == COVEN:
                return None
            revision = git["commitish"]["Rev"]
            source = f"{git['remote']} at {revision}"
            changed = git["remote"].startswith(FORKS) or bool(git.get("patches"))
        else:
            source = repository["Http"]["url"]
            changed = bool(repository["Http"].get("patches"))
        files = dict(entry["files"])
        cargo_toml = files.pop("Cargo.toml", None)
        licence_file = lock.get("license_file")
        if licence_file and licence_file not in files:
            sys.exit(f"{name} {version} names the licence file {licence_file}, which the "
                     "notices did not read")
        return {
            "name": name,
            "version": version,
            "licence": lock.get("license") or "see its licence text",
            "source": source,
            "revision": revision,
            "changed": changed,
            "texts": [Path(path).read_bytes() for _, path in sorted(files.items())],
            "cargo_toml": cargo_toml,
            "row": self.table["CRATE_ROWS"].get(name),
        }

    def downloaded_crate(self, entry):
        """A crate of a program that another project builds, as its own
        Cargo.toml names it."""
        files = dict(entry["files"])
        cargo_toml = files.pop("Cargo.toml")
        package = tomllib.loads(Path(cargo_toml).read_text(encoding="utf-8"))["package"]
        name, version = package["name"], package["version"]
        licence_file = package.get("license-file")
        if licence_file and licence_file not in files:
            sys.exit(f"{name} {version} names the licence file {licence_file}, which the "
                     "notices did not read")
        return {
            "name": name,
            "version": version,
            "licence": package.get("license") or "see its licence text",
            # The address in the form that bae's crate locks have.
            "source": f"https://static.crates.io/crates/{name}/{version}/download",
            "revision": None,
            "changed": False,
            "texts": [Path(path).read_bytes() for _, path in sorted(files.items())],
            "cargo_toml": cargo_toml,
            "row": self.table["CRATE_ROWS"].get(name),
        }

    def maven(self, entry):
        parts = entry["coordinates"].split(":")
        if len(parts) != 3:
            sys.exit(f"{entry['coordinates']} is not a group, an artifact and a version")
        group, artifact, version = parts
        name = f"{group}:{artifact}"
        ((basename, path),) = entry["files"]
        if not basename.startswith(f"{artifact}-{version}"):
            sys.exit(f"{name} {version} names the archive {basename}, of another version")
        rows = self.table["MAVEN_ROWS"]
        prefixes = [prefix for prefix in rows if name.startswith(prefix)]
        if not prefixes:
            sys.exit(f"{name} {version} has no row in MAVEN_ROWS (third_party_texts.bzl)")
        row = rows[max(prefixes, key=len)]
        source = entry["source"] or row.get("source")
        if not source:
            sys.exit(f"{name} {version} has no source address")
        with zipfile.ZipFile(path) as archive:
            texts = list(archive_notices(archive, self.table["is_licence_file"]))
        return {"name": name, "version": version, "licence": row["licence"], "source": source,
                "changed": source.startswith(FORKS), "texts": texts, "row": row}

    def swift(self, entry):
        repository = entry["repository"]
        if repository not in self.table["SWIFT_LICENCES"]:
            sys.exit(f"the Swift package {entry['name']} has no row in SWIFT_LICENCES "
                     "(third_party_texts.bzl)")
        ((_, path),) = entry["files"]
        return {"name": entry["name"], "version": entry["version"],
                "licence": self.table["SWIFT_LICENCES"][repository], "source": entry["source"],
                "texts": [Path(path).read_bytes()], "row": None}

    def entry(self, entry):
        texts = []
        for name, path in entry["files"]:
            text = Path(path).read_bytes()
            if path in entry["comments"]:
                text = comment_with(text, entry["comments"][path].encode(), name)
            texts.append(text)
        return {"name": entry["name"], "version": entry["version"], "licence": entry["licence"],
                "copyright": entry.get("copyright"), "source": entry["source"],
                "changed": entry["changed"], "texts": texts, "row": None}

    def add_row_texts(self, package, packages):
        """Adds to the package's own texts what its row and its licence give."""
        row = package["row"] or {}
        name, version = package["name"], package["version"]
        if "versions" in row and version not in row["versions"]:
            sys.exit(f"the row of {name} in third_party_texts.bzl is for the versions "
                     f"{', '.join(row['versions'])}, not {version}: read its licence again")
        if "revision" in row and package["revision"] != row["revision"]:
            sys.exit(f"the row of {name} in third_party_texts.bzl is for the revision "
                     f"{row['revision']}, not {package['revision']}: read its licence again")
        texts = list(package["texts"])
        texts += [self.download(download) for download in row.get("texts", [])]
        if "texts_of" in row:
            others = [other for other in packages if other["name"] == row["texts_of"]]
            if not others or not others[0]["texts"]:
                sys.exit(f"{name} takes the texts of {row['texts_of']}, which has none here")
            texts += others[0]["texts"]
        if row.get("authors"):
            authors = tomllib.loads(Path(package["cargo_toml"]).read_text())["package"]["authors"]
            template = self.download(self.table["MIT_TEXT"]).decode()
            if MIT_HOLDERS not in template:
                sys.exit(f"the MIT text lacks the line '{MIT_HOLDERS}'")
            holders = f"Copyright (c) {', '.join(authors)}"
            texts.append(template.replace(MIT_HOLDERS, holders).encode())
        if row.get("apache") or (not texts and allows(package["licence"], {"Apache-2.0"})):
            texts.append(self.download(self.table["APACHE_TEXT"]))
        package["all_texts"] = texts

    def packages(self, entries):
        readers = {"crate": self.crate, "downloaded_crate": self.downloaded_crate,
                   "maven": self.maven, "swift": self.swift, "entry": self.entry}
        merged = {}
        for entry in entries:
            package = readers[entry["kind"]](entry)
            if not package:
                continue
            key = (package["name"], package["version"], package["source"])
            first = merged.setdefault(key, package)
            if first is not package:
                first["texts"] += [text for text in package["texts"] if text not in first["texts"]]
                first["changed"] = first.get("changed") or package.get("changed")
        packages = sorted(
            merged.values(), key=lambda package: (package["name"].lower(), package["version"]))
        for package in packages:
            self.add_row_texts(package, packages)
        missing = [package for package in packages if not package["all_texts"]]
        if missing:
            sys.exit("\n".join(
                f"{package['name']} {package['version']} has no licence text for "
                f"{package['licence']}: add its row to third_party_texts.bzl"
                for package in missing))
        return packages


def title(package):
    return f"{package['name']} {package['version']}".rstrip()


def normalized(text):
    """The text without the differences in line ends and blank space that do not
    change what it says."""
    lines = text.decode("utf-8-sig").replace("\r\n", "\n").split("\n")
    return "\n".join(line.rstrip() for line in lines).strip("\n")


def notices(packages):
    paragraphs = [OVERVIEW]
    texts = {}
    for package in packages:
        lines = [title(package), f"Licence: {package['licence']}"]
        if package.get("copyright"):
            lines.append(package["copyright"])
        lines.append(f"Source: {package['source']}")
        if package.get("changed"):
            lines.append("bae changed this package.")
        paragraphs.append("\n".join(lines))
        for text in package["all_texts"]:
            names = texts.setdefault(normalized(text), [])
            if title(package) not in names:
                names.append(title(package))
    paragraphs.append("=" * 72 + "\nLicence texts\n" + "=" * 72)
    for text, names in texts.items():
        paragraphs.append(f"{'-' * 72}\n{', '.join(names)}\n{'-' * 72}\n\n{text}")
    return "\n\n".join(paragraphs) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--table", type=Path, required=True)
    parser.add_argument("--downloads", type=Path, nargs="+", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text())
    writer = Writer(
        table=runpy.run_path(str(args.table)),
        downloads={path.name: path for path in args.downloads},
        locks={hub: json.loads(Path(path).read_text()) for hub, path in manifest["locks"].items()},
    )
    args.out.write_text(notices(writer.packages(manifest["packages"])), encoding="utf-8")


if __name__ == "__main__":
    main()
