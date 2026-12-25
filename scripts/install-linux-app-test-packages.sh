#!/usr/bin/env bash
# Install, in a Debian container, what the app and the scripts that open it need
# (start-linux-app.sh, upgrade-linux-app.sh, open-linux-release-page.sh): the
# libraries that the app loads and the image does not carry, FUSE, which mounts
# the image, a display with a window manager, a session bus, a keyring, the
# accessibility bus, the desktop portal, which opens web pages, and the scripts'
# own tools.
set -euo pipefail

apt-get update
apt-get install --yes --no-install-recommends \
    libasound2t64 libfontconfig1 fonts-dejavu-core libxkbcommon-x11-0 libxcb1 libx11-xcb1 libwayland-client0 \
    mesa-vulkan-drivers libvulkan1 \
    fuse3 \
    xvfb xauth x11-utils openbox wmctrl xdotool imagemagick \
    dbus dbus-x11 gnome-keyring \
    at-spi2-core gir1.2-atspi-2.0 python3-gi libglib2.0-bin \
    xdg-desktop-portal xdg-desktop-portal-gtk \
    ca-certificates openssl python3 unzip
