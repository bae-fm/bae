# shellcheck shell=bash
# shellcheck disable=SC2034 # the scripts that source this read its variables
# What android_ffmpeg.sh and android_libvips.sh start from
# (bazel/deps/android_dists.bzl). Each takes HOST_CC NDK_MAKE PYTHON, then
# arguments of its own. This sets:
#   execroot  the folder the action's inputs are under
#   work      a folder of its own, removed on exit, whose bin/ leads PATH
#   host_cc   the compiler for programs that run where the build runs
#   ndk       the NDK's folder
set -euo pipefail

execroot="$PWD"
host_cc="$execroot/$1"
ndk_make="$execroot/$2"
python="$execroot/$3"
ndk="${ndk_make%/prebuilt/*}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin" "$work/home"
export HOME="$work/home"
# A NativeLink worker holds the action to its cores with a job server, which
# MAKEFLAGS names as a FIFO. ninja reads that; the NDK's make, 4.3, reads only
# a job server's file descriptors, so its wrapper opens the FIFO on one. The
# build scripts' own -j would leave the job server, so it is dropped.
cat > "$work/bin/make" <<EOF
#!/bin/bash
args=("\$@")
if [[ "\${MAKEFLAGS:-}" =~ --jobserver-auth=fifo:([^ ]+) ]]; then
    fifo="\${BASH_REMATCH[1]}"
    exec 8<>"\$fifo"
    export MAKEFLAGS="\${MAKEFLAGS/fifo:\$fifo/8,8}"
    args=()
    for arg in "\$@"; do
        [[ "\$arg" == -j* ]] || args+=("\$arg")
    done
fi
exec "$ndk_make" \${args[@]+"\${args[@]}"}
EOF
chmod 755 "$work/bin/make"
printf '#!/bin/sh\nexec "%s" "$@"\n' "$python" > "$work/bin/python3"
chmod 755 "$work/bin/python3"
export PATH="$work/bin:$PATH"

# Every download is an input. A script that asks for one anyway fails here,
# through a proxy that refuses, instead of fetching it.
export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9
