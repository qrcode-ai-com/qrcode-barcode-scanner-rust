#!/usr/bin/env python3
"""Show what counts when a QR code is read from a photo or a screenshot: a small code is fine, a cut one is not.

  build.py LANGUAGE... --qrscan PROGRAM   draw the picture of each language
  build.py --all --qrscan PROGRAM         draw it for every folder that holds one already
  build.py --trials --qrscan PROGRAM      scan 16 photographs, each changed in one way at a time
  build.py --check                        exit 1 when a result is older than its photograph (stdlib only)

<language>/cut.webp holds one poster of docs/assets/scenes twice. The first half is a close view with
one side of the QR code missing, the second is the whole photograph, where the code is small. The
scanner judges the published bytes, as in ../scan-problems, whose drawing functions are used here:
the first half has to give no QR code and the second has to give its text.

trials.json counts how many of the 16 photographs give their text after each change, with no time
limit. The page of the publisher site quotes these counts. Needs Pillow, except for --check.
"""
import argparse
import concurrent.futures
import importlib.util
import io
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ASSETS = HERE.parent
SPEC = importlib.util.spec_from_file_location("scan_problems", ASSETS / "scan-problems" / "build.py")
shared = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(shared)

PHOTOGRAPH = "concert"
CUTS = [0.12, 0.16, 0.2, 0.24]  # the part of the code that is missing, as a share of its width
CLOSE = 0.7  # the height of the code in the first half, as a share of that half
TRIED = [*(f"scenes/{name}.jpg" for name in ("museum", "cafe", "concert", "parcel", "market")),
         *(f"samples/{name}.jpg" for name in ("contact-card", "poster-clear", "picture-code")),
         *(f"scenes/{name}.jpg" for name in ("ja/cafe", "de/concert", "fr/parcel", "th/cafe", "ar/concert",
                                             "es/cafe", "it/parcel", "vi/concert"))]
# The full search without its score, which changes nothing in what is read.
UNSCORED = ["--formats", "qr_code", "--budget-ms", "0", "--score-skip-axes",
            "resolution,blur,contrast,perspective,rotation,lighting"]


def scan(source, qrscan, options=UNSCORED):
    answer = subprocess.run([qrscan, *options, str(source)], capture_output=True, text=True)
    if answer.returncode not in (0, 1):
        raise SystemExit(f"{qrscan} ended with {answer.returncode}: {answer.stderr.strip()}")
    return json.loads(answer.stdout)["detections"]


def drawn(language, qrscan):
    from PIL import Image
    folder, half = shared.photographs(language), (shared.HALF, shared.HEIGHT)
    scenes = json.loads((folder / "scenes.json").read_text())["scenes"]
    scene = next(scene for scene in scenes if scene["name"] == PHOTOGRAPH)
    source = folder / scene["image"]["file"]
    photograph = Image.open(source).convert("RGB")
    quad = shared.corners(scene)
    left, right = min(x for x, _ in quad), max(x for x, _ in quad)
    middle, side = sum(y for _, y in quad) / 4, shared.side(quad)
    wanted = {code["text"] for code in scene["codes"]}

    width = photograph.height * half[0] / half[1]
    start = min(max((left + right - width) / 2, 0), photograph.width - width)
    scale = half[1] / photograph.height
    whole = photograph.resize(half, Image.LANCZOS, box=(start, 0, start + width, photograph.height))
    small = [((x - start) * scale, y * scale) for x, y in quad]
    good = shared.marked(shared.outlined(whole, small, 1.16), True, small)

    height = side / CLOSE
    for cut in CUTS:
        near, zoom = height * half[0] / half[1], half[1] / height
        edge, top = right - cut * side - near, min(max(middle - height / 2, 0), photograph.height - height)
        if edge < 0:  # a code at the left of the photograph loses its left side
            edge = left + cut * side
        close = photograph.resize(half, Image.LANCZOS, box=(edge, top, edge + near, top + height))
        bad = shared.marked(close, False, [((x - edge) * zoom, (y - top) * zoom) for x, y in quad])
        both = Image.new("RGB", (2 * half[0] + shared.GAP, half[1]), "white")
        first, second = (half[0] + shared.GAP, 0) if language in shared.MIRRORED else (0, half[0] + shared.GAP)
        both.paste(bad, (first, 0))
        both.paste(good, (second, 0))
        data = shared.encoded(both)
        served = Image.open(io.BytesIO(data)).convert("RGB")
        before = shared.read(served.crop((first, 0, first + half[0], half[1])), qrscan)
        if before:
            continue
        after = shared.read(served.crop((second, 0, second + half[0], half[1])), qrscan)
        if {text for _, text in after} != wanted:
            raise SystemExit(f"{language}: the whole photograph gives {after}, not {sorted(wanted)}")
        return data, {"photograph": source.relative_to(ASSETS).as_posix(), "photograph_sha256": shared.digest(source.read_bytes()),
                      "sha256": shared.digest(data), "missing": cut, "pixels": round(side * scale), "before": before, "after": after}
    raise SystemExit(f"{language}: the scanner still reads the code with {CUTS[-1]:.0%} of it missing")


