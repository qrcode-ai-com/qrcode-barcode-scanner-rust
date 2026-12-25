#!/usr/bin/env python3
"""Draw "before and after" pictures of a code that does not scan, from the photographs of a language.

  build.py LANGUAGE... --qrscan PROGRAM   draw the four pictures of each language
  build.py --all --qrscan PROGRAM         draw them for every folder that holds pictures already
  build.py --check                        exit 1 when a picture is older than its photograph (stdlib only)

Each picture holds one photograph of docs/assets/scenes/<language> twice. The first half has one
fault, the second has none:

  moved.webp        the hand moved while the photograph was taken
  far.webp          the photograph was taken from too far away: the sign of a museum room, or the
                    market table in a language that has no museum
  reflection.webp   a lamp shines on one of the three large squares of the QR code
  covered.webp      a tape hides one of these squares; the barcode of the label is untouched

The scanner judges the published bytes: a fault grows until the first half gives no QR code, and
the second half has to give its text. results.json keeps what it read, with the digest of each
photograph. The cross and the check mark have no words, so that a picture needs no translation.
Needs Pillow to draw.
"""
import argparse
import hashlib
import io
import json
import math
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
SCENES = HERE.parent / "scenes"
FAULTS = {"moved": "concert", "far": "museum", "reflection": "cafe", "covered": "parcel"}
INSTEAD = {"far": "market"}  # in a language without the first photograph
HALF, HEIGHT, GAP = 598, 480, 4
HEAVIEST = 70_000
MIRRORED = {"ar", "he"}  # read from right to left: the first half is on the right
OUTLINE = [(0.0, (104, 28, 214)), (0.5, (47, 107, 255)), (1.0, (31, 181, 168))]
WRONG, RIGHT = (222, 20, 64), (8, 128, 112)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def recipe():
    """What the pictures are made with: this program. A change in it makes every picture old."""
    return digest(pathlib.Path(__file__).read_bytes())


def photographs(language):
    """The folder of the photographs of a language. The English ones are the first set, beside the others."""
    return SCENES if language == "en" else SCENES / language


def scene_of(language, fault):
    scenes = json.loads((photographs(language) / "scenes.json").read_text())["scenes"]
    scenes = {scene["name"]: scene for scene in scenes}
    return scenes.get(FAULTS[fault]) or scenes[INSTEAD[fault]]


def corners(scene):
    """The four corners of the QR code: top left, top right, bottom right, bottom left."""
    code = next(code for code in scene["codes"] if code["symbology"] == "qr_code")
    return [(point["x"], point["y"]) for point in code["geometry"]["points"]]


def side(quad):
    return sum(math.dist(quad[at], quad[(at + 1) % 4]) for at in range(4)) / 4


def window(scene, quad, full):
    """The part of the photograph to show: the QR code with its surroundings, in the shape of a half."""
    points = list(quad)
    if scene["name"] == "parcel":  # the barcode of the label belongs to the picture
        bars = next(code for code in scene["codes"] if code["symbology"] == "code128")
        points += [(point["x"], point["y"]) for point in bars["geometry"]["points"]]
    left, right = min(x for x, _ in points), max(x for x, _ in points)
    top, bottom = min(y for _, y in points), max(y for _, y in points)
    margin = side(quad) * {"parcel": 0.36, "cafe": 0.62, "market": 0.7}.get(scene["name"], 0.5)
    height = max(bottom - top + 2 * margin, (right - left + 2 * margin) * HEIGHT / HALF)
    height = min(height, full[1], full[0] * HEIGHT / HALF)
    width = height * HALF / HEIGHT
    x = min(max((left + right - width) / 2, 0), full[0] - width)
    y = min(max((top + bottom - height) / 2 - side(quad) * (0.12 if scene["name"] == "cafe" else 0), 0), full[1] - height)
    return x, y, width, height


def moved(picture, quad, strength):
    """Every pixel spread along a short line, as a hand that moves does."""
    from PIL import Image, ImageChops
    length, angle = strength * side(quad) / 29, math.radians(24)
    steps = max(3, round(length * 1.5))
    total = picture.convert("RGB")
    for step in range(1, steps):
        at = (step / (steps - 1) - 0.5) * length
        copy = picture.transform(picture.size, Image.AFFINE, (1, 0, at * math.cos(angle), 0, 1, at * math.sin(angle)),
                                 Image.BICUBIC)
        total = Image.blend(total, copy, 1 / (step + 1))
    return total


