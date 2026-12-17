#!/usr/bin/env python3
"""The app icon and its alternates (Settings › Appearance › App Icon), and the pictures
made from them.

The icon is an Icon Composer document, assets/AppIcon.icon, with a Default (light) and a
Dark look. Each alternate is one too, assets/app-icons/<key>.icon, with one look in every
appearance. Their layers are designed in Figma (🎨 Brand · App icon: the two "App Icon ·
1024 (Icon Composer)" boards, and the Alternate app icons grid), each layer one frame,
with its colours in the artwork.

    scripts/app-icons.py                  # write icon.json and render the pictures
    scripts/app-icons.py --import <dir>   # first take the layers from a Figma export

An export is a folder per icon (default-light, default-dark and each alternate's key),
holding each layer frame as <layer>.svg (Figma's SVG export of the frame). Layers come out
at 1024 px whatever the frame's size, without Figma's shadows: Icon Composer draws the
glass, its shadow and its highlights itself. The rim glow is blurred, so it goes in as a
picture (needs rsvg-convert). The stars are loose dots in Figma, so stars.svg is kept.

Rendering needs Xcode's Icon Composer (ictool) and ImageMagick. It writes:
  assets/app-icons/<key>.png, nimbra.png, nimbra-dark.png   the Dock pictures (512 px, the
                                                            icon 412 px, the Dock's margin)
  assets/app-icon.png, app-icon-dark.png                    Settings › About (192 px)
  assets/windows/nimbra.ico                                 Windows (16 to 256 px)
  .github/assets/app-icon-512.png                           listings (512 px, a shadow)
Linux's are made by scripts/linux-icons.sh, from the same document.
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = ROOT / "assets/AppIcon.icon"
OUT = ROOT / "assets/app-icons"
ICTOOL = Path(
    "/Applications/Xcode.app/Contents/Applications/Icon Composer.app"
    "/Contents/Executables/ictool"
)
SIZE = 512
# The icon itself, centred in SIZE: the margin every Dock icon has (824 of 1024).
BODY = 412

# The default's backgrounds (top, bottom), as on its Figma boards.
DEFAULT_BG = {"light": ("#FDFCFA", "#E3DAF7"), "dark": ("#2C2559", "#35225A")}
# Each alternate's background (top, bottom), as in the Figma grid.
THEMES = {
    "daybreak": ("#FFF7EE", "#F9D6C3"),
    "borealis": ("#06202A", "#020709"),
    "ember": ("#22090A", "#080203"),
    "tide": ("#0A2246", "#020A16"),
    "graphite": ("#3A3A3F", "#121214"),
    "paper": ("#F7F4EE", "#ECE6DA"),
    "full-moon": ("#141A3D", "#05071A"),
    "synthwave": ("#1D0636", "#07010F"),
    "sakura": ("#FFF3F7", "#F8CFDF"),
    "spectrum": ("#17141F", "#060509"),
    "luxe": ("#121110", "#030303"),
}

# Layers top to bottom in each group; Icon Composer draws the first on top.
FLAP = ["flap"]
ECLIPSE = ["eclipse-rim", "eclipse-disc"]
LIGHT = ["rim-glow", "corona", "glow", "stars"]
GLASS = {"flap", "eclipse-rim"}


def srgb(hex_colour):
    r, g, b = (int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5))
    return f"srgb:{r:.5f},{g:.5f},{b:.5f},1.00000"


def gradient(top, bottom):
    return {"linear-gradient": [srgb(top), srgb(bottom)],
            "orientation": {"start": {"x": 0.5, "y": 0}, "stop": {"x": 0.5, "y": 1}}}


# Importing from Figma

SVG_NS = "http://www.w3.org/2000/svg"
ET.register_namespace("", SVG_NS)


def clean_svg(svg, layer, keep_filters):
    """A Figma layer as Icon Composer wants it: only the layer frame's own group (Figma's
    export can carry the canvas and the board around it), 1024 px, and no filters (the
    flap's shadows) unless asked."""
    root = ET.fromstring(svg)
    q = f"{{{SVG_NS}}}"
    group = next(e for e in root.iter(f"{q}g") if e.get("id") == layer)
    defs = root.find(f"{q}defs")
    out = ET.Element(f"{q}svg", {"width": "1024", "height": "1024",
                                 "viewBox": root.get("viewBox"), "fill": "none"})
    out.append(group)
    if defs is not None:
        out.append(defs)
    if not keep_filters:
        for parent in out.iter():
            for child in list(parent):
                if child.tag == f"{q}filter":
                    parent.remove(child)
            parent.attrib.pop("filter", None)
    for e in out.iter(f"{q}g"):
        e.attrib.pop("id", None)
    return ET.tostring(out, encoding="unicode") + "\n"


def take(src, dest_assets, rename=lambda name: name):
    """Copy every layer of one Figma icon folder into an .icon's Assets. The rim glow is
    blurred: Icon Composer gets it as a 1024 px picture, drawn by rsvg-convert."""
    for f in sorted(src.glob("*.svg")):
        name = rename(f.stem)
        if f.stem.startswith("rim-glow"):
            with tempfile.NamedTemporaryFile("w", suffix=".svg") as tmp:
                tmp.write(clean_svg(f.read_text(), f.stem, keep_filters=True))
                tmp.flush()
                subprocess.run(["rsvg-convert", "-w", "1024", "-h", "1024", "-o",
                                str(dest_assets / f"{name}.png"), tmp.name], check=True)
        else:
            (dest_assets / f"{name}.svg").write_text(clean_svg(f.read_text(), f.stem, False))


def import_figma(export):
    assets = BASE / "Assets"
    shutil.rmtree(assets, ignore_errors=True)
    assets.mkdir(parents=True)
    take(export / "default-light", assets)
    # The dark board's layers get "-dark" once (some are named that way in Figma already).
    take(export / "default-dark", assets, lambda n: n if n.endswith("-dark") else f"{n}-dark")
    # A layer that's the same in both looks is kept once.
    for dark in list(assets.glob("*-dark.*")):
        light = assets / dark.name.replace("-dark", "")
        if light.exists() and light.read_bytes() == dark.read_bytes():
            dark.unlink()
    for key in THEMES:
        doc_assets = OUT / f"{key}.icon/Assets"
        stars = doc_assets / "stars.svg"
        kept = stars.read_text() if stars.exists() else None
        shutil.rmtree(doc_assets, ignore_errors=True)
        doc_assets.mkdir(parents=True)
        take(export / key, doc_assets)
        # The stars are loose dots in Figma, not a layer frame: they're kept as they are.
        if kept:
            stars.write_text(kept)


# icon.json

def file_of(assets, layer):
    for ext in (".svg", ".png"):
        if (assets / f"{layer}{ext}").exists():
            return f"{layer}{ext}"
    return None


def group(name, layers):
    g = {"name": name, "layers": layers}
    if name == "Flap":
        g |= {"shadow": {"kind": "layer-color", "opacity": 0.5},
              "translucency": {"enabled": True, "value": 0.15},
              "specular-specializations": [{"value": True}]}
    elif name == "Eclipse":
        g |= {"shadow": {"kind": "none", "opacity": 0.5},
              "translucency": {"enabled": False, "value": 0.5},
              "specular-specializations": [{"value": True}]}
    else:
        g |= {"shadow": {"kind": "none", "opacity": 0.5},
              "translucency": {"enabled": False, "value": 0.5}}
    return g


def tinted(layer):
    """Clear and Tinted show only the mark: the flap and a ring (eclipse-ring, in place of
    the rim, which is a hairline without its glow), in white."""
    if layer == "flap":
        return {"fill-specializations": [
            {"appearance": "tinted", "value": {"solid": "extended-gray:1.00000,1.00000"}}]}
    return {"hidden-specializations": [{"appearance": "tinted", "value": True}]}


# The ring Clear and Tinted show: the rim's circle, RING px wide, ends rounded under the flap.
CENTRE, OUTER, RING, END_Y = (512, 527.19), 294.6, 26, 660


def ring_svg():
    from math import asin, cos, sin
    cx, cy = CENTRE
    mid, half = OUTER - RING / 2, RING / 2
    a = asin((END_Y - cy) / mid)  # below the horizontal, where each end sits

    def at(r, angle):
        return f"{cx + r * cos(angle):.2f} {cy + r * sin(angle):.2f}"

    left, right = 3.141592653589793 - a, a
    d = (f"M{at(OUTER, left)} A{OUTER} {OUTER} 0 1 1 {at(OUTER, right)} "
         f"A{half} {half} 0 0 1 {at(OUTER - RING, right)} "
         f"A{OUTER - RING:.2f} {OUTER - RING:.2f} 0 1 0 {at(OUTER - RING, left)} "
         f"A{half} {half} 0 0 1 {at(OUTER, left)}Z")
    return ('<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" '
            f'viewBox="0 0 1024 1024" fill="none"><path d="{d}" fill="#FFFFFF"/></svg>\n')


def ring_layer():
    return {"name": "eclipse-ring", "image-name": "eclipse-ring.svg", "glass": True,
            "hidden-specializations": [{"value": True}, {"appearance": "tinted", "value": False}],
            "fill-specializations": [
                {"appearance": "tinted", "value": {"solid": "extended-gray:0.90000,1.00000"}}]}


def default_document():
    """The default: each layer that differs in Dark has a -dark twin, shown only there."""
    assets = BASE / "Assets"
    groups = []
    for name, names in (("Flap", FLAP), ("Eclipse", ECLIPSE), ("Light", LIGHT)):
        layers = []
        for layer in names:
            light, dark = file_of(assets, layer), file_of(assets, f"{layer}-dark")
            if dark:
                layers.append({"name": f"{layer}-dark", "image-name": dark, "glass": layer in GLASS,
                               "hidden-specializations": [{"value": True},
                                                          {"appearance": "dark", "value": False},
                                                          {"appearance": "tinted", "value": True}]})
            if light:
                entry = {"name": layer, "image-name": light, "glass": layer in GLASS} | tinted(layer)
                if dark:
                    # Hidden in Dark, where its twin shows; Tinted keeps what tinted() says.
                    hidden = entry.get("hidden-specializations", [])
                    entry["hidden-specializations"] = [{"appearance": "dark", "value": True}] + hidden
                layers.append(entry)
        if name == "Eclipse":
            layers.insert(0, ring_layer())
        if layers:
            groups.append(group(name, layers))
    return {"fill-specializations": [{"value": gradient(*DEFAULT_BG["light"])},
                                     {"appearance": "dark", "value": gradient(*DEFAULT_BG["dark"])}],
            "groups": groups, "supported-platforms": {"squares": "shared"}}


def alternate_document(key):
    """An alternate: one look in every appearance (an alternate is the colours it shows)."""
    assets = OUT / f"{key}.icon/Assets"
    groups = []
    for name, names in (("Flap", FLAP), ("Eclipse", ECLIPSE), ("Light", LIGHT)):
        layers = [{"name": layer, "image-name": file_of(assets, layer), "glass": layer in GLASS}
                  for layer in names if file_of(assets, layer)]
        if layers:
            groups.append(group(name, layers))
    return {"fill-specializations": [{"value": gradient(*THEMES[key])}], "groups": groups,
            "supported-platforms": {"squares": "shared"}}


# Rendering

def ictool(doc, out, body, rendition="Default"):
    """Icon Composer's picture of `doc`, `body` px, edge to edge."""
    subprocess.run([str(ICTOOL), str(doc), "--export-image", "--output-file", str(out),
                    "--platform", "macOS", "--rendition", rendition,
                    "--width", str(body), "--height", str(body), "--scale", "1"],
                   check=True, stdout=subprocess.DEVNULL)


def render(doc, out, size, body, rendition="Default"):
    """`doc` at `body` px, centred in a `size` px transparent picture."""
    ictool(doc, out, body, rendition)
    subprocess.run(["magick", str(out), "-background", "none", "-gravity", "center",
                    "-extent", f"{size}x{size}", "-strip", f"PNG32:{out}"], check=True)


def render_extras(scratch):
    # Settings › About: the icon edge to edge, light and dark.
    render(BASE, ROOT / "assets/app-icon.png", 192, 192)
    render(BASE, ROOT / "assets/app-icon-dark.png", 192, 192, "Dark")
    # Windows: every size from one large picture, with a hair of margin like the old one.
    big = scratch / "windows.png"
    render(BASE, big, 256, 248)
    frames = []
    for s in (256, 128, 64, 48, 32, 24, 16):
        f = scratch / f"ico-{s}.png"
        subprocess.run(["magick", str(big), "-filter", "Lanczos", "-resize", f"{s}x{s}",
                        f"PNG32:{f}"], check=True)
        frames.append(str(f))
    subprocess.run(["magick", *frames, str(ROOT / "assets/windows/nimbra.ico")], check=True)
    # Listings: the dark icon on a soft shadow.
    listing = scratch / "listing.png"
    ictool(BASE, listing, 432, "Dark")
    subprocess.run(["magick", str(listing), "(", "+clone", "-background", "black",
                    "-shadow", "35x10+0+6", ")", "+swap", "-background", "none", "-layers",
                    "merge", "+repage", "-gravity", "center", "-extent", "512x512", "-strip",
                    f"PNG32:{ROOT / '.github/assets/app-icon-512.png'}"], check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--import", dest="export", type=Path,
                        help="a Figma export to take the layers from first")
    args = parser.parse_args()
    if not ICTOOL.exists():
        sys.exit(f"Icon Composer's ictool not found at {ICTOOL}")
    if args.export:
        import_figma(args.export)

    (BASE / "Assets/eclipse-ring.svg").write_text(ring_svg())
    (BASE / "icon.json").write_text(json.dumps(default_document(), indent=2) + "\n")
    for key in THEMES:
        doc = OUT / f"{key}.icon"
        (doc / "icon.json").write_text(json.dumps(alternate_document(key), indent=2) + "\n")

    render(BASE, OUT / "nimbra.png", SIZE, BODY)
    render(BASE, OUT / "nimbra-dark.png", SIZE, BODY, "Dark")
    for key in THEMES:
        render(OUT / f"{key}.icon", OUT / f"{key}.png", SIZE, BODY)
        print(f"{key}: {OUT / f'{key}.png'}")
    with tempfile.TemporaryDirectory() as scratch:
        render_extras(Path(scratch))


if __name__ == "__main__":
    main()
