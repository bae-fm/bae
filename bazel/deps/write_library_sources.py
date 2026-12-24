"""Writes the archive of the source of an app's LGPL libraries
(bundled_licenses.bzl).

The manifest names each file of the archive and where the build has it. The
archive is not compressed, since its source archives are.
"""

import argparse
import io
import json
from pathlib import Path
import tarfile


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    with tarfile.open(args.out, "w") as archive:
        for name, path in json.loads(args.manifest.read_text()):
            content = Path(path).read_bytes()
            entry = tarfile.TarInfo(name)
            entry.size = len(content)
            entry.mode = 0o755 if name.endswith(".sh") else 0o644
            archive.addfile(entry, io.BytesIO(content))


if __name__ == "__main__":
    main()
