#!/usr/bin/env bash
set -euo pipefail

# Build Linux installers for all major distributions:
# - .deb (Debian, Ubuntu, Linux Mint, Pop!_OS)
# - .rpm (Fedora, RHEL, openSUSE)
# - .AppImage (Universal Linux: Arch, NixOS, Gentoo, etc.)

mkdir -p dist/linux

echo "Building Orynthia release packages for Linux (.deb, .rpm, .AppImage)..."
dx bundle -p desktop --release \
  --package-types deb \
  --package-types rpm \
  --package-types appimage \
  --out-dir dist/linux

echo "Linux installers created in dist/linux/:"
ls -lh dist/linux/
