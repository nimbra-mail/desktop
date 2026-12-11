#!/usr/bin/env bash
# Packs Nimbra as an AppImage, dist/nimbra-<version>-linux-<arch>.AppImage: one file that
# runs on most desktops, WebKitGTK, GTK, GLib and libsoup inside it, so the system needs none
# of them. From the system it takes glibc (the build system's: 2.35 or newer when built on
# Ubuntu 22.04, as CI does, so Ubuntu 22.04, Debian 12, Fedora 36), the graphics drivers (Mesa or NVIDIA's GL, EGL and Vulkan), X11 and Wayland's client
# libraries, fontconfig and FreeType, and GnuTLS with p11-kit, so TLS uses the system's
# trusted certificates where each distribution keeps them.
#
# linux/AppRun starts it: it points GTK and GIO at their files inside and keeps the host's
# own values, which the programs Nimbra opens get back (restore_host_environment in GPUI's
# patch). WebKitGTK starts its helper processes from a path built into the library, which is
# rewritten (to ././/lib/...) to find them inside, from the folder AppRun starts it in.
#
# The AppImage updates itself (src/update_linux.rs) from latest-appimage-<machine>.json.
#
# Run on Ubuntu 22.04 after the build (CI's `appimage` job), with the build's dependencies and
# patchelf, dpkg-dev, librsvg2-common and glib-networking. NIMBRA_BINARY=<path> packs that
# binary (default target/release/nimbra). The tools (linuxdeploy and its GTK plugin,
# appimagetool and the AppImage runtime) are fetched at the versions below and checked
# by their SHA-256.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_ID=com.riangle.nimbra
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
TRIPLET="$(dpkg-architecture -qDEB_HOST_MULTIARCH)"
BINARY="${NIMBRA_BINARY:-${CARGO_TARGET_DIR:-target}/release/nimbra}"
DIST=dist
[ -x "$BINARY" ] || { echo "error: no binary at $BINARY" >&2; exit 1; }

LINUXDEPLOY=1-alpha-20251107-1
GTK_PLUGIN=7a3fbc31a9e5075073ff8790f26effbac5f84453
APPIMAGETOOL=1.9.1
RUNTIME=20251108
case "$ARCH" in
  x86_64)
    linuxdeploy_sha=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
    appimagetool_sha=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
    runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
    ;;
  aarch64)
    linuxdeploy_sha=620095110d693282b8ebeb244a95b5e911cf8f65f76c88b4b47d16ae6346fcff
    appimagetool_sha=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158
    runtime_sha=00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444
    ;;
  *) echo "error: no AppImage tools for $ARCH" >&2; exit 1 ;;
esac
gtk_plugin_sha=b0f4cbc684a0103a9651f0955b635eaea0096b3a66c0f5a2c2aa337960375171

tools="${NIMBRA_APPIMAGE_TOOLS:-${XDG_CACHE_HOME:-$HOME/.cache}/nimbra-appimage}"
mkdir -p "$tools"
# Downloads <url> to <name> in the tools folder, unless it is there, and checks its SHA-256.
fetch() {
  local name=$1 url=$2 sha=$3
  [ -f "$tools/$name" ] || curl -sSfL --retry 3 -o "$tools/$name.part" "$url"
  [ -f "$tools/$name" ] || mv "$tools/$name.part" "$tools/$name"
  echo "$sha  $tools/$name" | sha256sum -c --quiet - ||
    { rm -f "$tools/$name"; echo "error: $name is not the expected file" >&2; exit 1; }
  chmod 755 "$tools/$name"
}
fetch "linuxdeploy-$LINUXDEPLOY-$ARCH.AppImage" \
  "https://github.com/linuxdeploy/linuxdeploy/releases/download/$LINUXDEPLOY/linuxdeploy-$ARCH.AppImage" \
  "$linuxdeploy_sha"
fetch linuxdeploy-plugin-gtk.sh \
  "https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/$GTK_PLUGIN/linuxdeploy-plugin-gtk.sh" \
  "$gtk_plugin_sha"
fetch "appimagetool-$APPIMAGETOOL-$ARCH.AppImage" \
  "https://github.com/AppImage/appimagetool/releases/download/$APPIMAGETOOL/appimagetool-$ARCH.AppImage" \
  "$appimagetool_sha"
fetch "runtime-$RUNTIME-$ARCH" \
  "https://github.com/AppImage/type2-runtime/releases/download/$RUNTIME/runtime-$ARCH" \
  "$runtime_sha"
