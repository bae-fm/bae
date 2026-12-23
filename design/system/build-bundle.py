#!/usr/bin/env python3
"""Build components/bundle.js from components/src/*.js, and components/bundle.css from components/src/*.css.

The design system's format takes one classic script, components/bundle.js. Its
sources are in components/src/, one folder for what every platform shares and
one for each platform's components: shared/, mac/, android/, ios/ and gpui/,
the Windows and Linux app's. Each file is
named for its area (40-library.js), and the files are read area by area in
file-name order, an area's files in the order shared, mac, android, ios, gpui, as one
function that this script opens and closes. Each folder's 99-export.js registers that folder's components
on window.Bae, and a platform's folder registers only components named for the
platform (Mac..., Android..., Ios..., Gpui...). Line 1 of the result is the header the
format reads: the namespace and the components, in the order groups.json lists
them. groups.json is the design system's table of contents: its sections in
order (what every platform shares, then one per platform), each with its
groups, each with the components it holds directly and its subgroups, each
with theirs. Each preview's @dsCard section and group name its component's
section and group there. The drawings
from assets/Logos go in as data URIs with the size of each one's viewBox,
along with assets/Logos/forms.json, and each drawing of assets/Symbols goes in
as its viewBox and paths, so the bundle needs no files beside it.
The style sheet's parts are in the same folders, joined in the same order, which
is the order of the cascade: an area's rules come after every earlier area's,
and a platform's rules for an area after the shared ones.

Usage: build-bundle.py [components-dir]   (default: components beside this file)
"""
import base64
import json
import pathlib
import re
import sys
import xml.etree.ElementTree as ElementTree

SVG = "{http://www.w3.org/2000/svg}"


def fill(body, placeholder, value):
    """The sources with <value> as JSON in place of <placeholder>, which they hold once."""
    if body.count(placeholder) != 1:
        sys.exit(f"the sources must hold {placeholder} once")
    return body.replace(placeholder, json.dumps(value))


def symbol(path):
    """A drawing of assets/Symbols as a component draws it: its viewBox, and each
    path's d with its fill rule where it sets one. A file that holds anything
    else stops the build, so no component leaves out part of a drawing."""
    root = ElementTree.parse(path).getroot()
    if root.tag != SVG + "svg" or set(root.attrib) != {"viewBox"}:
        sys.exit(f"{path.name} must be an svg with a viewBox and no other attribute")
    paths = []
    for child in root:
        if child.tag != SVG + "path" or "d" not in child.attrib or not set(child.attrib) <= {"d", "fill-rule"} or len(child):
            sys.exit(f"{path.name} must hold only paths, each with a d and at most a fill-rule")
        drawn = {"d": child.get("d")}
        if "fill-rule" in child.attrib:
            drawn["fillRule"] = child.get("fill-rule")
        paths.append(drawn)
    if not paths:
        sys.exit(f"{path.name} holds no path")
    return {"viewBox": root.get("viewBox"), "paths": paths}


def box(path):
    """The width and height of a drawing's viewBox."""
    view = ElementTree.parse(path).getroot().get("viewBox")
    if view is None:
        sys.exit(f"{path.name} has no viewBox")
    return [float(n) for n in view.split()[2:]]


components = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else pathlib.Path(__file__).with_name("components")
FOLDERS = {"shared": None, "mac": "Mac", "android": "Android", "ios": "Ios", "gpui": "Gpui"}


def parts(suffix):
    """The source files that end in <suffix>, by file name, and for one name in FOLDERS' order."""
    stray = sorted(path.name for path in (components / "src").iterdir() if path.name not in FOLDERS)
    if stray:
        sys.exit(f"{components / 'src'} holds {', '.join(stray)}; each source goes in one of {', '.join(FOLDERS)}")
    folders = list(FOLDERS)
    found = [path for folder in FOLDERS for path in (components / "src" / folder).glob("*" + suffix)]
    return sorted(found, key=lambda path: (path.name, folders.index(path.parent.name)))


