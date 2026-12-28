#!/usr/bin/env bash
set -euo pipefail
repo=Tbktekno/nusa-island
fingerprint=${1^^}
[[ $fingerprint =~ ^[A-F0-9]{40}$ ]] || { echo 'Gunakan fingerprint utama 40 karakter tanpa spasi'; exit 1; }
gh auth status --hostname github.com
gpg --list-secret-keys "$fingerprint"
if ! gh api "repos/$repo/pages" --jq .build_type >/dev/null 2>&1; then
    gh api -X POST "repos/$repo/pages" -f build_type=workflow >/dev/null
fi
[[ $(gh api "repos/$repo/pages" --jq .build_type) == workflow ]] || { echo 'Pilih GitHub Actions di Settings → Pages'; exit 1; }
export GPG_TTY
GPG_TTY=$(tty)
read -rs -p 'Passphrase GPG untuk GitHub Actions: ' pass
echo
[[ -n $pass ]]
key=$(gpg --armor --export-secret-keys "$fingerprint")
[[ -n $key ]]
printf '%s\n' "$key" | gh secret set APT_PRIVATE_KEY -R "$repo"
unset key
printf '%s' "$pass" | gh secret set APT_PASSPHRASE -R "$repo"
unset pass
gh variable set APT_FINGERPRINT -R "$repo" --body "$fingerprint"
gh workflow run apt.yml -R "$repo" --ref main
echo "https://github.com/$repo/actions/workflows/apt.yml"
