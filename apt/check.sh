#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/lists/partial"
echo "deb [arch=amd64 signed-by=$PWD/site/nusa-island.gpg] file:$PWD/site stable main" >"$tmp/test.list"
opts=(-o Dir::Etc::sourcelist="$tmp/test.list" -o Dir::Etc::sourceparts=- -o Dir::State::lists="$tmp/lists" -o Dir::Cache="$tmp" -o APT::Sandbox::User="$(id -un)")
apt-get "${opts[@]}" -o APT::Update::Error-Mode=any update
version=$(dpkg-deb -f dist/*.deb Version)
(cd "$tmp" && apt-get "${opts[@]}" download "nusa-island=$version")
cmp dist/*.deb "$tmp"/*.deb
