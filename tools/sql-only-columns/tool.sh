#!/bin/sh
# The workspace's check of columns for SQL alone (bae-fragments-build's
# sql-only-columns), which the commit hook runs. builds keeps one build per key
# on each machine (the `tool` line of .build-dirs, `builds help` BUILT TOOLS):
#
#   tool.sh key             print the toolchain (its host and the commit its
#                           rustc was built from) and a hash of the sources the
#                           check builds from
#   tool.sh build <folder>  build the check into <folder>
#
# The check reads the workspace's schema and sources as it runs, so only the
# crates it builds from and the lock file make its key.
set -eu
cd "$(dirname "$0")/../.."

# A fixed locale, so every shell sorts the sources in one order and gets one key.
sources() {
    find bae-fragments-build bae-schema-manifest bae-desktop-cfg -type f \
        \( -name '*.rs' -o -name Cargo.toml \) | LC_ALL=C sort
    printf '%s\n' Cargo.toml Cargo.lock rust-toolchain.toml
}

case "${1-}:$#" in
key:1)
    version=$(rustc -vV)
    commit=$(printf '%s\n' "$version" | sed -n 's/^commit-hash: //p')
    host=$(printf '%s\n' "$version" | sed -n 's/^host: //p')
    if [ -z "$commit" ] || [ -z "$host" ]; then
        echo "sql-only-columns: rustc -vV names no commit or host" >&2
        exit 1
    fi
    hash=$(sources | while read -r file; do
        printf '%s\n' "$file"
        cat "$file"
    done | git hash-object --stdin)
    echo "$host-$commit sources-$hash"
    ;;
build:2)
    out=$2
    work=${BUILDS_TOOL_WORK:?tool.sh build needs BUILDS_TOOL_WORK}
    mkdir -p "$work" "$out"
    scripts/cargo.sh build --quiet -p bae-fragments-build --bin sql-only-columns \
        --config "build.target-dir=\"$work/target\""
    cp "$work/target/debug/sql-only-columns" "$out/"
    cat > "$out/check" <<'CHECK'
#!/bin/sh
exec "$(dirname "$0")/sql-only-columns" --help >/dev/null
CHECK
    chmod +x "$out/check"
    ;;
*)
    echo "usage: tools/sql-only-columns/tool.sh key | tools/sql-only-columns/tool.sh build <folder>" >&2
    exit 2
    ;;
esac
