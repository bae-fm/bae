#!/bin/sh
# Points tools/typed-lints/built at the typed lints' driver for this
# checkout's toolchain and coven revision (tool.sh), which builds in this
# checkout's target folder.
set -eu
cd "$(dirname "$0")/../.."
# The build there is kept while its key is the checkout's, since CI runs
# clippy several times in one job. On Windows its folders take Windows' own
# paths (D:/a/...), which both Git Bash and cargo read: cargo would take Git
# Bash's /d/a/... for a folder on the current drive's root.
top=$PWD
if command -v cygpath >/dev/null 2>&1; then
    top=$(cygpath -m "$PWD")
fi
out="$top/target/typed-lints/built"
key=$(tools/typed-lints/tool.sh key)
if [ "$(cat "$out/key" 2>/dev/null)" != "$key" ]; then
    rm -rf "$out"
    # A caller's CARGO_TARGET_DIR (CI's iOS clippy) would move the driver's
    # build out of the folder tool.sh copies it from.
    env -u CARGO_TARGET_DIR BUILDS_TOOL_WORK="$top/target/typed-lints/work" \
        tools/typed-lints/tool.sh build "$out"
    printf '%s\n' "$key" > "$out/key"
fi
"$out/check"
rm -rf tools/typed-lints/built
ln -s "$out" tools/typed-lints/built
