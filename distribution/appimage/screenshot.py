#!/usr/bin/env python3
"""Draw the screenshot of the AppStream description from a real scan.

  python3 distribution/appimage/screenshot.py --qrscan PATH --font MONO_TTF --title-font TITLE_TTF OUT_PNG

It runs qrscan on the mixed fixture of this repository, which holds a QR code and a Code 128
barcode, passes the report through jq as the picture shows, and draws the image beside the
command and its output. The picture is then reduced to a palette, read back with the same qrscan,
and refused unless both payloads come back from it. The committed screenshot.png is this script's
output. It needs Pillow and jq, and is not part of the build: the build uses the address of the
committed file, written in qrcode-barcode-scanner.appdata.xml.
"""
import argparse
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

FIXTURE = pathlib.Path(__file__).resolve().parents[2] / "fixtures/symbology/mixed-code128-qr.png"
FILTER = ".detections[]\n    | {symbology, text: .content.text}"
COMMAND = f"$ qrscan label.png | jq '{FILTER}'".split("\n")
WANTED = {("qr_code", "https://qrc-ai.com/76xMa"), ("code128", "STOCK-4827")}
WIDTH, HEIGHT = 1920, 1080  # 16:9, as AppStream asks
CROP = (60, 60, 1600, 1060)  # the fixture without its outer white border
PAPER, CARD, INK, MUTED = (232, 234, 239), (255, 255, 255), (28, 30, 38), (92, 97, 110)
NIGHT, BAR, LIGHT, GREEN, BLUE = (17, 20, 34), (30, 34, 54), (226, 230, 240), (120, 220, 170), (130, 175, 255)


def scan(qrscan, image):
    """The report of one image, with no time budget: the same result on every machine."""
    return subprocess.run([qrscan, "--budget-ms", "0", str(image)], check=True, capture_output=True, text=True).stdout


def payloads(report):
    return {(found["symbology"], found["content"]["text"]) for found in json.loads(report)["detections"]}


def window(draw, box, fill, bar, title, font):
    left, top, right, bottom = box
    draw.rounded_rectangle(box, radius=22, fill=fill)
    draw.rounded_rectangle((left, top, right, top + 56), radius=22, fill=bar)
    draw.rectangle((left, top + 30, right, top + 56), fill=bar)
    for index, colour in enumerate(((255, 95, 87), (254, 188, 46), (40, 200, 64))):
        draw.ellipse((left + 24 + index * 26, top + 21, left + 38 + index * 26, top + 35), fill=colour)
    draw.text(((left + right) / 2, top + 28), title, font=font, fill=MUTED if fill == CARD else (150, 156, 176), anchor="mm")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--qrscan", required=True)
    parser.add_argument("--font", required=True, help="a monospaced font file")
    parser.add_argument("--title-font", required=True, help="a font file for the title")
    parser.add_argument("out")
    args = parser.parse_args()
    if not shutil.which("jq"):
        print("screenshot: jq is not installed", file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory() as temporary:
        label = pathlib.Path(temporary) / "label.png"
        shutil.copyfile(FIXTURE, label)
        report = scan(args.qrscan, label)
    if payloads(report) != WANTED:
        print(f"screenshot: the scan returned {sorted(payloads(report))}", file=sys.stderr)
        return 1
    output = subprocess.run(["jq", FILTER], input=report, check=True, capture_output=True, text=True).stdout

    image = Image.new("RGB", (WIDTH, HEIGHT), PAPER)
    draw = ImageDraw.Draw(image)
    title, small = ImageFont.truetype(args.title_font, 60), ImageFont.truetype(args.font, 21)
    mono = ImageFont.truetype(args.font, 25)
    draw.text((60, 66), "One scan reads the QR code and the barcode", font=title, fill=INK)
    window(draw, (60, 190, 1140, 1010), CARD, (244, 245, 248), "label.png", small)
    with Image.open(FIXTURE) as fixture:
        # Two thirds of the fixture: three pixels of a bar become two, so no bar is blurred away.
        fixture = fixture.convert("RGB").crop(CROP)
        fixture = fixture.resize((fixture.width * 2 // 3, fixture.height * 2 // 3), Image.LANCZOS)
    image.paste(fixture, (60 + (1080 - fixture.width) // 2, 246 + (764 - fixture.height) // 2))
    window(draw, (1180, 190, 1860, 1010), NIGHT, BAR, "Terminal", small)
    top = 290
    for line in (*COMMAND, "", *output.splitlines(), "$ "):
        colour = GREEN if line.startswith(("$", "    |")) else BLUE if '": "' in line else LIGHT
        draw.text((1212, top), line, font=mono, fill=colour)
        top += 44
    image.quantize(colors=128, dither=Image.Dither.NONE).save(args.out, optimize=True)
    if payloads(scan(args.qrscan, args.out)) != WANTED:
        print("screenshot: the picture does not give both payloads back", file=sys.stderr)
        return 1
    print(f"{args.out}: {pathlib.Path(args.out).stat().st_size} bytes, both payloads read back")
    return 0


if __name__ == "__main__":
    sys.exit(main())
