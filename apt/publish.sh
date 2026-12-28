#!/usr/bin/env bash
set -euo pipefail
: "${APT_PRIVATE_KEY:?}" "${APT_PASSPHRASE:?}" "${APT_FINGERPRINT:?}"
[[ $APT_FINGERPRINT =~ ^[A-F0-9]{40}$ ]]
export GNUPGHOME
GNUPGHOME=$(mktemp -d)
trap 'gpgconf --kill gpg-agent || true; rm -rf "$GNUPGHOME"' EXIT
export -n APT_PRIVATE_KEY APT_PASSPHRASE
printf '%s\n' "$APT_PRIVATE_KEY" | gpg --batch --import
unset APT_PRIVATE_KEY
mkdir site
mkdir -p site/pool/main site/dists/stable/main/binary-amd64
packages=(dist/*.deb)
[[ ${#packages[@]} == 1 && $(dpkg-deb -f "${packages[0]}" Package) == nusa-island ]]
cp "${packages[0]}" site/pool/main/
sed "s/@FINGERPRINT@/$APT_FINGERPRINT/g" apt/install.sh > site/install.sh
cd site
gpg --batch --armor --export "$APT_FINGERPRINT" > public.key
test -s public.key
gpg --dearmor <public.key >nusa-island.gpg
index=dists/stable/main/binary-amd64/Packages
dpkg-scanpackages -a amd64 pool /dev/null > "$index"
grep -qx 'Package: nusa-island' "$index"
gzip -n9c "$index" > "$index.gz"
cd dists/stable
{
    echo 'Origin: Nusa Island'
    echo 'Label: Nusa Island'
    echo 'Suite: stable'
    echo 'Codename: stable'
    echo 'Architectures: amd64'
    echo 'Components: main'
    echo "Date: $(LC_ALL=C date -Ru)"
    echo 'SHA256:'
    for file in main/binary-amd64/Packages{,.gz}; do
        printf ' %s %s %s\n' "$(sha256sum "$file" | cut -d' ' -f1)" "$(stat -c %s "$file")" "$file"
    done
} >Release
sign() {
    printf '%s\n' "$APT_PASSPHRASE" | gpg --batch --pinentry-mode loopback --passphrase-fd 0 --local-user "$APT_FINGERPRINT" --digest-algo SHA256 "$@" Release
}
sign --output InRelease --clearsign
sign --output Release.gpg --armor --detach-sign
unset APT_PASSPHRASE
gpg --batch --verify InRelease
gpg --batch --verify Release.gpg Release