def far(picture, quad, strength):
    """The few pixels that a phone gives a small code, enlarged again."""
    from PIL import Image
    scale = 1 / (strength * side(quad) / 29)
    small = picture.resize((max(1, round(picture.width * scale)), max(1, round(picture.height * scale))), Image.LANCZOS)
    return small.resize(picture.size, Image.BICUBIC)


def reflection(picture, quad, strength):
    """A white spot on the square at the top right, and its halo."""
    from PIL import Image, ImageDraw, ImageFilter
    (x1, y1), (x2, y2) = quad[1], quad[3]
    x, y = x1 + (x2 - x1) * 0.17, y1 + (y2 - y1) * 0.17
    radius = side(quad) * strength
    spot = Image.new("L", picture.size, 0)
    ImageDraw.Draw(spot).ellipse((x - radius * 1.15, y - radius * 0.9, x + radius * 1.15, y + radius * 0.9), fill=255)
    halo = spot.filter(ImageFilter.GaussianBlur(radius * 0.85)).point(lambda value: round(value * 0.8))
    core = spot.filter(ImageFilter.GaussianBlur(radius * 0.22))
    white = Image.new("RGB", picture.size, (255, 253, 246))
    return Image.composite(white, Image.composite(white, picture, halo), core)


def covered(picture, quad, strength):
    """A tape across the square at the top right, in a colour that the photograph does not have there."""
    import colorsys
    from PIL import Image, ImageDraw, ImageFilter
    (x1, y1), (x2, y2) = quad[1], quad[3]
    x, y = x1 + (x2 - x1) * 0.13, y1 + (y2 - y1) * 0.13
    long, wide = side(quad) * 0.42, side(quad) * strength
    around = picture.resize((1, 1), Image.BOX).getpixel((0, 0))
    hue = (colorsys.rgb_to_hsv(*(value / 255 for value in around))[0] + 0.5) % 1
    colour = tuple(round(value * 255) for value in colorsys.hsv_to_rgb(hue, 0.78, 0.9))
    scale = 4
    shape = Image.new("L", (picture.width * scale, picture.height * scale), 0)
    angle = math.radians(38)
    along, across = (math.cos(angle), math.sin(angle)), (-math.sin(angle), math.cos(angle))
    edge = []
    teeth = 9
    for end in (1, -1):
        for tooth in range(teeth + 1):
            u = end * (long + (side(quad) * 0.018 if tooth % 2 else 0))
            v = end * wide * (2 * tooth / teeth - 1)
            edge.append(((x + along[0] * u + across[0] * v) * scale, (y + along[1] * u + across[1] * v) * scale))
    ImageDraw.Draw(shape).polygon(edge, fill=255)
    shape = shape.resize(picture.size, Image.LANCZOS)
    shadow = Image.new("L", picture.size, 0)
    shadow.paste(shape, (round(side(quad) * 0.012), round(side(quad) * 0.02)))
    shadow = shadow.filter(ImageFilter.GaussianBlur(side(quad) * 0.015)).point(lambda value: round(value * 0.42))
    lit = Image.new("RGB", picture.size)
    pen = ImageDraw.Draw(lit)
    for line in range(-60, 61):  # lighter in the middle, as a tape that is not quite flat
        v = wide * 1.3 * line / 60
        light = 1.12 - 0.3 * abs(line / 60) ** 1.6
        shade = tuple(min(255, round(value * light)) for value in colour)
        pen.line([(x - along[0] * long * 1.4 + across[0] * v, y - along[1] * long * 1.4 + across[1] * v),
                  (x + along[0] * long * 1.4 + across[0] * v, y + along[1] * long * 1.4 + across[1] * v)],
                 fill=shade, width=max(2, round(wide * 1.3 / 30)))
    dark = Image.composite(Image.new("RGB", picture.size, (12, 12, 20)), picture, shadow)
    return Image.composite(lit, dark, shape)


STRENGTHS = {"moved": [2.4, 2.8, 3.2, 3.6, 4.2, 5.0], "far": [1.0, 0.92, 0.84, 0.76, 0.66, 0.56],
             "reflection": [0.2, 0.23, 0.26, 0.3], "covered": [0.12, 0.14, 0.17, 0.2]}


