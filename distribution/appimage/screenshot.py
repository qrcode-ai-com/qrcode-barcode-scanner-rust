#!/usr/bin/env python3
"""Draw the screenshot of the AppStream description from a real scan.

  python3 distribution/appimage/screenshot.py --qrscan PATH --font MONO_TTF --title-font TITLE_TTF OUT_PNG

It runs qrscan on the parcel scene of this repository, which holds a QR code and a Code 128
barcode, passes the report through jq as the picture shows, and draws the scene beside the
command and its output. Each code is marked where the report places it: a QR code on its four
corners, a barcode between its two ends. The picture is then reduced to a palette, read back with
the same qrscan, and refused unless both payloads come back from it. The committed screenshot.png
is this script's output. It needs Pillow and jq, and is not part of the build: the build uses the
address of the committed file, written in qrcode-barcode-scanner.appdata.xml.
"""
import argparse
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

SCENE = pathlib.Path(__file__).resolve().parents[2] / "docs/assets/scenes/parcel.jpg"
FILTER = ".detections[]\n    | {symbology, text: .content.text}"
COMMAND = f"$ qrscan parcel.jpg | jq '{FILTER}'".split("\n")
WANTED = {("qr_code", "https://qrc-ai.com/76xMa"), ("code128", "STOCK-4827")}
WIDTH, HEIGHT = 1920, 1080  # 16:9, as AppStream asks
PHOTO = 1130  # the width of the scene in the picture
CROP = (182, 86, 1052, 918)  # the part of the scene that is shown, in its own pixels
PANEL, INK = (12, 18, 56), (246, 246, 248)
NIGHT, BAR, LIGHT, GREEN, BLUE = (6, 8, 20), (24, 30, 66), (226, 230, 240), (120, 220, 170), (150, 178, 255)
GRADIENT = ((122, 0, 255), (59, 91, 255), (25, 200, 185))
FINE = 3  # the marks are drawn three times larger, then reduced


def scan(qrscan, image):
    """The report of one image, with no time budget: the same result on every machine."""
    return subprocess.run([qrscan, "--budget-ms", "0", str(image)], check=True, capture_output=True, text=True).stdout


def payloads(report):
    return {(found["symbology"], found["content"]["text"]) for found in json.loads(report)["detections"]}


def shade(share):
    """The colour of the gradient at a share of its length, from 0 to 1."""
    share = min(max(share, 0), 1) * 2
    first, second = (GRADIENT[0], GRADIENT[1]) if share < 1 else (GRADIENT[1], GRADIENT[2])
    return tuple(round(a + (b - a) * (share % 1 if share < 2 else 1)) for a, b in zip(first, second))


def path(points, closed):
    """Small steps along the outline, so that each one can have its own colour."""
    pairs = list(zip(points, points[1:] + points[:1])) if closed else list(zip(points, points[1:]))
    return [(a[0] + (b[0] - a[0]) * step / 600, a[1] + (b[1] - a[1]) * step / 600) for a, b in pairs for step in range(601)]


