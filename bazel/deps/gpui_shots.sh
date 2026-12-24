#!/bin/sh
set -euf

binary=$1
manifest=$PWD/$2
shift 2
. bazel/libtest_filter.sh
runtime=${manifest%/share/vulkan/icd.d/*}
libdir=$runtime/lib/x86_64-linux-gnu

test -r "$manifest"
test -r "$libdir/libvulkan.so.1"
test -r "$libdir/libvulkan_lvp.so"

# Only the pinned lavapipe Vulkan driver is available to the renderer.
export VK_DRIVER_FILES="$manifest"
export LD_LIBRARY_PATH="$libdir:$TEST_SRCDIR/+native_dists+ffmpeg_linux_x86_64/lib:$TEST_SRCDIR/+native_dists+libvips_linux_x86_64/lib"
export __EGL_VENDOR_LIBRARY_FILENAMES=/dev/null
export LIBGL_DRIVERS_PATH="$TEST_TMPDIR"
export XDG_RUNTIME_DIR="$TEST_TMPDIR"
export TZ=UTC LC_ALL=C.UTF-8 SEED=0
unset DISPLAY WAYLAND_DISPLAY GPUI_DEVICE_ID
unset GPUI_FONTS_GAMMA GPUI_FONTS_GRAYSCALE_ENHANCED_CONTRAST GPUI_FONTS_SUBPIXEL_ENHANCED_CONTRAST

if [ -n "${TEST_SHARD_STATUS_FILE:-}" ]; then
    : >"$TEST_SHARD_STATUS_FILE"
fi
exec "$binary" "$@"
