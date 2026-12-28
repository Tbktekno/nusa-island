#!/usr/bin/env bash
set -euo pipefail
tmp=$(mktemp -d)
export GNUPGHOME="$tmp/keys"
mkdir -m700 "$GNUPGHOME"
trap 'gpgconf --kill gpg-agent || true; rm -rf "$tmp"' EXIT
cp -r apt dist "$tmp/"
cd "$tmp"
export APT_PASSPHRASE=test-only
gpg --batch --pinentry-mode loopback --passphrase "$APT_PASSPHRASE" --quick-generate-key 'Local test <test@example.invalid>' rsa2048 sign 1d
export APT_FINGERPRINT APT_PRIVATE_KEY
APT_FINGERPRINT=$(gpg --with-colons --list-keys | awk -F: '$1=="fpr"{print $10;exit}')
APT_PRIVATE_KEY=$(gpg --batch --pinentry-mode loopback --passphrase "$APT_PASSPHRASE" --armor --export-secret-keys "$APT_FINGERPRINT")
bash apt/publish.sh
unset APT_PRIVATE_KEY APT_PASSPHRASE
bash apt/check.sh