def outlined(picture, quad, room):
    """The line that the scanner draws around a code it has read, in the colours of the product."""
    from PIL import Image, ImageDraw
    scale = 4
    centre = (sum(x for x, _ in quad) / 4, sum(y for _, y in quad) / 4)
    grown = [(centre[0] + (x - centre[0]) * room, centre[1] + (y - centre[1]) * room) for x, y in quad]
    path, radius = [], side(quad) * 0.07
    for at in range(4):
        before, corner, after = grown[at - 1], grown[at], grown[(at + 1) % 4]
        start = [corner[k] + (before[k] - corner[k]) * radius / math.dist(before, corner) for k in (0, 1)]
        end = [corner[k] + (after[k] - corner[k]) * radius / math.dist(after, corner) for k in (0, 1)]
        for step in range(13):
            t = step / 12
            path.append(tuple(((1 - t) ** 2 * start[k] + 2 * t * (1 - t) * corner[k] + t * t * end[k]) * scale for k in (0, 1)))
    path += path[:2]
    for width, colour in ((11, (255, 255, 255)), (6, None)):
        line = Image.new("L", (picture.width * scale, picture.height * scale), 0)
        ImageDraw.Draw(line).line(path, fill=255, width=width * scale, joint="curve")
        line = line.resize(picture.size, Image.LANCZOS)
        if colour:
            paint = Image.new("RGB", picture.size, colour)
        else:
            paint = Image.new("RGB", picture.size)
            pen = ImageDraw.Draw(paint)
            top, bottom = min(y for _, y in grown), max(y for _, y in grown)
            for y in range(picture.height):
                t = min(1, max(0, (y - top) / (bottom - top)))
                low, high = next(pair for pair in zip(OUTLINE, OUTLINE[1:]) if t <= pair[1][0])
                part = (t - low[0]) / (high[0] - low[0])
                pen.line([(0, y), (picture.width, y)],
                         fill=tuple(round(a + (b - a) * part) for a, b in zip(low[1], high[1])))
        picture = Image.composite(paint, picture, line)
    return picture


def marked(picture, right, codes):
    """A round cross or check mark in the corner that is farthest from every code."""
    from PIL import Image, ImageDraw
    scale, size, margin = 4, 52, 16
    places = [(x, y) for x in (margin, picture.width - margin - size) for y in (margin, picture.height - margin - size)]
    x, y = max(places, key=lambda place: min(math.dist((place[0] + size / 2, place[1] + size / 2), point) for point in codes))
    badge = Image.new("RGBA", (size * scale, size * scale), (0, 0, 0, 0))
    pen = ImageDraw.Draw(badge)
    full = size * scale
    pen.ellipse((0, 0, full - 1, full - 1), fill=(255, 255, 255, 255))
    pen.ellipse((3 * scale, 3 * scale, full - 3 * scale, full - 3 * scale), fill=(*(RIGHT if right else WRONG), 255))
    strokes = [[(0.29, 0.52), (0.44, 0.67), (0.72, 0.36)]] if right else [[(0.34, 0.34), (0.66, 0.66)], [(0.66, 0.34), (0.34, 0.66)]]
    for stroke in strokes:
        points = [(u * full, v * full) for u, v in stroke]
        pen.line(points, fill=(255, 255, 255, 255), width=5 * scale, joint="curve")
        for u, v in points:
            pen.ellipse((u - 2.5 * scale, v - 2.5 * scale, u + 2.5 * scale, v + 2.5 * scale), fill=(255, 255, 255, 255))
    badge = badge.resize((size, size), Image.LANCZOS)
    picture = picture.copy()
    picture.paste(badge, (x, y), badge)
    return picture


