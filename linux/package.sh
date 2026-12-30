#!/usr/bin/env bash
# Run from the repository root with a locked release build.
set -euo pipefail
bin=${CARGO_TARGET_DIR:-target}/release/ytm-rs
dest=${1:-target/dist}
name=iso-phase-linux-x86_64
mkdir -p "$dest"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
pkg=$stage/$name
mkdir -p "$pkg/licenses" "$pkg/docs" "$pkg/assets"
sed -n '/^version = "/{s/^version = "//;s/"$//;p;q;}' Cargo.toml >"$pkg/VERSION"
install -m755 "$bin" "$pkg/ytm-rs"
install -m755 linux/{iso-phase,render.sh,update.sh} "$pkg"
cp assets/iso-phase/png/256.png "$pkg/icon.png"
cp -R assets/iso-phase "$pkg/assets/"
cp -R docs/images "$pkg/docs/"
cp LICENSE README.md NOTICE.md BRAND.md CHANGELOG.md DESIGN_SYSTEM.md MOTION_SYSTEM.md TESTING.md "$pkg/"
cp assets/{fonts,japanese}/LICENSE* linux/LICENSE* "$pkg/licenses/"
for lib in epaint winit souvlaki; do
    mkdir -p "$pkg/licenses/$lib"
    cp vendor/"$lib"/LICENSE* "$pkg/licenses/$lib/"
done
tar --owner=0 --group=0 --numeric-owner -C "$stage" -czf "$dest/$name.tar.gz" "$name"
cp linux/update.sh "$dest/update.sh"
(cd "$dest" && sha256sum "$name.tar.gz" update.sh >SHA256SUMS)
