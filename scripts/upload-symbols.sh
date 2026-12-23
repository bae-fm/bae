#!/usr/bin/env bash
# Upload a release's symbols to Sentry, which names the functions of a crash
# report with them. Reads SENTRY_AUTH_TOKEN, SENTRY_ORG and SENTRY_PROJECT.
# Usage: upload-symbols.sh FILE_OR_FOLDER...
#        upload-symbols.sh --r8-mapping UUID MAPPING
# The second gives Sentry the names that R8 changed in the Android build whose
# manifest has that UUID.
set -euo pipefail

"$(dirname "$0")/require-secrets.sh" SENTRY_AUTH_TOKEN SENTRY_ORG SENTRY_PROJECT

version=3.8.4
case "$(uname -s):$(uname -m)" in
    Darwin:*)
        program=sentry-cli-Darwin-universal
        sha256=b13d1efc827ba06b202e539c44e3ba3633b9b3f028e415de3392f320225ed91b
        ;;
    Linux:x86_64)
        program=sentry-cli-Linux-x86_64
        sha256=a5adb21837465fad4ac0b12648d2f8b82456cd55f2a80c293f6a342ee8b51374
        ;;
    *)
        echo "upload-symbols.sh has no sentry-cli for $(uname -sm)" >&2
        exit 1
        ;;
esac
folder="$(mktemp -d)"
trap 'rm -rf "$folder"' EXIT
curl -fsSL -o "$folder/sentry-cli" "https://github.com/getsentry/sentry-cli/releases/download/$version/$program"
echo "$sha256  $folder/sentry-cli" | shasum -a 256 -c -
chmod +x "$folder/sentry-cli"
if [[ "$1" == --r8-mapping ]]; then
    "$folder/sentry-cli" upload-proguard --org "$SENTRY_ORG" --project "$SENTRY_PROJECT" --uuid "$2" "$3"
else
    "$folder/sentry-cli" debug-files upload --org "$SENTRY_ORG" --project "$SENTRY_PROJECT" "$@"
fi
