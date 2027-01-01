#!/usr/bin/env bash
# Construit le paquet .deb de l'app à partir du binaire release.
#
#   cargo build --release --locked
#   packaging/build-deb.sh [dossier de sortie]
#
# Le paquet contient le binaire, son lanceur et son icône : les polices, les
# styles, les icônes de l'interface et le schéma des préférences sont déjà
# dans le binaire. Ses dépendances sont lues dans le binaire lui-même
# (dpkg-shlibdeps) : le paquet vaut pour la version d'Ubuntu qui l'a construit.
#
# OVERKILL_DEB_VERSION remplace la version calculée (voir `version`).
set -euo pipefail

app=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$app/target/deb}
binary=$app/target/release/overkill
id=dev.overkill.Dashboard

[ -x "$binary" ] || { echo "binaire absent : lancer cargo build --release" >&2; exit 1; }

# La version de Cargo.toml, puis le moment du dernier commit : chaque commit
# de main donne une version plus haute que la précédente, qu'apt installe.
version() {
  local base stamp
  base=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$app/Cargo.toml" | head -n 1)
  stamp=$(TZ=UTC git -C "$app" log -1 --format=%cd --date=format-local:%Y%m%d%H%M)
  echo "$base+$stamp"
}
version=${OVERKILL_DEB_VERSION:-$(version)}
arch=$(dpkg --print-architecture)

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
root=$stage/overkill

install -Dm755 "$binary" "$root/usr/bin/overkill"
strip --strip-unneeded "$root/usr/bin/overkill"
install -Dm644 "$app/packaging/$id.desktop" "$root/usr/share/applications/$id.desktop"
install -Dm644 "$app/data/icons/overkill-mark.svg" \
  "$root/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 /dev/stdin "$root/usr/share/doc/overkill/copyright" <<COPYRIGHT
Overkill, l'app Ubuntu du Dashboard Overkill. Projet personnel, non distribué.

Embarque les polices Inter et Montserrat (SIL Open Font License 1.1) et des
icônes Phosphor (licence MIT).
COPYRIGHT

# dpkg-shlibdeps lit un debian/control : un fichier minimal lui suffit.
mkdir -p "$stage/deps/debian"
printf 'Source: overkill\n\nPackage: overkill\nArchitecture: any\n' >"$stage/deps/debian/control"
depends=$(cd "$stage/deps" && dpkg-shlibdeps -O -e"$root/usr/bin/overkill" 2>/dev/null |
  sed -n 's/^shlibs:Depends=//p')
[ -n "$depends" ] || { echo "dépendances illisibles" >&2; exit 1; }

size=$(du -sk "$root/usr" | cut -f1)
mkdir -p "$root/DEBIAN"
cat >"$root/DEBIAN/control" <<CONTROL
Package: overkill
Version: $version
Architecture: $arch
Maintainer: ${OVERKILL_DEB_MAINTAINER:-Dashboard Overkill <noreply@example.invalid>}
Installed-Size: $size
Depends: $depends
Recommends: gnome-keyring
Section: misc
Priority: optional
Description: Dashboard Overkill, app native Ubuntu
 Projets, tickets et diagrammes du Dashboard Overkill, dans une app
 GTK 4 et libadwaita.
CONTROL

mkdir -p "$out"
deb=$out/overkill_${version}_${arch}.deb
dpkg-deb --root-owner-group --build "$root" "$deb" >/dev/null
echo "$deb"
