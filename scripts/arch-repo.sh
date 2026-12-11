#!/usr/bin/env bash
# Builds a release's Arch package (nimbra-bin, the PKGBUILD's) and Nimbra's pacman repository
# from it, both signed.
#
#   scripts/arch-repo.sh <folder with nimbra-<version>-linux-{x86_64,aarch64}.tar.gz> <output folder>
#
# Run as root on Arch Linux x86_64 (the publish job runs it in an archlinux container):
# makepkg runs as a user of its own. Arch is x86_64 only; Arch Linux ARM keeps the PKGBUILD.
# The repository is nimbra.me/arch/x86_64: the website sends nimbra.db and its signature to
# the newest GitHub Release that has them, and the package to its own release. Written to the
# output folder, as the release assets:
#
#   arch-x86_64-nimbra.db, arch-x86_64-nimbra.db.sig,
#   nimbra-bin-<version>-1-x86_64.pkg.tar.zst, nimbra-bin-<version>-1-x86_64.pkg.tar.zst.sig
#
# The signing key is the APT repository's, from NIMBRA_APT_SIGNING_KEY (an armored secret
# key), imported into a GnuPG folder of its own that is deleted after.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 <packages folder> <output folder>" >&2
  exit 2
fi
here="$(cd "$(dirname "$0")" && pwd)"
packages="$(cd "$1" && pwd)"
mkdir -p "$2"
out="$(cd "$2" && pwd)"
: "${NIMBRA_APT_SIGNING_KEY:?NIMBRA_APT_SIGNING_KEY is not set}"

found=("$packages"/nimbra-*-linux-x86_64.tar.gz)
if [ ! -f "${found[0]}" ] || [ "${#found[@]}" -ne 1 ]; then
  echo "need exactly one nimbra-<version>-linux-x86_64.tar.gz in $packages" >&2
  exit 1
fi
tarball="${found[0]}"
version="$(basename "$tarball")"
version="${version#nimbra-}"
version="${version%-linux-x86_64.tar.gz}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"

pacman -Sy --needed --noconfirm --quiet fakeroot >/dev/null

# The package, as `makepkg -si` with the release's PKGBUILD makes it, from the tarball here
# (makepkg checks its SHA-256). Its dependencies are needed only to install it.
id -u nimbra-build >/dev/null 2>&1 || useradd --system --no-create-home nimbra-build
mkdir "$work/build"
"$here/pkgbuild.sh" "$version" "$packages" >"$work/build/PKGBUILD"
cp "$tarball" "$work/build/"
chown -R nimbra-build "$work/build"
(cd "$work/build" && runuser -u nimbra-build -- makepkg --nodeps --noconfirm >/dev/null)
pkg="nimbra-bin-$version-1-x86_64.pkg.tar.zst"
test -f "$work/build/$pkg"

# Signed with the release key only, from a GnuPG folder of its own.
export GNUPGHOME="$work/gnupg"
mkdir -m 700 "$GNUPGHOME"
printf '%s\n' "$NIMBRA_APT_SIGNING_KEY" | gpg --batch --quiet --import 2>/dev/null
key="$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr/ {print $10; exit}')"
if [ -z "$key" ]; then
  echo "NIMBRA_APT_SIGNING_KEY holds no secret key" >&2
  exit 1
fi
sign() { gpg --batch --yes --local-user "$key" --digest-algo SHA512 --detach-sign -o "$1.sig" "$1"; }

mkdir "$work/repo"
cp "$work/build/$pkg" "$work/repo/"
sign "$work/repo/$pkg"
# The database names the package and carries its signature.
repo-add --quiet "$work/repo/nimbra.db.tar.gz" "$work/repo/$pkg"
sign "$work/repo/nimbra.db.tar.gz"

cp "$work/repo/nimbra.db.tar.gz" "$out/arch-x86_64-nimbra.db"
cp "$work/repo/nimbra.db.tar.gz.sig" "$out/arch-x86_64-nimbra.db.sig"
cp "$work/repo/$pkg" "$work/repo/$pkg.sig" "$out/"
chmod 644 "$out/arch-x86_64-nimbra.db" "$out/arch-x86_64-nimbra.db.sig" "$out/$pkg" "$out/$pkg.sig"
ls "$out/arch-x86_64-nimbra.db" "$out/arch-x86_64-nimbra.db.sig" "$out/$pkg" "$out/$pkg.sig"
