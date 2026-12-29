#!/usr/bin/env bash
# Build one dist of libvips and the libraries it loads, from source, into DIST,
# unless DIST already holds the release scripts/bae-libvips-release pins.
# Usage: scripts/build-libvips.sh TARGET DIST
#
# TARGET is macos (this Mac, built for its own architecture), macos-x86_64
# (Intel Macs, built on any Mac), linux (this Linux machine, built for its own
# architecture), windows-x86_64 or
# windows-aarch64 (this Windows machine, built with the MSVC toolchain that is
# on PATH, which must target that architecture), android-aarch64 or
# android-x86_64. The dist holds lib/ (shared libraries, and on Windows their
# import libraries) and include/, in the shape of bae-ffmpeg's dists, a bin/
# with the DLLs on Windows, and a VERSION file that names the release.
#
# The release name is v<libvips version>-bae<n>: <n> counts changes to this
# build (options, dependency pins) over one libvips version.
# scripts/libvips/sources pins the libvips tarball and the other downloads by
# their SHA-256. The libraries libvips loads are pinned by the wraps in
# scripts/libvips/deps/subprojects, each of which names its source and the
# source's hash. Change the release file with either.
#
# Two meson builds make the dist: scripts/libvips/deps builds the libraries
# and installs them with their pkg-config files, then libvips builds against
# that install as against system libraries. libvips takes only the formats
# bae reads: JPEG (libjpeg-turbo), PNG (libpng), TIFF, WebP, GIF (libvips'
# own reader), tile pyramids (libarchive), EXIF orientation (libexif) and colour profiles (lcms2). HEIC
# and JPEG 2000 are left out (plans/picture-pipeline.md, "libvips proof").
#
# The build runs in a folder beside DIST and the dist is renamed into place
# when it is whole and checked, so no build ever reads a partly written dist.
set -euo pipefail

# A shell of this recipe that ends before the recipe has finished names its last
# command and that command's line, and gives a status other than 0. Such a shell
# can otherwise give 0: bash 3.2 does on an unset variable when it has an EXIT
# trap. When a subshell ends early, it reports first, and the shell around it
# then names the last command that it ran itself.
finished=false
work=""
# The DEBUG trap records the file and line of the command that runs, and -T
# gives that trap to functions, sourced files and subshells. Line 1 is what bash
# 5 says of a command in an EXIT trap. bash 3.2 can record a line of the block
# around the command instead of the command's own.
place="$0"
set -T
trap '[[ $LINENO -le 1 ]] || place=${BASH_SOURCE[0]}:$LINENO' DEBUG
end_shell() { # STATUS COMMAND FILE:LINE [FOLDER-TO-REMOVE]
    local status="$1"
    if [[ "$finished" != true ]]; then
        echo "$0 ended early with status $status. The last command that the shell ran is at $3: $2" >&2
        if [[ "$status" == 0 ]]; then status=1; fi
    fi
    if [[ -n "${4:-}" ]]; then rm -rf "$4"; fi
    exit "$status"
}
trap 'end_shell $? "$BASH_COMMAND" "$place" "$work"' EXIT

if [[ $# -ne 2 ]]; then
    echo "Usage: $0 TARGET DIST" >&2
    exit 2
fi
target="$1"
dist="$2"
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(dirname "$script_dir")"
release="$(cat "$script_dir/bae-libvips-release")"
libvips_version="${release#v}"
libvips_version="${libvips_version%%-bae*}"

host="$(uname -s)"
case "$host" in
    Darwin | Linux) windows_host=false ;;
    MINGW* | MSYS* | CYGWIN*) windows_host=true ;;
    *) echo "$0: unknown host $host" >&2; exit 2 ;;
esac

# The target's host must be this machine: only the Android and Intel Mac
# dists cross-build.
case "$target:$host" in
    macos:Darwin | macos-x86_64:Darwin | linux:Linux | android-*:Darwin | android-*:Linux) ;;
    windows-x86_64:MINGW* | windows-x86_64:MSYS* | windows-aarch64:MINGW* | windows-aarch64:MSYS*) ;;
    *) echo "$0: $target does not build on $host" >&2; exit 2 ;;
