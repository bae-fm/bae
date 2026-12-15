#!/usr/bin/env bash
# bazel run //:format -- [--check] <file>...
#
# Formats each named file in place with the formatter of its kind (rustfmt,
# swift-format, ktlint, dotnet format) and skips a file no formatter takes or
# that no longer exists. With --check, it changes nothing and exits 1, naming
# each file it would change. Paths are relative to the top of the repository.
# It first writes the generated Bazel files: when a named file can change them,
# the Rust crates' BUILD files (//tools/bazel-gen:gen), and then the list of
# packages and the kinds of file each holds (//tools/bazel-gen:check_packages).
# With --check it fails when they are out of date.
set -euo pipefail

# --- begin runfiles.bash initialization v3 ---
set +e; f=bazel_tools/tools/bash/runfiles/runfiles.bash
source "${RUNFILES_DIR:-/dev/null}/$f" 2>/dev/null ||
    source "$(grep -sm1 "^$f " "${RUNFILES_MANIFEST_FILE:-/dev/null}" | cut -f2- -d' ')" 2>/dev/null ||
    source "$0.runfiles/$f" 2>/dev/null ||
    { echo >&2 "format: cannot find $f"; exit 1; }
f=; set -e
# --- end runfiles.bash initialization v3 ---
export RUNFILES_DIR="${RUNFILES_DIR:-$0.runfiles}"

repository="${BUILD_WORKSPACE_DIRECTORY:?run this with bazel run //:format}"
cd "$repository"

check=()
files=()
for argument in "$@"; do
    case "$argument" in
    --check) check=(--check) ;;
    *) files+=("$argument") ;;
    esac
done

status=0
# The generator's files change only with a manifest, a BUILD file, the
# generator's settings or the coven revision it comes from (MODULE.bazel), or a
# Rust file that includes another or names a module by path, so it runs only for
# those; the list of packages and their kinds of file, which any added or
# removed file can change, is rewritten every time.
generate=false
for file in ${files[@]+"${files[@]}"}; do
    case "$file" in
    Cargo.toml | */Cargo.toml | Cargo.lock | */Cargo.lock | BUILD.bazel | */BUILD.bazel | \
        MODULE.bazel | bazel/build_gen_config.py) generate=true ;;
    *.rs)
        if [ ! -f "$file" ] || grep -Eq 'include_(str|bytes)!|#\[path' "$file"; then
            generate=true
        fi
        ;;
    esac
done
if "$generate"; then
    CARGO="$(rlocation "$CARGO")" RUSTC="$(rlocation "$RUSTC")" \
        "$(rlocation "$GEN")" ${check[@]+"${check[@]}"} || status=1
fi
"$(rlocation "$CHECK_PACKAGES")" ${check[@]+"${check[@]}"} || status=1

# The files each formatter takes: the kinds the commit hook formatted before
# Bazel.
selected=()
for file in ${files[@]+"${files[@]}"}; do
    [ -f "$file" ] || continue
    case "$file" in
    *.rs | *.swift | apps/bae-android/*.kt | apps/bae-avalonia/*.cs) selected+=("$file") ;;
    esac
done
if [ "${#selected[@]}" -gt 0 ]; then
    if [ "${#check[@]}" -gt 0 ]; then
        runner="$FORMAT_CHECK"
    else
        runner="$FORMAT"
    fi
    # rules_lint's formatters read paths from the folder they run in.
    BUILD_WORKING_DIRECTORY="$repository" "$(rlocation "$runner")" "${selected[@]}" || status=1
fi
exit "$status"
