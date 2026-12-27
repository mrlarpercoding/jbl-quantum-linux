#!/bin/sh
# Build an installable Arch package (.pkg.tar.zst) from this tree.
# Usage: ./build-pkg.sh [--rebuild]     (run from the repo root)
# Produces: packaging/jbl-quantum-0.1.0-1-x86_64.pkg.tar.zst
set -eu
cd "$(dirname "$0")"
PKGVER=$(grep -m1 '^pkgver=' packaging/PKGBUILD | cut -d= -f2)
PKGREL=$(grep -m1 '^pkgrel=' packaging/PKGBUILD | cut -d= -f2)
TARBALL="packaging/jbl-quantum-$PKGVER.tar.gz"
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

# Clean source export: no build artifacts, extracted Windows DLLs, or the
# decompiled sources (kept in the repo, but not needed to build).
# Drop makepkg's own $srcdir/$pkgdir first, or a rebuild re-embeds them.
rm -rf packaging/src packaging/pkg
mkdir -p "$STAGE/jbl-quantum-$PKGVER"
tar --exclude='./.git' --exclude='./build' --exclude='./rust/target' \
    --exclude='./extracted' --exclude='./decompiled-src' \
    --exclude='./packaging/src' --exclude='./packaging/pkg' \
    --exclude='./packaging/*.pkg.tar.zst' --exclude='./packaging/*.tar.gz' \
    --exclude='./packaging/*.tar.*' \
    -cf - . | tar -xf - -C "$STAGE/jbl-quantum-$PKGVER"
tar -czf "$TARBALL" -C "$STAGE" "jbl-quantum-$PKGVER"
echo "source tarball: $TARBALL ($(du -h "$TARBALL" | cut -f1))"

cd packaging
makepkg -f ${1:+--force} 2>/dev/null || makepkg -f
echo "built: $(ls jbl-quantum-$PKGVER-$PKGREL-*.pkg.tar.zst)"
