"""Writes the Android app's BuildConfig and the APK's own manifest.

Usage: app_identity.py --edition EDITION --build-config OUT --manifest OUT [--debug] [--status STATUS]

STATUS is Bazel's stable status file, whose lines are `STABLE_NAME value`
(bazel/workspace_status.sh). A build without one, and a stamp that the file
lacks, get the development values.
"""

import argparse
import json

PACKAGE = "fm.bae.app"


def java(value):
    """`value` as a Java expression: a string literal, or null."""
    return "null" if value is None else json.dumps(value)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--edition", required=True)
    parser.add_argument("--build-config", required=True)
    parser.add_argument("--manifest", required=True)
    parser.add_argument("--debug", action="store_true")
    parser.add_argument("--status")
    args = parser.parse_args()

    stamps = {}
    if args.status:
        with open(args.status, encoding="utf-8") as lines:
            for line in lines:
                name, _, value = line.rstrip("\n").partition(" ")
                stamps[name.removeprefix("STABLE_")] = value

    version = stamps.get("BAE_VERSION", "0.0-dev")
    code = int(stamps.get("BAE_VERSION_CODE", "1"))
    strings = {
        "VERSION_NAME": version,
        "BAE_GIT_COMMIT": stamps.get("BAE_GIT_COMMIT", "dev"),
        "BAE_ENVIRONMENT": stamps.get("BAE_ENVIRONMENT"),
        "BAE_DATADOG_SITE": stamps.get("BAE_DATADOG_SITE"),
        "BAE_DATADOG_CLIENT_TOKEN": stamps.get("BAE_DATADOG_CLIENT_TOKEN"),
        "BAE_SENTRY_DSN": stamps.get("BAE_SENTRY_DSN"),
        "BAE_EDITION": args.edition,
    }
    with open(args.build_config, "w", encoding="utf-8") as out:
        out.write(f"package {PACKAGE};\n\npublic final class BuildConfig {{\n")
        out.write(f"  public static final boolean DEBUG = {str(args.debug).lower()};\n")
        for name, value in strings.items():
            out.write(f"  public static final String {name} = {java(value)};\n")
        out.write("}\n")

    # The manifests of the app's libraries merge into this one.
    with open(args.manifest, "w", encoding="utf-8") as out:
        out.write(
            '<?xml version="1.0" encoding="utf-8"?>\n'
            '<manifest xmlns:android="http://schemas.android.com/apk/res/android"\n'
            f'    package="{PACKAGE}"\n'
            f'    android:versionCode="{code}"\n'
            f'    android:versionName="{version}">\n'
        )
        if args.status:
            # A release's APK compresses its native libraries, and Android
            # refuses such an APK without this (compress_native_libs.py).
            out.write('    <application android:extractNativeLibs="true">\n')
            if "BAE_R8_MAPPING_ID" in stamps:
                # Sentry's SDK sends this id with a crash, and Sentry reads the
                # crash with the R8 mapping that the release uploaded under it.
                out.write(
                    '        <meta-data android:name="io.sentry.proguard-uuid"\n'
                    f'            android:value="{stamps["BAE_R8_MAPPING_ID"]}" />\n'
                )
            out.write("    </application>\n")
        out.write("</manifest>\n")


if __name__ == "__main__":
    main()
