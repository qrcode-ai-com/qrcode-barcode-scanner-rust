#!/usr/bin/env python3
"""Write or check the parts the two demo pages share.

  build-demos.py            write them
  build-demos.py --check    exit 1 when a file is not what this program writes
  build-demos.py --crops   cut the pictures of the formats section again (needs ImageMagick)

examples/web-vite is a folder a hosted editor imports alone, and the CodePen demo is three files
without a build step. Both show the same page, so one source feeds both. The site has it in several
languages, whose texts are in examples/web-vite/texts: what is written here in its index.html is the
place of a text, {{pictures.parcel.alt}}, and the CodePen demo gets the English texts.

  docs/assets/scenes            the pictures and scenes.json, which says what each one is
    -> examples/web-vite/public/scenes/DATE, a copy, and that folder in the addresses of both pages
    -> the gallery of examples/web-vite/index.html, with the hue each picture gives the page
    -> what each picture holds, with the exact text of its codes
    -> its formats section: one code of the pictures per family, with the text it holds
    -> examples/web-vite/pictures.json: the addresses, the hue and the codes of each picture, which
       index.html names as {{photos.parcel.small}}
  docs/assets/scenes/fr         the pictures that exist in French, and so on for each language
    -> examples/web-vite/public/scenes/fr, a copy, and `fr` in pictures.json. The page in French
       shows them in place of the English ones. A language without a folder shows the English ones,
       and nothing else changes on the day it gets one but the description of each picture
  docs/assets/readme/objects    the picture without a code, the last of the gallery
    -> the same folder and the same gallery, under the name coffee
  docs/assets/brand/mark-*.png  the logos of the languages
    -> examples/web-vite/public/marks, a copy
  distribution/publisher/assets/film-web-small.webp
                                the picture of the film about a web page
    -> examples/web-vite/public/film.webp, a copy
  docs/readme/README.fr.md      the front page of the repository in French, and so on for each language
    -> examples/web-vite/front-pages.json and examples/streamlit/front-pages.json: the address of that
       page, of its formats, its questions and its command line, each by its own heading, and of the
       guide in that language when the front page names one. Both demos lead there
  examples/web-vite             the shared page
    -> examples/codepen/style.css: src/style.css
    -> examples/codepen/script.js: src/outlines.js, src/colour.js, src/page.js and the English texts
       they say, joined to the loader of examples/codepen/src/engine.js
    -> examples/codepen/index.html: the header and the scanner between the two `shared` comments

The site of examples/web-vite serves the pictures to the CodePen demo too, and a Pen keeps the
addresses it was saved with. So a folder of SCENE_SETS stays and its files never change: other
pictures go in a new folder.

Run examples/codepen/build-prefill.py after it. Stdlib only.
"""
import argparse
import base64
import hashlib
import html
import json
import math
import pathlib
import re
import subprocess
import sys
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = ROOT / "examples/web-vite"
PEN = ROOT / "examples/codepen"
STREAMLIT = ROOT / "examples/streamlit"
READMES = ROOT / "docs/readme"
REPOSITORY = "https://github.com/qrcode-ai-com/qrcode-barcode-scanner-rust"
SCENES = ROOT / "docs/assets/scenes"
PUBLISHED = "https://qrcode-ai-com.github.io/qrcode-barcode-scanner-rust/scenes/"
# Each folder of pictures the site serves, with the SHA-256 of its files together (set_digest). The
# last one holds the pictures of docs/assets/scenes and the one without a code; both pages show it.
SCENE_SETS = {
    "2026-12-22": "501aedf4aae63d3ea210386db3611f9c4a2c6005adfb4f905169578796d0c6ad",
}
*FROZEN, CURRENT = SCENE_SETS
MARKS = ("mark-lang-go", "mark-lang-nodejs", "mark-lang-php", "mark-lang-python", "mark-lang-rust", "mark-terminal")

# One family of formats per row: its key in the texts, and the code that shows it as
# (picture, format in the report, crop as WIDTHxHEIGHT+X+Y).
FAMILIES = (
    ("qr", ("parcel", "qr_code", "480x360+610+225")),
    ("matrix", ("skincare", "data_matrix", "320x240+168+636")),
    ("retail", ("drink", "ean13", "500x375+760+380")),
    ("other", ("parcel", "code128", "620x465+250+420")),
)
CROP = (640, 480)
# The last picture of the gallery holds no code, so that a visitor sees that answer too. It is not one
# of docs/assets/scenes, where every picture holds one.
OBJECTS = ROOT / "docs/assets/readme/objects"
WITHOUT_CODE = {"name": "coffee", "dominant_color": "#c96a24",
                "source": "coffee-without-code", "codes": [],
                "alt": "A flat white and a croissant on a sunny cafe table, with no code in the picture."}