esac

# Python runs the hash checks and unpacks the archives, so no host needs a
# shasum, xz or unzip of its own: a Windows machine's python is `python`.
if python3 -c '' 2>/dev/null; then
    py=python3
else
    py=python
fi
# What a program that is not a bash script sees of a path: on Windows the
# drive form with forward slashes, since the MSYS form of a path means nothing
# to meson and its compilers.
native_path() {
    if [[ "$windows_host" == true ]]; then
        cygpath -m "$1"
    else
        printf '%s\n' "$1"
    fi
}
sha256_of() { # FILE
    "$py" -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$(native_path "$1")"
}
unpack() { # ARCHIVE FOLDER [MEMBER-PREFIX...]: a .tar.gz, .tar.xz, .tar.bz2 or .zip
    local archive="$1" folder="$2"
    shift 2
    "$py" -I -c '
import shutil, sys, tarfile
archive, folder, prefixes = sys.argv[1], sys.argv[2], tuple(sys.argv[3:])
if not prefixes:
    shutil.unpack_archive(archive, folder)
else:
    with tarfile.open(archive) as tar:
        # Only the members under a prefix, whose first path part is the
        # archive'"'"'s own folder.
        tar.extractall(folder, [
            member for member in tar.getmembers()
            if member.name.split("/", 1)[-1].startswith(prefixes)
        ], filter="data")
' "$(native_path "$archive")" "$(native_path "$folder")" "$@"
}
cpu_count() {
    "$py" -c 'import os; print(os.cpu_count() or 1)'
}

holds_pin() {
    [[ -f "$dist/VERSION" && "$(cat "$dist/VERSION")" == "$release" ]]
}
if holds_pin; then
    finished=true
    exit 0
fi

# Downloads and tools live beside the store of dists (bae-libvips), not in it:
# builds deletes every folder of the store that no checkout's pin names.
cache="${XDG_CACHE_HOME:-$HOME/.cache}/bae-libvips-build"
mkdir -p "$cache/downloads" "$(dirname "$dist")"

# meson, ninja and pkgconf at pinned versions, from their own releases, which
# need only the python3, the compiler and the make the build already needs: no
# pip, which a host's system python may lack, and no Homebrew package. meson
# runs from its unpacked source, and pkgconf is installed as pkg-config, which
# meson finds libraries through.
case "$host:$(uname -m)" in
    Darwin:*) ninja=ninja-mac ;;
    Linux:x86_64) ninja=ninja-linux ;;
    Linux:aarch64 | Linux:arm64) ninja=ninja-linux-aarch64 ;;
    *)
        # A Windows machine builds for the architecture its compiler targets.
        if [[ "$target" == windows-aarch64 ]]; then
            ninja=ninja-winarm64
        else
            ninja=ninja-win
        fi ;;
esac

# The file that scripts/libvips/sources pins as NAME.
pinned_file() { # NAME
    awk -v name="$1" '$1 == name { print $2 }' "$script_dir/libvips/sources"
}
meson_tarball="$(pinned_file meson)"
ninja_zip="$(pinned_file "$ninja")"
pkgconf_tarball="$(pinned_file pkgconf)"
meson_name="${meson_tarball%.tar.gz}"
pkgconf_name="${pkgconf_tarball%.tar.xz}"
tools="$cache/tools/$meson_name-${ninja_zip%.zip}-$pkgconf_name"

