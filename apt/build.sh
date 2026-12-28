#!/usr/bin/env bash
set -euo pipefail
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
[[ $(sed -n 's/^Version: //p' package/DEBIAN/control) == "$version" ]]
[[ $(dpkg --print-architecture) == amd64 ]]
cargo test --locked
cargo build --locked --release
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
install -Dm644 package/DEBIAN/control "$root/DEBIAN/control"
install -Dm755 target/release/nusa-island "$root/usr/bin/nusa-island"
install -Dm644 nusa-island.desktop "$root/usr/share/applications/nusa-island.desktop"
install -Dm644 nusa-island.svg "$root/usr/share/icons/hicolor/scalable/apps/nusa-island.svg"
mkdir -p dist
dpkg-deb --root-owner-group --build "$root" "dist/nusa-island_${version}_amd64.deb"