def oklch(colour):
    """The hue and the chroma of a #rrggbb colour, as the CSS oklch() function counts them."""
    parts = [int(colour[at:at + 2], 16) / 255 for at in (1, 3, 5)]
    r, g, b = (part / 12.92 if part <= 0.04045 else ((part + 0.055) / 1.055) ** 2.4 for part in parts)
    l = math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    x = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s
    y = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    return round(math.degrees(math.atan2(y, x)) % 360), round(min(0.2, math.hypot(x, y)), 3)


def set_digest(files):
    """One SHA-256 for a folder of pictures: {name: bytes}, as sha256sum lists them."""
    listed = "".join(f"{hashlib.sha256(files[name]).hexdigest()}  {name}\n" for name in sorted(files))
    return hashlib.sha256(listed.encode()).hexdigest()


def frozen_problems():
    """What is wrong with the folders published before the current one."""
    problems = []
    for name in FROZEN:
        folder = SITE / "public/scenes" / name
        if set_digest({path.name: path.read_bytes() for path in folder.glob("*")}) != SCENE_SETS[name]:
            problems.append(f"{folder.relative_to(ROOT)} is not what was published: restore it, a saved Pen still asks for it")
    return problems


def dated(text, where):
    """text with the current folder in each address of a picture."""
    text, count = re.subn(r"\bscenes/\d{4}-\d{2}-\d{2}/", f"scenes/{CURRENT}/", text)
    if count == 0:
        raise SystemExit(f"{where} must name its pictures as scenes/{CURRENT}/")
    return text


def anchor(title):
    """The anchor GitHub gives a heading: lower case, a hyphen for each space, no punctuation. The signs
    that a letter carries stay, as in हिन्दी and தமிழ், and so do the two joiners between letters."""
    kept = (one for one in title.lower() if one in " -_\u200c\u200d" or unicodedata.category(one)[0] in "LMN")
    return "".join(kept).replace(" ", "-")


def parts_of(readme, where):
    """The headings of a front page that the demos lead to, each known by what stands under it, in any
    language: the table of the formats, the question about PDF files and the install command."""
    text = re.sub(r"^```.*?^```", lambda fence: fence.group().replace("#", ""), readme, flags=re.M | re.S)
    found = {}
    for key, level, sign in (("supported", "##", r"^\|.*MaxiCode.*\|$"), ("questions", "##", "pdftoppm"),
                             ("command_line", "###", "brew install")):
        titled = [part.split("\n", 1) for part in re.split(rf"^{level} ", text, flags=re.M)[1:]]
        named = [title for title, *body in titled if re.search(sign, re.split(r"^#+ ", "".join(body), maxsplit=1, flags=re.M)[0], re.M)]
        if not named:
            raise SystemExit(f"{where} has no section about its {key}")
        found[key] = anchor(named[0])
    return found


def front_pages():
    """By language: the addresses of its front page of the repository, of the parts of that page and of the
    guide in that language, for the languages of the two demos. A language without a front page has none
    of them, and its pages lead to the English ones."""
    english = parts_of((ROOT / "README.md").read_text(encoding="utf-8"), "README.md")
    for key, address in json.loads((SITE / "addresses.json").read_text(encoding="utf-8")).items():
        if key in english and address != f"{REPOSITORY}#{english[key]}":
            raise SystemExit(f"examples/web-vite/addresses.json must lead {key} to {REPOSITORY}#{english[key]}, the heading of README.md")
    pages = {}
    for tag in sorted({path.stem for folder in (SITE, STREAMLIT) for path in (folder / "texts").glob("*.json")} - {"en"}):
        source = READMES / f"README.{tag}.md"
        if not source.is_file():
            continue
        readme = source.read_text(encoding="utf-8")
        page = f"{REPOSITORY}/blob/main/{source.relative_to(ROOT)}"
        pages[tag] = {"repository": page, **{key: f"{page}#{name}" for key, name in parts_of(readme, source.relative_to(ROOT)).items()}}
        guide = re.search(rf"https://qrcode-ai-com\.gitbook\.io/qrcode-barcode-scanner/languages/{tag.lower()}\b(?!-)", readme)
        if guide:
            pages[tag]["guide"] = guide.group()
    return pages


