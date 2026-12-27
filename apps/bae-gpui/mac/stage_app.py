"""Lay out and sign the GPUI app as a Mac app, and archive it (app.bzl).

Contents/MacOS has the program and Contents/Frameworks the dylibs it loads,
where the program's added runpath points. The provisioning profile names the
team, whose keychain group of the Mac app the app's entitlements ask for, and
the certificates that may sign the app: this Mac's keychain has the identity of
one of them. Staging fails when the app loads a library that neither it nor
macOS has.
"""

import argparse
import hashlib
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys

# The keychain group of the Mac app (apps/bae-macos/bae/bae/bae.entitlements),
# which has the keys of the libraries that both apps open.
KEYCHAIN_GROUP = "fm.bae.desktop"


def run(*command):
    subprocess.run(command, check=True)


def output(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout


def signing_identity(profile):
    """The SHA-1 of a certificate of the profile whose key this Mac has."""
    found = output("security", "find-identity", "-v", "-p", "codesigning").decode()
    identities = set(re.findall(r"\b[0-9A-F]{40}\b", found))
    for certificate in profile["DeveloperCertificates"]:
        fingerprint = hashlib.sha1(certificate).hexdigest().upper()
        if fingerprint in identities:
            return fingerprint
    sys.exit(f"this Mac's keychain has no signing identity of the profile {profile['Name']}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", type=Path, required=True)
    parser.add_argument("--frameworks", type=Path, required=True)
    parser.add_argument("--info-plist", type=Path, required=True)
    parser.add_argument("--icon", type=Path, required=True)
    parser.add_argument("--profile", type=Path, required=True)
    parser.add_argument("--checker", type=Path, required=True)
    parser.add_argument("--app", type=Path, required=True)
    parser.add_argument("--entitlements", type=Path, required=True)
    parser.add_argument("--archive", type=Path, required=True)
    args = parser.parse_args()

    contents = args.app / "Contents"
    resources = contents / "Resources"
    resources.mkdir(parents=True)
    icon_plist = args.entitlements.with_name("icon.plist")
    run(
        "xcrun", "actool", args.icon,
        "--compile", resources,
        "--app-icon", args.icon.stem,
        "--platform", "macosx",
        "--minimum-deployment-target", "15.0",
        "--output-partial-info-plist", icon_plist,
        "--errors", "--warnings",
    )
    info = plistlib.loads(args.info_plist.read_bytes()) | plistlib.loads(icon_plist.read_bytes())
    (contents / "Info.plist").write_bytes(plistlib.dumps(info))

    program = contents / "MacOS" / info["CFBundleExecutable"]
    program.parent.mkdir()
    shutil.copyfile(args.program, program)
    program.chmod(0o755)
    run("install_name_tool", "-add_rpath", "@executable_path/../Frameworks", program)

    frameworks = contents / "Frameworks"
    frameworks.mkdir()
    dylibs = [frameworks / dylib.name for dylib in sorted(args.frameworks.iterdir())]
    for dylib in dylibs:
        shutil.copyfile(args.frameworks / dylib.name, dylib)
        dylib.chmod(0o755)
    run(sys.executable, args.checker, args.app)

    shutil.copyfile(args.profile, contents / "embedded.provisionprofile")
    profile = plistlib.loads(output("security", "cms", "-D", "-i", args.profile))
    [prefix] = profile["ApplicationIdentifierPrefix"]
    args.entitlements.write_bytes(plistlib.dumps({
        "keychain-access-groups": [f"{prefix}.{KEYCHAIN_GROUP}"],
    }))
    sign = ["codesign", "--force", "--timestamp=none", "--sign", signing_identity(profile)]
    run(*sign, *dylibs)
    run(*sign, "--entitlements", args.entitlements, args.app)
    run("ditto", "-c", "-k", "--keepParent", args.app, args.archive)


if __name__ == "__main__":
    main()