sources = parts(".js")
if not sources:
    sys.exit(f"no sources in {components / 'src'}")
for path in sources:
    prefix = FOLDERS[path.parent.name]
    if path.name == "99-export.js":
        for name in re.findall(r"(\w+): \1\b", path.read_text()):
            if prefix and not re.match(prefix + "[A-Z]", name):
                sys.exit(f"src/{path.parent.name}/99-export.js registers {name}, which is not named for {path.parent.name}")
            if not prefix and re.match("(" + "|".join(p for p in FOLDERS.values() if p) + ")[A-Z]", name):
                sys.exit(f"src/shared/99-export.js registers {name}, which belongs in its platform's folder")
body = "(function () {\n" + "".join(path.read_text() for path in sources) + "})();\n"
logos = components.parent / "assets" / "Logos"
artwork = components.parent / "assets" / "Artwork"
pictures = {}
for title in json.loads((artwork / "titles.json").read_text()):
    jpg = (artwork / (title + ".jpg")).read_bytes()
    pictures[title] = "data:image/jpeg;base64," + base64.b64encode(jpg).decode()
body = fill(body, "/* board artwork */ {}", pictures)
symbols = components.parent / "assets" / "Symbols"
body = fill(body, "/* assets/Symbols */ {}", {path.stem: symbol(path) for path in sorted(symbols.glob("*.svg"))})
body = re.sub(r"@@([\w.-]+)@@", lambda m: base64.b64encode((logos / m.group(1)).read_bytes()).decode(), body)
body = fill(body, "/* the size of each drawing in assets/Logos */ {}", {path.name: box(path) for path in sorted(logos.glob("*.svg"))})
body = fill(body, "/* assets/Logos/forms.json */ {}", json.loads((logos / "forms.json").read_text()))
names = [name for path in sources if path.name == "99-export.js" for name in re.findall(r"(\w+): \1\b", path.read_text())]
if not names:
    sys.exit("no 99-export.js names a component")


groups_file = components.parent / "groups.json"
order = {}
for section in json.loads(groups_file.read_text()):
    for group in section["groups"]:
        for listed in [group.get("components", [])] + [sub["components"] for sub in group.get("subgroups", [])]:
            for name in listed:
                order[name] = (len(order), section["name"], group["name"])
for name in names:
    if name not in order:
        sys.exit(f"{groups_file.name} lists no group for the component {name}")
    first = (components / name / "preview.html").read_text().split("\n", 1)[0]
    found = re.search(r'section="([^"]+)" group="([^"]+)"', first)
    _, section, group = order[name]
    if not found or found.groups() != (section, group):
        sys.exit(f'the first line of {name}/preview.html must give section="{section}" group="{group}", its section and group in {groups_file.name}')
names.sort(key=lambda name: order[name][0])
header = {"format": 4, "namespace": "Bae", "components": [{"name": name} for name in names]}
styles = parts(".css")
if not styles:
    sys.exit(f"no style sheets in {components / 'src'}")
stylesheet = "".join(path.read_text() for path in styles)
fonts = components.parent / "assets" / "Fonts"
for placeholder, file in [
    ("/* Droid Sans Mono URL */", "DroidSansMono.ttf"),
    ("/* Inter URL */", "InterVariable.ttf"),
    ("/* Inter Italic URL */", "InterVariable-Italic.ttf"),
]:
    font_url = "data:font/ttf;base64," + base64.b64encode((fonts / file).read_bytes()).decode("ascii")
    stylesheet = fill(stylesheet, placeholder, font_url)

(components / "bundle.js").write_text("/* @ds-bundle: " + json.dumps(header, separators=(",", ":")) + " */\n" + body)
print(f"bundle.js: {len(sources)} sources, {len(names)} components")
(components / "bundle.css").write_text(stylesheet)
print(f"bundle.css: {len(styles)} parts")