# Put the file that scripts/libvips/sources pins as NAME in the downloads
# folder, unless it is there already, and check it.
download_pinned() { # NAME
    local name file sha256 url
    read -r name file sha256 url < <(awk -v name="$1" '$1 == name' "$script_dir/libvips/sources")
    url="${url%$'\r'}"
    file="$cache/downloads/$file"
    if [[ ! -f "$file" ]]; then
        curl -fL --retry 3 --retry-delay 2 -o "$file.part" "$url"
        mv "$file.part" "$file"
    fi
    if [[ "$(sha256_of "$file")" != "$sha256" ]]; then
        echo "$file does not match the pinned SHA-256; deleting it." >&2
        rm -f "$file"
        exit 1
    fi
}

exe=""
if [[ "$windows_host" == true ]]; then
    exe=".exe"
    # The compiler must be on PATH, and its link.exe ahead of the coreutils'
    # link that Git's bash puts first.
    if ! command -v cl >/dev/null; then
        echo "$0: cl is not on PATH; run this where the MSVC toolchain is set up (vcvarsall)." >&2
        exit 1
    fi
    case "${VSCMD_ARG_TGT_ARCH:-}:$target" in
        x64:windows-x86_64 | arm64:windows-aarch64) ;;
        *)
            echo "$0: the MSVC toolchain targets '${VSCMD_ARG_TGT_ARCH:-unknown}', not $target." >&2
            exit 1 ;;
    esac
    PATH="$(dirname "$(command -v cl)"):$PATH"
    export PATH
fi

if [[ ! -x "$tools/bin/meson" || ! -x "$tools/bin/ninja$exe" || ! -x "$tools/bin/pkg-config$exe" ]]; then
    rm -rf "$tools"
    mkdir -p "$tools/bin"
    download_pinned meson
    download_pinned "$ninja"
    download_pinned pkgconf
    # Only what meson runs from: its source tree also holds test cases whose
    # paths come near a Windows path's limit.
    unpack "$cache/downloads/$meson_tarball" "$tools" meson.py mesonbuild/
    unpack "$cache/downloads/$ninja_zip" "$tools/bin"
    chmod 755 "$tools/bin/ninja$exe"
    printf '#!/bin/sh\nexec %s "%s/%s/meson.py" "$@"\n' "$py" "$(native_path "$tools")" "$meson_name" > "$tools/bin/meson"
    chmod 755 "$tools/bin/meson"
    mkdir -p "$tools/pkgconf-src"
    unpack "$cache/downloads/$pkgconf_tarball" "$tools/pkgconf-src"
    (
        trap 'end_shell $? "$BASH_COMMAND" "$place"' EXIT
        cd "$tools/pkgconf-src/$pkgconf_name"
        if [[ "$windows_host" == true ]]; then
            # No ./configure and make on Windows: pkgconf builds with meson,
            # statically, so pkg-config.exe needs no DLL beside it.
            PATH="$tools/bin:$PATH" meson setup build --prefix="$(native_path "$tools")" \
                --buildtype=release --default-library=static -Dtests=disabled
            PATH="$tools/bin:$PATH" meson install -C build --quiet
            cp "$tools/bin/pkgconf.exe" "$tools/bin/pkg-config.exe"
        else
            ./configure --prefix="$tools" --disable-shared >/dev/null
            make -j"$(cpu_count)" >/dev/null
            make install >/dev/null
            ln -sf pkgconf "$tools/bin/pkg-config"
        fi
        trap - EXIT
    )
    rm -rf "$tools/pkgconf-src"
fi
export PATH="$tools/bin:$PATH"

vips_tarball="$(pinned_file vips)"
if [[ "$vips_tarball" != "vips-$libvips_version.tar.xz" ]]; then
    echo "$0: scripts/libvips/sources pins $vips_tarball, and the release is $release." >&2
    exit 1
fi
download_pinned vips
tarball="$cache/downloads/$vips_tarball"

# The folder's name is short because a Windows build's longest paths, deep in
# glib's tree, come near the 260 characters the compiler accepts.
work="$(mktemp -d "$(dirname "$dist")/.vb.XXXXXX")"
stage="$work/dist"
mkdir -p "$stage"

