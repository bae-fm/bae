"""Copies an APK with its native libraries compressed.

Usage: compress_native_libs.py IN OUT

rules_android stores each lib/<abi>/*.so uncompressed. Android reads a
compressed one when the manifest has `android:extractNativeLibs="true"`, which
app_identity.py writes for a release. The other entries keep their compression:
Android reads resources.arsc in place, so it stays uncompressed.
"""

import sys
import zipfile


def main():
    source, out = sys.argv[1:]
    with zipfile.ZipFile(source) as apk, zipfile.ZipFile(out, "w") as copy:
        for entry in apk.infolist():
            native = entry.filename.startswith("lib/") and entry.filename.endswith(".so")
            compression = zipfile.ZIP_DEFLATED if native else entry.compress_type
            copy.writestr(entry, apk.read(entry), compression, compresslevel=9)


if __name__ == "__main__":
    main()