# No FUSE where this builds (containers, CI): the tools unpack themselves instead.
export APPIMAGE_EXTRACT_AND_RUN=1 ARCH

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
app="$scratch/AppDir"
lib="$app/usr/lib"

install -Dm755 "$BINARY" "$app/usr/bin/nimbra"
strip --strip-unneeded "$app/usr/bin/nimbra"
install -Dm644 "linux/$APP_ID.desktop" "$app/usr/share/applications/$APP_ID.desktop"
install -Dm644 "linux/$APP_ID.metainfo.xml" "$app/usr/share/metainfo/$APP_ID.metainfo.xml"
for icon in linux/icons/*/"$APP_ID.png"; do
  size="$(basename "$(dirname "$icon")")"
  install -Dm644 "$icon" "$app/usr/share/icons/hicolor/$size/apps/$APP_ID.png"
done

# WebKitGTK's helper processes and its injected bundle, where the library looks for them,
# and GIO's TLS module (remote images in mail).
webkit="/usr/lib/$TRIPLET/webkit2gtk-4.1"
mkdir -p "$app$webkit/injected-bundle" "$lib/$TRIPLET/gio/modules"
cp -a "$webkit/WebKitNetworkProcess" "$webkit/WebKitWebProcess" "$app$webkit/"
[ ! -e "$webkit/WebKitGPUProcess" ] || cp -a "$webkit/WebKitGPUProcess" "$app$webkit/"
cp -a "$webkit/injected-bundle/." "$app$webkit/injected-bundle/"
cp -a "/usr/lib/$TRIPLET/gio/modules/libgiognutls.so" "$lib/$TRIPLET/gio/modules/"
helpers=()
for file in "$app$webkit"/WebKit* "$app$webkit"/injected-bundle/*.so "$lib/$TRIPLET"/gio/modules/*.so; do
  helpers+=(--deploy-deps-only="$file")
done

cp "$tools/linuxdeploy-plugin-gtk.sh" "$scratch/"
PATH="$scratch:$PATH" DEPLOY_GTK_VERSION=3 "$tools/linuxdeploy-$LINUXDEPLOY-$ARCH.AppImage" \
  --appdir "$app" --plugin gtk "${helpers[@]}" \
  --executable "$app/usr/bin/nimbra" \
  --desktop-file "$app/usr/share/applications/$APP_ID.desktop" \
  --icon-file "$app/usr/share/icons/hicolor/256x256/apps/$APP_ID.png"

# Nimbra's own launcher, not the plugin's: it would leave its variables (an X11-only GTK,
# Adwaita) to every program Nimbra opens.
rm -rf "$app/apprun-hooks" "$app/AppRun.wrapped"
sed "s|@TRIPLET@|$TRIPLET|" linux/AppRun > "$app/AppRun"
chmod 755 "$app/AppRun"
# TLS from the system, so its trusted certificates are found wherever it keeps them.
rm -f "$lib"/libgnutls.so* "$lib"/libp11-kit.so* "$lib"/libnettle.so* "$lib"/libhogweed.so* \
  "$lib"/libtasn1.so*
# Libraries linuxdeploy expects every system to have but minimal ones (and some desktops)
# lack; safe to carry.
for name in libharfbuzz.so.0 libfribidi.so.0 libgpg-error.so.0 libcom_err.so.2; do
  cp -L "/usr/lib/$TRIPLET/$name" "$lib/$name"
  # shellcheck disable=SC2016 # $ORIGIN is for the loader, not the shell.
  patchelf --set-rpath '$ORIGIN' "$lib/$name"
done
rm -f "$app$webkit/MiniBrowser"
# The helpers' path, rewritten to the same length: /usr/lib/... -> ././/lib/...
sed -i "s|/usr/lib/$TRIPLET/webkit2gtk-4.1|././/lib/$TRIPLET/webkit2gtk-4.1|g" \
  "$lib/libwebkit2gtk-4.1.so.0"
LC_ALL=C grep -q "././/lib/$TRIPLET/webkit2gtk-4.1" "$lib/libwebkit2gtk-4.1.so.0" ||
  { echo "error: WebKitGTK's helper path was not rewritten" >&2; exit 1; }

mkdir -p "$DIST"
appimage="$DIST/nimbra-$VERSION-linux-$ARCH.AppImage"
"$tools/appimagetool-$APPIMAGETOOL-$ARCH.AppImage" --no-appstream --comp zstd \
  --runtime-file "$tools/runtime-$RUNTIME-$ARCH" "$app" "$appimage"
echo "$appimage"