def changes(photograph, box):
    """Each trial: its name, and the photograph changed in that one way."""
    from PIL import Image
    left, top, right, bottom = box
    wide, (width, height) = right - left, photograph.size
    for pixels in (100, 50, 40):
        size = (round(width * pixels / wide), round(height * pixels / wide))
        yield f"the code is {pixels} pixels wide", photograph.resize(size, Image.LANCZOS)
    yield "cropped to the edges of the code", photograph.crop(tuple(round(at) for at in box))
    for share in (0.05, 0.1, 0.2):
        yield f"{share:.0%} of the code is missing on the right", photograph.crop((0, 0, round(right - share * wide), height))
        yield f"{share:.0%} of the code is missing on the left", photograph.crop((round(left + share * wide), 0, width, height))
    yield "upside down", photograph.rotate(180)
    light = io.BytesIO()
    photograph.resize((800, round(height * 800 / width)), Image.LANCZOS).save(light, "JPEG", quality=30)
    yield "800 pixels wide, JPEG quality 30", Image.open(light)


def tried(name, qrscan):
    from PIL import Image
    source = ASSETS / name
    code = scan(source, qrscan)[0]
    points = code["occurrences"][0]["geometry"]["points"]
    box = [min(p["x"] for p in points), min(p["y"] for p in points), max(p["x"] for p in points), max(p["y"] for p in points)]
    text, results = code["content"]["text"], {}
    with tempfile.TemporaryDirectory() as folder:
        for change, picture in changes(Image.open(source).convert("RGB"), box):
            path = pathlib.Path(folder) / "changed.png"
            picture.save(path)
            found = [entry["content"]["text"] for entry in scan(path, qrscan)]
            if set(found) - {text}:
                raise SystemExit(f"{name}, {change}: the scanner gives another text, {found}")
            results[change] = found == [text]
    return {"photograph": name, "sha256": shared.digest(source.read_bytes()), "text": text, "read": results}


def check():
    problems, folders = [], sorted(path.parent for path in HERE.glob("*/results.json"))
    for folder in folders:
        entry, picture = json.loads((folder / "results.json").read_text()), folder / "cut.webp"
        if not picture.is_file() or shared.digest(picture.read_bytes()) != entry["sha256"]:
            problems.append(f"{folder.name}/cut.webp is not the picture that the scanner read")
        if shared.digest((ASSETS / entry["photograph"]).read_bytes()) != entry["photograph_sha256"]:
            problems.append(f"{folder.name}/cut.webp is older than its photograph")
    trials = json.loads((HERE / "trials.json").read_text())
    for entry in trials["photographs"]:
        if shared.digest((ASSETS / entry["photograph"]).read_bytes()) != entry["sha256"]:
            problems.append(f"trials.json is older than {entry['photograph']}")
    counts = {change: sum(entry["read"][change] for entry in trials["photographs"]) for change in trials["read"]}
    if counts != trials["read"]:
        problems.append("trials.json does not add up")
    for problem in problems:
        print(f"FAILED {problem}")
    print(f"{'FAILED' if problems else 'ok'} scan from a photo: {len(folders)} languages, {len(trials['photographs'])} photographs tried")
    return 1 if problems or not folders else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("languages", nargs="*")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--trials", action="store_true")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--qrscan", default="qrscan")
    options = parser.parse_args()
    if options.check:
        return check()
    languages = options.languages or [path.parent.name for path in sorted(HERE.glob("*/results.json"))] * options.all
    if not languages and not options.trials:
        parser.error("name a language, --all or --trials")
    version = subprocess.run([options.qrscan, "--version"], capture_output=True, text=True, check=True).stdout.strip()
    for language in languages:
        data, record = drawn(language, options.qrscan)
        folder = HERE / language
        folder.mkdir(exist_ok=True)
        (folder / "cut.webp").write_bytes(data)
        (folder / "results.json").write_text(json.dumps({"scanner": version, **record}, ensure_ascii=False, indent=1) + "\n")
        print(f"{language}/cut.webp · {len(data)} bytes · {record['missing']:.0%} missing · then {record['pixels']} pixels, {record['after']}")
    if options.trials:
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            photographs = list(pool.map(lambda name: tried(name, options.qrscan), TRIED))
        read = {change: sum(entry["read"][change] for entry in photographs) for change in photographs[0]["read"]}
        (HERE / "trials.json").write_text(json.dumps({"scanner": version, "options": UNSCORED, "read": read, "photographs": photographs},
                                                     ensure_ascii=False, indent=1) + "\n")
        for change, count in read.items():
            print(f"{count} of {len(photographs)} · {change}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
