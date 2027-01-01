#!/usr/bin/env bash
# Range des paquets .deb dans un dépôt apt signé, prêt à être servi tel quel.
#
#   packaging/build-repo.sh <dossier des .deb> <dossier du dépôt>
#
# La clé qui signe est celle du trousseau GnuPG courant (GNUPGHOME), ou celle
# que nomme APT_GPG_KEY_ID. APT_GPG_PASSPHRASE donne sa phrase secrète, si
# elle en a une. APT_URL est l'adresse où le dépôt sera servi : elle est
# écrite dans `overkill.sources`, le fichier à poser sur le poste.
set -euo pipefail

debs=${1:?dossier des .deb manquant}
repo=${2:?dossier du dépôt manquant}
url=${APT_URL:-https://apt.pierre-gaillard.dev}
suite=stable
component=main
arch=$(dpkg --print-architecture)

gpg=(gpg --batch --yes)
[ -z "${APT_GPG_KEY_ID:-}" ] || gpg+=(--local-user "$APT_GPG_KEY_ID")
if [ -n "${APT_GPG_PASSPHRASE:-}" ]; then
  gpg+=(--pinentry-mode loopback --passphrase-fd 3)
  exec 3<<<"$APT_GPG_PASSPHRASE"
fi

rm -rf "${repo:?}/dists" "${repo:?}/pool"
pool=$repo/pool/$component/o/overkill
index=$repo/dists/$suite/$component/binary-$arch
mkdir -p "$pool" "$index"
cp "$debs"/overkill_*.deb "$pool/"

# L'index des paquets : les chemins sont relatifs à la racine du dépôt.
(cd "$repo" && dpkg-scanpackages --arch "$arch" pool 2>/dev/null) >"$index/Packages"
[ -s "$index/Packages" ] || { echo "aucun paquet dans $debs" >&2; exit 1; }
gzip -9 -n -k -f "$index/Packages"

# Release : ce qu'apt vérifie. Il liste les index avec leur empreinte, et
# c'est lui qui est signé.
release=$repo/dists/$suite/Release
{
  echo "Origin: Overkill"
  echo "Label: Overkill"
  echo "Suite: $suite"
  echo "Codename: $suite"
  echo "Architectures: $arch"
  echo "Components: $component"
  echo "Description: Dashboard Overkill, app native Ubuntu"
  echo "Date: $(date -Ru)"
  echo "SHA256:"
  (cd "$repo/dists/$suite" && for file in "$component/binary-$arch"/Packages*; do
    printf ' %s %s %s\n' "$(sha256sum "$file" | cut -d' ' -f1)" "$(stat -c %s "$file")" "$file"
  done)
} >"$release"

# Une phrase secrète ne se lit qu'une fois : elle est rouverte pour chaque signature.
sign() {
  [ -z "${APT_GPG_PASSPHRASE:-}" ] || exec 3<<<"$APT_GPG_PASSPHRASE"
  "${gpg[@]}" "$@"
}
sign --clearsign --output "$repo/dists/$suite/InRelease" "$release"
sign --detach-sign --armor --output "$release.gpg" "$release"

# La clé publique, et la déclaration du dépôt pour le poste.
key=()
[ -z "${APT_GPG_KEY_ID:-}" ] || key=("$APT_GPG_KEY_ID")
gpg --batch --yes --export "${key[@]}" >"$repo/overkill.gpg"
[ -s "$repo/overkill.gpg" ] || { echo "aucune clé publique à exporter" >&2; exit 1; }
cat >"$repo/overkill.sources" <<SOURCES
Types: deb
URIs: $url
Suites: $suite
Components: $component
Architectures: $arch
Signed-By: /etc/apt/keyrings/overkill.gpg
SOURCES

echo "$repo"
