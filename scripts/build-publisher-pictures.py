#!/usr/bin/env python3
"""Make the publisher site's reduced pictures from the pictures of this repository.

  build-publisher-pictures.py           make each picture whose source or recipe changed
  build-publisher-pictures.py --all     make every picture again
  build-publisher-pictures.py --check   exit 1 when a picture is older than its source (stdlib only)

distribution/publisher/site.json names each picture of the site and its source:

  "assets/vscode.webp": {"from": "integrations/vscode/images/scan.png",
                         "region": [0.1, 0, 0.8], "size": [720, 450], "made": "<sha256>"}

`region` is the left edge, the top edge and the width to keep, as parts of the source's width,
height and width; the shape comes from `size`. Without it the whole source is kept, and its own edge
colours fill the rest of the shape. `made` is the digest of the source and the recipe, written by
this program: scripts/stage-publisher-site.py refuses a picture whose source has changed since.
A picture without `size` is served as it is in its source, so it has nothing to make.
Needs Pillow to make pictures.
"""
import argparse
import hashlib
import io
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SITE = ROOT / "distribution/publisher"
HEAVIEST_PICTURE = 100_000
HEAVIEST_CARD = 130_000  # the social preview: apps fetch it, a reader of the site never does


def digest(source, recipe):
    """What a reduced picture was made from: the bytes of its source, its region and its size."""
    kept = json.dumps([recipe.get("region"), recipe["size"]])
    return hashlib.sha256(source + kept.encode()).hexdigest()


def reduced(source, recipe, icon=False):
    """SOURCE cut and resized as RECIPE says. An animation gives its last frame, an icon keeps its transparency."""
    from PIL import Image
    picture = Image.open(io.BytesIO(source))
    if getattr(picture, "n_frames", 1) > 1:
        picture.seek(picture.n_frames - 1)
    width, height = recipe["size"]
    if icon:
        return picture.convert("RGBA").resize((width, height), Image.LANCZOS)
    picture = picture.convert("RGB")
    full_width, full_height = picture.size
    if "region" in recipe:
        left, top, part = recipe["region"]
        x, y, w = round(left * full_width), round(top * full_height), round(part * full_width)
        h = round(w * height / width)
        if x + w > full_width or y + h > full_height:
            raise SystemExit(f"the region of {recipe['from']} leaves the picture ({full_width} by {full_height})")
        return picture.crop((x, y, x + w, y + h)).resize((width, height), Image.LANCZOS)
    h = max(full_height, round(full_width * height / width))
    w = max(full_width, round(full_height * width / height))
    x, y = (w - full_width) // 2, (h - full_height) // 2
    shape = Image.new("RGB", (w, h))
    for edge, box in (((0, 0, full_width, 1), (0, 0, w, y)),
                      ((0, full_height - 1, full_width, full_height), (0, y + full_height, w, h)),
                      ((0, 0, 1, full_height), (0, 0, x, h)),
                      ((full_width - 1, 0, full_width, full_height), (x + full_width, 0, w, h))):
        if box[2] > box[0] and box[3] > box[1]:
            shape.paste(picture.crop(edge).resize((box[2] - box[0], box[3] - box[1])), box)
    shape.paste(picture, (x, y))
    return shape.resize((width, height), Image.LANCZOS)


def encoded(picture, name):
    """The bytes of PICTURE in the format of NAME, under the site's limit."""
    kind = {".webp": "WEBP", ".jpg": "JPEG", ".png": "PNG"}[pathlib.PurePosixPath(name).suffix]
    if name.endswith("apple-touch-icon.png"):  # the system draws it on black where it is transparent
        from PIL import Image
        ground = Image.new("RGB", picture.size, "white")
        ground.paste(picture, (0, 0), picture)
        picture = ground
    heaviest = HEAVIEST_CARD if name.endswith("/card.jpg") else HEAVIEST_PICTURE
    for quality in range(82, 38, -4):
        out = io.BytesIO()
        picture.save(out, kind, **{"WEBP": {"quality": quality, "method": 6}, "PNG": {"optimize": True},
                                   "JPEG": {"quality": quality, "optimize": True, "progressive": True}}[kind])
        if out.tell() <= heaviest:
            return out.getvalue()
    raise SystemExit(f"{name} stays above {heaviest} bytes")


def record_text(config):
    """site.json as it is written: a list of numbers stays on one line."""
    text = json.dumps(config, indent=2, ensure_ascii=False) + "\n"
    return re.sub(r"\[\s+(-?[\d.]+(?:,\s+-?[\d.]+)*)\s+\]", lambda numbers: f"[{', '.join(re.split(r',\s+', numbers[1]))}]", text)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--all", action="store_true", help="make every picture again")
    choice.add_argument("--check", action="store_true", help="only say which pictures are older than their source")
    options = parser.parse_args()
    record = SITE / "site.json"
    config = json.loads(record.read_text())
    old = []
    for name, recipe in config["pictures"].items():
        if "size" not in recipe:
            continue
        source = (ROOT / recipe["from"]).read_bytes()
        made = digest(source, recipe)
        if made == recipe.get("made") and (SITE / name).is_file() and not options.all:
            continue
        old.append(name)
        if not options.check:
            (SITE / name).parent.mkdir(parents=True, exist_ok=True)
            (SITE / name).write_bytes(encoded(reduced(source, recipe, name.endswith(".png")), name))
            recipe["made"] = made
    if options.check:
        print(f"older than its source: {', '.join(old)}" if old else "every picture is made from its present source")
        return 1 if old else 0
    record.write_text(record_text(config))
    print(f"made {len(old)}: {', '.join(old)}" if old else "nothing to make")
    return 0


if __name__ == "__main__":
    sys.exit(main())