def scenes_of(folder):
    data = json.loads((folder / "scenes.json").read_text(encoding="utf-8"))
    scenes = data["scenes"] if isinstance(data, dict) else data
    for scene in scenes:
        scene["hue"], scene["chroma"] = oklch(scene["dominant_color"])
    # The picture the acceptance driver's two values are on is the one the page opens with.
    return sorted(scenes, key=lambda scene: scene["name"] != "parcel")


def folders_of_languages():
    """The folder of each language of the site but English, by its tag."""
    named = [json.loads(path.read_text(encoding="utf-8"))["language"] for path in sorted((SITE / "texts").glob("*.json"))]
    return {one["tag"]: one["folder"] for one in named if one["folder"]}


def translated(folder, scenes):
    """The pictures whose words are in the language of folder, none for a language that shows the English
    ones. Each holds the same formats as its English one, in the same order, so that one page can show both."""
    source = SCENES / folder
    if not source.is_dir():
        return []
    english = {scene["name"]: [code["symbology"] for code in scene["codes"]] for scene in scenes}
    found = scenes_of(source)
    for scene in found:
        if scene["name"] not in english or [code["symbology"] for code in scene["codes"]] != english[scene["name"]]:
            raise SystemExit(f"{source.relative_to(ROOT)}: {scene['name']} must hold the formats of the English picture, in their order")
        for role in ("image", "thumbnail"):
            if hashlib.sha256((source / scene[role]["file"]).read_bytes()).hexdigest() != scene[role]["sha256"]:
                raise SystemExit(f"{source.relative_to(ROOT)}/{scene[role]['file']} is not the file its scenes.json describes")
    return found


def photos(scenes, folder, found):
    """What the page says of each picture: its addresses, how it is known, its hue and its codes. A code
    of the formats section also has the picture that is cut around it."""
    said = {}
    for scene in scenes:
        name = scene["name"]
        said[name] = {"large": f"/scenes/{folder}/{name}.jpg", "small": f"/scenes/{folder}/{name}-thumb.webp",
                      "sha256": scene["image"]["sha256"], "hue": scene["hue"], "chroma": scene["chroma"],
                      "codes": [code["text"] for code in scene["codes"]]}
        cut = {shown[1]: f"/found/{found}{crop_name(shown)}" for _, shown in FAMILIES if shown[0] == name}
        if cut:
            said[name]["cut"] = cut
        host = next((re.match(r"https?://([^/]+)", code["text"]) for code in scene["codes"] if code["text"].startswith("http")), None)
        if host:
            said[name]["host"] = host.group(1)
    return said


def without_code():
    """The picture that holds no code, as scenes_of gives the others, and its two files."""
    scene = dict(WITHOUT_CODE)
    files = {f"{scene['name']}.jpg": (OBJECTS / f"{scene['source']}.jpg").read_bytes(),
             f"{scene['name']}-thumb.webp": (OBJECTS / f"{scene['source']}-thumb.webp").read_bytes()}
    scene["image"] = {"sha256": hashlib.sha256(files[f"{scene['name']}.jpg"]).hexdigest()}
    scene["hue"], scene["chroma"] = oklch(scene["dominant_color"])
    return scene, files


def gallery(scenes):
    rows = []
    for scene in scenes:
        name = scene["name"]
        rows.append(
            f'      <button type="button" class="picture" data-picture="{name}" data-name="{{{{pictures.{name}.name}}}}"\n'
            f'        data-hue="{{{{photos.{name}.hue}}}}" data-chroma="{{{{photos.{name}.chroma}}}}" data-alt="{{{{pictures.{name}.alt}}}}"\n'
            f'        data-sha256="{{{{photos.{name}.sha256}}}}" aria-pressed="false">\n'
            f'        <img src="{{{{photos.{name}.small}}}}" alt="" width="480" height="320" decoding="async"><span>{{{{pictures.{name}.label}}}}</span></button>')
    return "\n".join(rows)


def samples(scenes):
    """What each picture holds: what it shows, then the format and the exact text of each code."""
    rows = []
    for scene in scenes:
        name = scene["name"]
        held = "".join(f'<li><span>{{{{script.formats.{code["symbology"]}}}}}</span> <code>{{{{photos.{name}.codes.{at}}}}}</code></li>'
                       for at, code in enumerate(scene["codes"])) or "<li><span>{{script.none}}</span></li>"
        rows.append(
            f'      <li><button type="button" class="again" data-scan-picture="{name}" aria-label="{{{{script.next.scan name=pictures.{name}.name}}}}">'
            f'<img src="{{{{photos.{name}.small}}}}" alt="" width="480" height="320" loading="lazy"></button>\n'
            f'        <div><h3>{{{{pictures.{name}.label}}}}</h3><p>{{{{pictures.{name}.about}}}}</p>'
            f'<ul>{held}</ul></div></li>')
    return "\n".join(rows)