# Machine files and the compiler's settings for each target.
# An empty array is unbound to the bash 3.2 that macOS ships, so it expands
# through ${cross[@]+...}. `native` holds the options both meson builds take on
# the machine they run on.
cross=()
native=()
# libvips has C++ sources, so meson links its library with the C++ options.
native_vips=()
case "$target" in
    macos)
        export MACOSX_DEPLOYMENT_TARGET=15.0
        ;;
    macos-x86_64)
        export MACOSX_DEPLOYMENT_TARGET=15.0
        cat > "$work/cross.ini" <<EOF2
[binaries]
c = ['clang', '-arch', 'x86_64']
cpp = ['clang++', '-arch', 'x86_64']
objc = ['clang', '-arch', 'x86_64']
ar = 'ar'
ranlib = 'ranlib'
strip = 'strip'
install_name_tool = 'install_name_tool'
pkg-config = 'pkg-config'

[host_machine]
system = 'darwin'
subsystem = 'macos'
cpu_family = 'x86_64'
cpu = 'x86_64'
endian = 'little'

[properties]
needs_exe_wrapper = true
EOF2
        cross=(--cross-file "$work/cross.ini")
        # libjpeg-turbo's x86 code needs nasm, which macOS lacks.
        nasm_tarball="$(pinned_file nasm)"
        download_pinned nasm
        mkdir -p "$work/nasm"
        unpack "$cache/downloads/$nasm_tarball" "$work/nasm"
        (
            trap 'end_shell $? "$BASH_COMMAND" "$place"' EXIT
            cd "$work/nasm/${nasm_tarball%.tar.xz}"
            ./configure CFLAGS=-w >/dev/null
            make -j"$(cpu_count)" nasm >/dev/null
            trap - EXIT
        )
        export PATH="$work/nasm/${nasm_tarball%.tar.xz}:$PATH"
        ;;
    linux)
        # Each library finds the others beside it, wherever the dist is: the
        # checks of scripts/check-bundled-libraries.py require a runpath
        # relative to the library's own folder. meson quotes the value for
        # ninja's shell, so $ORIGIN reaches the linker as written.
        native=('-Dc_link_args=-Wl,-rpath,$ORIGIN')
        native_vips=('-Dc_link_args=-Wl,-rpath,$ORIGIN' '-Dcpp_link_args=-Wl,-rpath,$ORIGIN')
        ;;
    windows-x86_64 | windows-aarch64)
        # Each library links the Visual C++ runtime into itself, so the dist
        # needs no redistributable, and loads the Universal CRT, which is
        # part of Windows. The DLLs have to share that one: a file
        # descriptor and a FILE belong to the CRT that opened them, and
        # libvips opens its files through GLib's g_open and g_fopen. With a
        # CRT in each DLL, saving a file ends the process (0xc0000409). The
        # link options take their dash form because Git's bash rewrites an
        # argument that holds a slash form into a path.
        ucrt='-NODEFAULTLIB:libucrt.lib -DEFAULTLIB:ucrt.lib'
        native=(-Db_vscrt=static_from_buildtype "-Dc_link_args=$ucrt" "-Dcpp_link_args=$ucrt")
        native_vips=("${native[@]}")
        ;;
    android-aarch64 | android-x86_64)
        # shellcheck source=../apps/bae-android/toolchain.sh
        source "$repo_root/apps/bae-android/toolchain.sh"
        android_rust_env
        arch="${target#android-}"
        triple="$arch-linux-android"
        case "$arch" in
            aarch64) cpu_family=aarch64 ;;
            x86_64) cpu_family=x86_64 ;;
        esac
        clang="$ANDROID_NDK_TOOLCHAIN/bin/$triple$ANDROID_MIN_SDK-clang"
        cat > "$work/cross.ini" <<EOF2
[binaries]
c = '$clang'
cpp = '$clang++'
ar = '$ANDROID_NDK_TOOLCHAIN/bin/llvm-ar'
ranlib = '$ANDROID_NDK_TOOLCHAIN/bin/llvm-ranlib'
strip = '$ANDROID_NDK_TOOLCHAIN/bin/llvm-strip'
pkg-config = 'pkg-config'

