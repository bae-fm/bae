#!/bin/sh
# Builds coven's typed lints' driver (tools/typed-lints in coven: clippy's
# driver with coven's typed lints beside clippy's own) at the coven revision
# Cargo.toml pins, and points tools/typed-lints/built at it. CI's clippy runs
# it (clippy.sh); elsewhere Bazel builds the driver (`--config=check`). The
# build is kept while the toolchain and the revision are the same, since CI
# runs clippy several times in one job.
#
# The driver compiles bae's crates with the compiler it links, so it is built
# for this checkout's toolchain: coven's sources get its rust-toolchain.toml.
set -eu
cd "$(dirname "$0")/../.."
# On Windows the folders take Windows' own paths (D:/a/...), which both Git
# Bash and cargo read: cargo would take Git Bash's /d/a/... for a folder on the
# current drive's root.
top=$PWD
if command -v cygpath >/dev/null 2>&1; then
    top=$(cygpath -m "$PWD")
fi
revision=$(sed -n 's/^coven = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
version=$(rustc -vV)
commit=$(printf '%s\n' "$version" | sed -n 's/^commit-hash: //p')
host=$(printf '%s\n' "$version" | sed -n 's/^host: //p')
if [ -z "$revision" ] || [ -z "$commit" ] || [ -z "$host" ]; then
    echo "typed lints: Cargo.toml names no coven revision, or rustc -vV no commit or host" >&2
    exit 1
fi
case "$host" in
*windows*) exe=.exe ;;
*) exe= ;;
esac

out="$top/target/typed-lints/built"
key="$host-$commit coven-$revision"
if [ "$(cat "$out/key" 2>/dev/null)" != "$key" ]; then
    rm -rf "$out"
    mkdir -p "$top/target/typed-lints"
    source=$(mktemp -d "$top/target/typed-lints/coven.XXXXXX")
    trap 'rm -rf "$source"' EXIT
    git -C "$source" init --quiet
    # The patterns go on stdin: Git Bash would rewrite an argument that starts
    # with a slash into a Windows path.
    printf '%s\n' /Cargo.toml /tools/typed-lints/ /tools/owner-construction-policy/ \
        /scripts/cargo.sh | git -C "$source" sparse-checkout set --no-cone --stdin
    git -C "$source" fetch --quiet --depth 1 --filter=blob:none \
        https://github.com/bae-fm/coven "$revision"
    git -C "$source" checkout --quiet FETCH_HEAD
    cp rust-toolchain.toml "$source/"
    # A plain compile, never under the driver, into the sources' own target
    # folder whatever the caller's (CI's iOS clippy sets CARGO_TARGET_DIR).
    (
        cd "$source"
        tools/typed-lints/prepare-build.sh
        env -u RUSTC_WORKSPACE_WRAPPER -u CLIPPY_ARGS -u CARGO_TARGET_DIR \
            tools/typed-lints/cargo.sh build --quiet --release -p typed-lints-driver
    )
    mkdir -p "$out"
    cp "$source/target/typed-lints/release/typed-lints-driver$exe" \
        "$source/target/typed-lints/release/typed-lints-rustc$exe" "$out/"
    printf '%s\n' "$key" > "$out/key"
fi
rm -rf tools/typed-lints/built
ln -s "$out" tools/typed-lints/built