def crop_name(shown):
    return f"{shown[0]}-{shown[1].replace('_', '-')}.webp"


def families(scenes):
    """The formats section. The text under each picture is the one scenes.json says the code holds."""
    held = {(scene["name"], code["symbology"]): at for scene in scenes for at, code in enumerate(scene["codes"])}
    rows = []
    for family, shown in FAMILIES:
        scene, symbology, _ = shown
        rows.append(
            f'      <li>\n        <figure data-scene="{scene}" data-symbology="{symbology}">'
            f'<img src="{{{{photos.{scene}.cut.{symbology}}}}}" alt="{{{{families.{family}.alt}}}}" width="{CROP[0]}" height="{CROP[1]}" loading="lazy">\n'
            f'          <figcaption>{{{{script.formats.{symbology}}}}} <code>{{{{photos.{scene}.codes.{held[scene, symbology]}}}}}</code></figcaption></figure>\n'
            f'        <h3>{{{{families.{family}.name}}}}</h3><p>{{{{families.{family}.formats}}}}</p></li>')
    return "\n".join(rows)


def followed(shown, english, scene):
    """The crop of a photograph made for a country: its code stands elsewhere, at another size, and is seen
    as in the English crop, as large and as far from the edges, inside the photograph."""
    def box(one):
        points = next(code for code in one["codes"] if code["symbology"] == shown[1])["geometry"]["points"]
        xs, ys = [point["x"] for point in points], [point["y"] for point in points]
        return min(xs), min(ys), max(xs) - min(xs)
    (x, y, wide), (new_x, new_y, new_wide) = box(english), box(scene)
    width, height, left, top = map(int, re.findall(r"\d+", shown[2]))
    larger = min(new_wide / wide, scene["image"]["width"] / width, scene["image"]["height"] / height)
    width, height = round(width * larger), round(height * larger)
    left = min(max(0, round(new_x - (x - left) * larger)), scene["image"]["width"] - width)
    top = min(max(0, round(new_y - (y - top) * larger)), scene["image"]["height"] - height)
    return f"{width}x{height}+{left}+{top}"


def cut_crops(folder, target_folder, english, own=None):
    """Cut the pictures of the formats section from a folder; own holds the scenes of a language, by name."""
    for *_, shown in FAMILIES:
        if own is not None and shown[0] not in own:
            continue
        crop = shown[2] if own is None else followed(shown, english[shown[0]], own[shown[0]])
        target = target_folder / crop_name(shown)
        target.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["magick", str(folder / f"{shown[0]}.jpg"), "-crop", crop, "+repage",
                        "-resize", f"{CROP[0]}x{CROP[1]}!", "-strip", "-quality", "82", str(target)], check=True)
        print(f"cut   {target.relative_to(ROOT)}")


def between(text, name, content, where):
    """text with what stands between the two comments called name replaced by content."""
    pattern = re.compile(rf"(<!-- {name} -->).*?([ \t]*<!-- /{name} -->)", re.S)
    if len(pattern.findall(text)) != 1:
        raise SystemExit(f"{where} must hold one pair of {name} comments")
    return pattern.sub(lambda found: f"{found.group(1)}\n{content}\n{found.group(2)}", text)


def site_page(scenes):
    text = (SITE / "index.html").read_text(encoding="utf-8")
    first = scenes[0]["name"]
    every = [*scenes, without_code()[0]]
    text = between(text, "first-picture",
                   f'        <img id="preview-image" src="{{{{photos.{first}.large}}}}" width="1500" height="1000" '
                   f'fetchpriority="high" alt="{{{{pictures.{first}.alt}}}}">', "examples/web-vite/index.html")
    text = between(text, "gallery", gallery(every), "examples/web-vite/index.html")
    text = between(text, "samples", samples(every), "examples/web-vite/index.html")
    return between(text, "families", families(scenes), "examples/web-vite/index.html")