[host_machine]
system = 'android'
cpu_family = '$cpu_family'
cpu = '$arch'
endian = 'little'

[properties]
needs_exe_wrapper = true

# libexif calls log and exp2 and finds them in the compiler's builtins, but a
# shared library names libm itself. meson finds iconv by linking a C++ test
# program against it, so both languages name the folder libiconv is in.
[built-in options]
c_link_args = ['-lm', '-L$stage/lib']
cpp_link_args = ['-lm', '-L$stage/lib']
EOF2
        cross=(--cross-file "$work/cross.ini")
        ;;
    *)
        echo "$0: unknown target $target" >&2
        exit 2
        ;;
esac

# Neither build may find a library outside the dist it is making.
PKG_CONFIG_LIBDIR="$(native_path "$stage/lib/pkgconfig")"
export PKG_CONFIG_LIBDIR
unset PKG_CONFIG_PATH

# glib needs iconv, which Android's libc has only from API 28 on, and the app
# runs from API 26: libiconv ships beside the other libraries. libtool names a
# library by its version, which Android's package step and loader do not find
# (-avoid-version).
if [[ "$target" == android-* ]]; then
    iconv_tarball="$(pinned_file libiconv)"
    download_pinned libiconv
    mkdir -p "$work/iconv"
    unpack "$cache/downloads/$iconv_tarball" "$work/iconv"
    (
        trap 'end_shell $? "$BASH_COMMAND" "$place"' EXIT
        cd "$work/iconv/${iconv_tarball%.tar.gz}"
        export CC="$clang" AR="$ANDROID_NDK_TOOLCHAIN/bin/llvm-ar" RANLIB="$ANDROID_NDK_TOOLCHAIN/bin/llvm-ranlib"
        ./configure --host="$triple" --prefix="$stage" --libdir="$stage/lib" \
            --enable-shared --disable-static --disable-nls --disable-rpath
        make -j"$(cpu_count)" LDFLAGS=-avoid-version
        make install
        trap - EXIT
    )
    rm -f "$stage"/lib/libiconv.la "$stage"/lib/libcharset.la
    # glib's iconv test includes iconv.h from here.
    export CPATH="$stage/include"
fi

# The libraries.
cp -R "$script_dir/libvips/deps" "$work/deps"
# The downloads of the wraps are kept beside the other downloads. They are
# copied in and out, not linked, because a link is a copy in Git's bash on
# Windows.
mkdir -p "$cache/downloads/wraps"
rm -rf "$work/deps/subprojects/packagecache"
cp -R "$cache/downloads/wraps" "$work/deps/subprojects/packagecache"
mkdir -p "$stage/lib/pkgconfig"
meson setup "$(native_path "$work/deps-build")" "$(native_path "$work/deps")" ${cross[@]+"${cross[@]}"} \
    --prefix="$(native_path "$stage")" --libdir=lib ${native[@]+"${native[@]}"} \
    --buildtype=release --default-library=shared
meson install -C "$(native_path "$work/deps-build")" --quiet
cp -R "$work/deps/subprojects/packagecache/." "$cache/downloads/wraps/"
# libarchive's wrap installs no headers: archive.h and archive_entry.h are its
# whole public interface, and meson refuses to install a nested subproject's
# files from the project above it.
cp "$work"/deps/subprojects/libarchive-*/libarchive/archive.h \
    "$work"/deps/subprojects/libarchive-*/libarchive/archive_entry.h "$stage/include/"