def read(picture, qrscan):
    """What the scanner reads in a picture without a time limit: the format and the text of each code."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / "half.png"
        picture.save(path)
        answer = subprocess.run([qrscan, "--budget-ms", "0", str(path)], capture_output=True, text=True)
    if answer.returncode not in (0, 1):
        raise SystemExit(f"{qrscan} ended with {answer.returncode}: {answer.stderr.strip()}")
    return [[found["symbology"], found["content"]["text"]] for found in json.loads(answer.stdout)["detections"]]


def encoded(picture):
    for quality in range(84, 40, -4):
        out = io.BytesIO()
        picture.save(out, "WEBP", quality=quality, method=6)
        if out.tell() <= HEAVIEST:
            return out.getvalue()
    raise SystemExit("a picture stays too heavy")


def drawn(language, fault, qrscan):
    from PIL import Image
    scene = scene_of(language, fault)
    source = photographs(language) / scene["image"]["file"]
    photograph = Image.open(source).convert("RGB")
    quad = corners(scene)
    x, y, width, height = window(scene, quad, photograph.size)
    clean = photograph.resize((HALF, HEIGHT), Image.LANCZOS, box=(x, y, x + width, y + height))
    quad = [((u - x) * HALF / width, (v - y) * HEIGHT / height) for u, v in quad]
    codes = [((point["x"] - x) * HALF / width, (point["y"] - y) * HEIGHT / height)
             for code in scene["codes"] for point in code["geometry"]["points"]]
    good = marked(outlined(clean, quad, 1.08 if scene["name"] == "market" else 1.13), True, codes)
    for strength in STRENGTHS[fault]:
        change = {"moved": moved, "far": far, "reflection": reflection, "covered": covered}[fault]
        bad = marked(change(clean, quad, 1 / strength if fault == "far" else strength), False, codes)
        both = Image.new("RGB", (2 * HALF + GAP, HEIGHT), "white")
        first, second = (HALF + GAP, 0) if language in MIRRORED else (0, HALF + GAP)
        both.paste(bad, (first, 0))
        both.paste(good, (second, 0))
        data = encoded(both)
        served = Image.open(io.BytesIO(data)).convert("RGB")
        before = read(served.crop((first, 0, first + HALF, HEIGHT)), qrscan)
        if any(symbology == "qr_code" for symbology, _ in before):
            continue
        after = read(served.crop((second, 0, second + HALF, HEIGHT)), qrscan)
        known = {code["text"] for code in scene["codes"]}
        wanted = {code["text"] for code in scene["codes"] if code["symbology"] == "qr_code" or all(
            x < point["x"] < x + width and y < point["y"] < y + height for point in code["geometry"]["points"])}
        texts = {text for _, text in after}
        if not wanted <= texts <= known or len(after) != len(texts):
            raise SystemExit(f"{language} {fault}: the half without a fault gives {after}, not {sorted(wanted)}")
        if any(text not in known for _, text in before):
            raise SystemExit(f"{language} {fault}: the half with the fault gives a text of its own: {before}")
        return data, {"photograph": scene["image"]["file"], "photograph_sha256": digest(source.read_bytes()),
                      "sha256": digest(data), "strength": strength, "before": before, "after": after}
    raise SystemExit(f"{language} {fault}: the scanner still reads the QR code at the strongest fault")


def check():
    problems, folders = [], sorted(path.parent for path in HERE.glob("*/results.json"))
    for folder in folders:
        results = json.loads((folder / "results.json").read_text())
        if results["program"] != recipe():
            problems.append(f"{folder.name}: drawn by another version of build.py")
        for fault in FAULTS:
            entry, picture = results["pictures"].get(fault), folder / f"{fault}.webp"
            if entry is None or not picture.is_file():
                problems.append(f"{folder.name}/{fault}.webp is missing")
                continue
            if digest(picture.read_bytes()) != entry["sha256"]:
                problems.append(f"{folder.name}/{fault}.webp is not the picture that the scanner read")
            if digest((photographs(folder.name) / entry["photograph"]).read_bytes()) != entry["photograph_sha256"]:
                problems.append(f"{folder.name}/{fault}.webp is older than its photograph")
    for problem in problems:
        print(f"FAILED {problem}")
    print(f"{'FAILED' if problems else 'ok'} scan problems: {len(folders)} languages, {len(FAULTS)} pictures each")
    return 1 if problems or not folders else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("languages", nargs="*")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--qrscan", default="qrscan")
    options = parser.parse_args()
    if options.check:
        return check()
    languages = options.languages or [path.parent.name for path in sorted(HERE.glob("*/results.json"))] * options.all
    if not languages:
        parser.error("name a language, or --all")
    version = subprocess.run([options.qrscan, "--version"], capture_output=True, text=True, check=True).stdout.strip()
    for language in languages:
        folder = HERE / language
        folder.mkdir(exist_ok=True)
        pictures = {}
        for fault in FAULTS:
            data, pictures[fault] = drawn(language, fault, options.qrscan)
            (folder / f"{fault}.webp").write_bytes(data)
            print(f"{language}/{fault}.webp · {len(data)} bytes · strength {pictures[fault]['strength']} · "
                  f"{len(pictures[fault]['before'])} then {len(pictures[fault]['after'])} codes")
        record = {"scanner": version, "program": recipe(), "pictures": pictures}
        (folder / "results.json").write_text(json.dumps(record, ensure_ascii=False, indent=1) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