def style_sheet(scenes):
    """The style sheet, with the colour of the first picture as the one the page opens with."""
    text = (SITE / "src/style.css").read_text(encoding="utf-8")
    text, count = re.subn(r"--hue: [\d.]+; --chroma: [\d.]+;", f"--hue: {scenes[0]['hue']}; --chroma: {scenes[0]['chroma']};", text)
    if count != 1:
        raise SystemExit("examples/web-vite/src/style.css must set --hue and --chroma once")
    return text


def described(tag, scenes):
    """The texts of the page in one language. The description of each picture is the one of its scenes.json."""
    texts = json.loads((SITE / f"texts/{tag}.json").read_text(encoding="utf-8"))
    for scene in scenes:
        if texts["pictures"].get(scene["name"], {}).get("alt") != scene["alt"]:
            raise SystemExit(f"examples/web-vite/texts/{tag}.json must describe the {scene['name']} picture as its source does: {scene['alt']}")
    return texts


def in_english(text, texts, pictures):
    """The part of the page that the Pen shares, with its English texts and pictures, as
    examples/web-vite/pages.js fills it in: [label](key) is a link of the texts or of addresses.json."""
    links = {**json.loads((SITE / "addresses.json").read_text(encoding="utf-8")), **texts["links"]}

    def said(found):
        value = {**texts, "photos": pictures}
        for key in found.group(1).split("."):
            value = value[int(key)] if isinstance(value, list) else value[key]
        return re.sub(r"\[([^\]]+)\]\((\w+)\)", lambda link: f'<a href="{links[link.group(2)]}" rel="noopener" target="_blank">{link.group(1)}</a>',
                      html.escape(str(value), quote=False).replace('"', "&quot;"))

    text = re.sub(r"\{\{([\w.]+)\}\}", said, text)
    if "{{" in text:
        raise SystemExit("the shared part of examples/web-vite/index.html holds a block that only pages.js can write")
    return text


def pen_page(site, texts, pictures):
    """The Pen's page: its own text around the shared header and scanner, in English. A Pen has no
    folder for pictures, so script.js gives each one its address, and the logo travels in the page."""
    shared = re.search(r"<!-- shared:.*?-->\n(.*?)<!-- /shared -->", site, re.S).group(1)
    # The Pen has no page in another language to lead to.
    shared = re.sub(r"[ \t]*<!-- languages -->.*?<!-- /languages -->\n", "", shared, flags=re.S)
    shared = in_english(shared, texts, pictures)
    logo = base64.b64encode((SITE / "public/logo.png").read_bytes()).decode("ascii")
    shared = shared.replace('src="/logo.png"', f'src="data:image/png;base64,{logo}"')
    shared = re.sub(r'<img (id="preview-image" )?src="/scenes/[^"]+"', lambda found: f'<img {found.group(1) or ""}crossorigin="anonymous"', shared)
    shared = re.sub(r"[ \t]*<!-- /?(gallery|first-picture) -->\n?", "", shared).rstrip("\n")
    return between((PEN / "index.html").read_text(encoding="utf-8"), "shared", shared, "examples/codepen/index.html")


def pen_script(engine, texts):
    """One classic script: the loader, then the modules of the shared page without their import and
    export words, each as it is in examples/web-vite/src, and the English texts they say."""
    parts = []
    for name in ("outlines.js", "colour.js", "page.js"):
        code = (SITE / "src" / name).read_text(encoding="utf-8")
        code = re.sub(r"^import .*?;\n", "", code, flags=re.M)
        parts.append(re.sub(r"^export ", "", code, flags=re.M).strip("\n"))
    names = [re.findall(r"^(?:const|let|function|async function) (\w+)", part, re.M) for part in parts + [engine]]
    twice = {name for at, some in enumerate(names) for name in some if any(name in other for other in names[at + 1:])}
    # The three modules repeat the SVG address; one constant is enough in one script.
    if twice != {"SVG"}:
        raise SystemExit(f"two parts of the Pen's script declare the same names: {sorted(twice)}")
    parts[1:] = [part.replace("const SVG = 'http://www.w3.org/2000/svg';\n\n", "") for part in parts[1:]]
    if engine.count("// shared page") != 1:
        raise SystemExit("examples/codepen/src/engine.js must hold the place of the shared page once")
    said = json.dumps(texts["script"], ensure_ascii=False, indent=2)
    parts.append(f"// What the page says: `script` in examples/web-vite/texts/en.json.\nconst WORDS = {said};")
    return engine.replace("// shared page", "\n\n".join(parts))


