#!/usr/bin/env bash
set -euo pipefail
base=https://tbktekno.github.io/nusa-island
expected='@FINGERPRINT@'
[[ $(dpkg --print-architecture) == amd64 ]] || { echo 'Hanya untuk amd64'; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$base/public.key" -o "$tmp/public.key"
fingerprint=$(gpg --homedir "$tmp" --batch --show-keys --with-colons "$tmp/public.key" |
    awk -F: '$1=="pub"{p=1} p && $1=="fpr"{print $10;p=0}')
[[ $fingerprint == "$expected" ]] || { echo 'Sidik jari GPG tidak cocok'; exit 1; }
gpg --dearmor <"$tmp/public.key" >"$tmp/key.gpg"
curl -fsSL "$base/dists/stable/InRelease" -o "$tmp/InRelease"
gpgv --keyring "$tmp/key.gpg" "$tmp/InRelease"
key=/etc/apt/keyrings/nusa-island.gpg
echo "deb [arch=amd64 signed-by=$key] $base/ stable main" >"$tmp/nusa-island.list"
sudo install -d -m755 /etc/apt/keyrings
sudo install -m644 "$tmp/key.gpg" "$key"
sudo install -m644 "$tmp/nusa-island.list" /etc/apt/sources.list.d/nusa-island.list
sudo apt-get update
sudo apt-get install nusa-island