# libvips.
mkdir -p "$work/src"
unpack "$tarball" "$work/src"
# libvips builds a fuzzing program for each of its loaders, which nothing here
# runs, and the stand-in for the fuzzing engine does not compile with MSVC.
"$py" -I -c '
import pathlib, sys
meson = pathlib.Path(sys.argv[1], "meson.build")
text = meson.read_text()
assert "subdir(\x27fuzz\x27)\n" in text
meson.write_text(text.replace("subdir(\x27fuzz\x27)\n", ""))
' "$(native_path "$work/src/vips-$libvips_version")"
meson setup "$(native_path "$work/vips-build")" "$(native_path "$work/src/vips-$libvips_version")" ${cross[@]+"${cross[@]}"} \
    --prefix="$(native_path "$stage")" --libdir=lib ${native_vips[@]+"${native_vips[@]}"} \
    --buildtype=release --default-library=shared --wrap-mode=nofallback \
    -Dmodules=disabled -Dintrospection=disabled -Ddocs=false -Dcplusplus=false \
    -Dexamples=false -Ddeprecated=false \
    -Dcfitsio=disabled -Dcgif=disabled -Dexif=enabled -Dfftw=disabled \
    -Dfontconfig=disabled -Darchive=enabled -Dheif=disabled -Dimagequant=disabled \
    -Djpeg=enabled -Duhdr=disabled -Djpeg-xl=disabled -Dlcms=enabled \
    -Dmagick=disabled -Dmatio=disabled -Dnifti=disabled -Dopenexr=disabled \
    -Dopenjpeg=disabled -Dopenslide=disabled -Dhighway=disabled -Dorc=disabled \
    -Dpangocairo=disabled -Dpdfium=disabled -Dpng=enabled -Dpoppler=disabled \
    -Dquantizr=disabled -Draw=disabled -Drsvg=disabled -Dspng=disabled \
    -Dtiff=enabled -Dwebp=enabled -Dzlib=enabled
meson install -C "$(native_path "$work/vips-build")" --quiet

# What the dist keeps: the shared libraries and the headers. On Windows the
# DLLs are in bin/ and their import libraries in lib/.
if [[ "$windows_host" == true ]]; then
    find "$stage/bin" -type f ! -name '*.dll' -delete
else
    rm -rf "$stage/bin"
fi
rm -rf "$stage/share" "$stage/lib/gio" "$stage/lib/pkgconfig"
rm -f "$stage"/lib/*.a "$stage"/lib/libgirepository*

if [[ "$target" == macos* ]]; then
    # meson names each library by its absolute install path, which would tie
    # the dist to this folder. @rpath names resolve through the binary's own
    # rpath, as bae-ffmpeg's do. Changing a name invalidates the signature, so
    # each library is signed again, ad hoc.
    for lib in "$stage"/lib/*.dylib; do
        [[ -L "$lib" ]] && continue
        install_name_tool -id "@rpath/$(basename "$lib")" "$lib"
        while read -r dependency; do
            install_name_tool -change "$dependency" "@rpath/$(basename "$dependency")" "$lib"
        done < <(otool -L "$lib" | tail -n +2 | awk '{print $1}' | grep "^$stage/" || true)
        codesign --force --sign - "$lib"
    done
    "$py" "$script_dir/check-bundled-libraries.py" "$stage"
elif [[ "$windows_host" == true ]]; then
    "$py" "$(native_path "$script_dir/check-bundled-libraries.py")" "$(native_path "$stage/bin")"
else
    "$py" "$script_dir/check-bundled-libraries.py" --platform "${target%%-*}" "$stage"
fi

printf '%s\n' "$release" > "$stage/VERSION"
chmod 755 "$stage"
if [[ -e "$dist" ]] && ! holds_pin; then
    rm -rf "$dist"
fi
# rename(2) puts the dist in place at once, and fails when another build put a
# dist there after the check above.
if "$py" -c 'import os, sys; os.rename(sys.argv[1], sys.argv[2])' "$(native_path "$stage")" "$(native_path "$dist")" 2>/dev/null; then
    echo "bae-libvips $release ($target) installed to: $dist"
elif holds_pin; then
    echo "bae-libvips $release ($target) was already installed to: $dist"
else
    echo "$0: could not put $stage in place as $dist" >&2
    exit 1
fi
finished=true