def outputs():
    scenes = scenes_of(SCENES)
    texts = described("en", [*scenes, without_code()[0]])
    pictures = {name: (SCENES / name).read_bytes() for scene in scenes
                for name in (f"{scene['name']}.jpg", f"{scene['name']}-thumb.webp")}
    pictures.update(without_code()[1])
    if set_digest(pictures) != SCENE_SETS[CURRENT]:
        raise SystemExit(f"The pictures of {SCENES.relative_to(ROOT)} and the one without a code are not those of scenes/{CURRENT}. Once that folder is "
                         f"published it never changes: add a line to SCENE_SETS, today's date and {set_digest(pictures)}")
    files = {SITE / "public/scenes" / CURRENT / name: content for name, content in pictures.items()}
    for mark in MARKS:
        for theme in ("light", "dark"):
            files[SITE / f"public/marks/{mark}-{theme}.png"] = (ROOT / f"docs/assets/brand/{mark}-{theme}.png").read_bytes()
    files[SITE / "public/film.webp"] = (ROOT / "distribution/publisher/assets/film-web-small.webp").read_bytes()
    shown = {"en": photos([*scenes, without_code()[0]], CURRENT, "")}
    for tag, folder in folders_of_languages().items():
        own = translated(folder, scenes)
        if not own:
            continue
        described(tag, own)
        shown[tag] = photos(own, folder, f"{folder}/")
        files.update({SITE / "public/scenes" / folder / scene[role]["file"]: (SCENES / folder / scene[role]["file"]).read_bytes()
                      for scene in own for role in ("image", "thumbnail")})
    files[SITE / "pictures.json"] = (json.dumps(shown, ensure_ascii=False, indent=1) + "\n").encode("utf-8")
    files[SITE / "front-pages.json"] = files[STREAMLIT / "front-pages.json"] = (
        json.dumps(front_pages(), ensure_ascii=False, indent=1) + "\n").encode("utf-8")
    missing = [path for one in shown.values() for scene in one.values() for path in scene.get("cut", {}).values()
               if not (SITE / f"public{path}").exists()]
    if missing:
        raise SystemExit(f"examples/web-vite/public has no {missing[0]}: run python3 examples/build-demos.py --crops")
    site = site_page(scenes)
    files[SITE / "index.html"] = site.encode("utf-8")
    files[SITE / "src/style.css"] = files[PEN / "style.css"] = style_sheet(scenes).encode("utf-8")
    engine = dated((PEN / "src/engine.js").read_text(encoding="utf-8"), "examples/codepen/src/engine.js")
    if f"'{PUBLISHED}{CURRENT}/'" not in engine:
        raise SystemExit(f"examples/codepen/src/engine.js must take its pictures from {PUBLISHED}")
    files[PEN / "src/engine.js"] = engine.encode("utf-8")
    files[PEN / "script.js"] = pen_script(engine, texts).encode("utf-8")
    files[PEN / "index.html"] = pen_page(site, texts, shown["en"]).encode("utf-8")
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--crops", action="store_true")
    args = parser.parse_args()
    if args.crops:
        english = {scene["name"]: scene for scene in scenes_of(SCENES)}
        cut_crops(SCENES, SITE / "public/found", english)
        for folder in folders_of_languages().values():
            if not (SCENES / folder).is_dir():
                continue
            own = {scene["name"]: scene for scene in scenes_of(SCENES / folder)}
            cut_crops(SCENES / folder, SITE / "public/found" / folder, english, own)
    files = outputs()
    frozen = frozen_problems()
    stale = [path for path, content in files.items() if not path.exists() or path.read_bytes() != content]
    extra = [path for folder in ("scenes", "marks") for path in sorted((SITE / "public" / folder).rglob("*"))
             if path.is_file() and path not in files and path.parent.name not in FROZEN]
    for problem in frozen:
        print(problem, file=sys.stderr)
    if args.check:
        for path in stale:
            print(f"{path.relative_to(ROOT)} is stale: run python3 examples/build-demos.py", file=sys.stderr)
        for path in extra:
            print(f"{path.relative_to(ROOT)} has no source: remove it", file=sys.stderr)
        if not stale and not extra and not frozen:
            print(f"ok    {len(files)} files of the two demo pages match their source")
        return 1 if stale or extra or frozen else 0
    for path in stale:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(files[path])
        print(f"wrote {path.relative_to(ROOT)}")
    for path in extra:
        path.unlink()
        print(f"removed {path.relative_to(ROOT)}")
    return 1 if frozen else 0


if __name__ == "__main__":
    sys.exit(main())