def mark(draw, points, number, font):
    """One detection: a white casing, the gradient on it, and the number of the code."""
    closed = len(points) == 4
    if closed:  # the outline stands around the code, not on its outer modules
        centre = [sum(point[axis] for point in points) / 4 for axis in (0, 1)]
        points = [tuple(centre[axis] + (point[axis] - centre[axis]) * 1.045 for axis in (0, 1)) for point in points]
    steps = path(points, closed)
    left, right = min(x for x, _ in steps), max(x for x, _ in steps)
    top, bottom = min(y for _, y in steps), max(y for _, y in steps)
    for width, white in ((19, True), (9, False)):
        for x, y in steps:
            share = ((x - left) / (right - left) + ((bottom - y) / (bottom - top) if closed else (x - left) / (right - left))) / 2
            box = [value * FINE for value in (x - width / 2, y - width / 2, x + width / 2, y + width / 2)]
            draw.ellipse(box, fill=(255, 255, 255) if white else shade(share))
    x, y = (points[0][0] - 44, points[0][1] - 26) if closed else (points[0][0] - 46, points[0][1])
    for half, fill in ((33, (255, 255, 255)), (27, (91, 45, 255))):
        draw.rounded_rectangle([value * FINE for value in (x - half, y - half, x + half, y + half)], radius=half * .6 * FINE, fill=fill)
    draw.text((x * FINE, y * FINE), str(number), font=font, fill=(255, 255, 255), anchor="mm")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--qrscan", required=True)
    parser.add_argument("--font", required=True, help="a monospaced font file")
    parser.add_argument("--title-font", required=True, help="a font file for the title")
    parser.add_argument("--scene", type=pathlib.Path, default=SCENE, help="the parcel scene")
    parser.add_argument("out")
    args = parser.parse_args()
    if not shutil.which("jq"):
        print("screenshot: jq is not installed", file=sys.stderr)
        return 2
    report = scan(args.qrscan, args.scene)
    if payloads(report) != WANTED:
        print(f"screenshot: the scan returned {sorted(payloads(report))}", file=sys.stderr)
        return 1
    output = subprocess.run(["jq", FILTER], input=report, check=True, capture_output=True, text=True).stdout

    image = Image.new("RGB", (WIDTH, HEIGHT), PANEL)
    scale = PHOTO / (CROP[2] - CROP[0])
    with Image.open(args.scene) as scene:
        photo = scene.convert("RGB").resize((PHOTO, HEIGHT), Image.LANCZOS, box=CROP)
    image.paste(photo, (0, 0))
    marks = Image.new("RGBA", (PHOTO * FINE, HEIGHT * FINE), (255, 255, 255, 0))
    number = ImageFont.truetype(args.title_font, 40 * FINE)
    for index, found in enumerate(json.loads(report)["detections"], 1):
        for occurrence in found["occurrences"]:
            points = [((p["x"] - CROP[0]) * scale, (p["y"] - CROP[1]) * scale) for p in occurrence["geometry"]["points"]]
            mark(ImageDraw.Draw(marks), points, index, number)
    marks = marks.resize((PHOTO, HEIGHT), Image.LANCZOS)
    image.paste(marks, (0, 0), marks)

    draw = ImageDraw.Draw(image)
    title, small = ImageFont.truetype(args.title_font, 60), ImageFont.truetype(args.font, 21)
    mono = ImageFont.truetype(args.font, 25)
    draw.text((PHOTO + 52, 92), "One scan reads the\nQR code and the barcode", font=title, fill=INK, spacing=10)
    lines = (*COMMAND, "", *output.splitlines(), "$ ")
    left, top, right = PHOTO + 52, 290, WIDTH - 48
    bottom = top + 96 + 44 * len(lines) + 30
    draw.rounded_rectangle((left, top, right, bottom), radius=22, fill=NIGHT)
    draw.rounded_rectangle((left, top, right, top + 56), radius=22, fill=BAR)
    draw.rectangle((left, top + 30, right, top + 56), fill=BAR)
    draw.text(((left + right) / 2, top + 28), "Terminal", font=small, fill=(160, 168, 200), anchor="mm")
    line_top = top + 96
    for line in lines:
        colour = GREEN if line.startswith(("$", "    |")) else BLUE if '": "' in line else LIGHT
        draw.text((left + 34, line_top), line, font=mono, fill=colour)
        line_top += 44
    # The palette keeps its own places for the gradient and the window, which are small beside the scene.
    window = image.crop((PHOTO, 0, WIDTH, HEIGHT)).quantize(colors=24).getpalette()[:72]
    marked = [value for step in range(32) for value in shade(step / 31)] + [255, 255, 255]
    palette = Image.new("P", (1, 1))
    palette.putpalette(photo.quantize(colors=256 - 24 - 33).getpalette()[:3 * (256 - 24 - 33)] + window + marked)
    image.quantize(palette=palette, dither=Image.Dither.FLOYDSTEINBERG).save(args.out, optimize=True)
    if payloads(scan(args.qrscan, args.out)) != WANTED:
        print("screenshot: the picture does not give both payloads back", file=sys.stderr)
        return 1
    print(f"{args.out}: {pathlib.Path(args.out).stat().st_size} bytes, both payloads read back")
    return 0


if __name__ == "__main__":
    sys.exit(main())
