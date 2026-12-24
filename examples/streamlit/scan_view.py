"""What the Streamlit app shows for one image: the engine's report, each code in words, the marked image.

Kept apart from the page so it can be read and tested without Streamlit. The words come from the
file of the page's language in texts/; the names below are the ones those files must hold.
"""
import io
import math
import pathlib
import re
import urllib.request
from typing import NamedTuple

import qrcode_barcode_scanner as scanner
from PIL import Image, ImageDraw, ImageFont, ImageOps, ImageStat

PROFILES = ("fast", "frame", "full")
MAX_BYTES = 8 * 1024 * 1024
MAX_DIMENSION = 4096
MAX_PIXELS = 16_000_000
MAX_BUDGET_MS = 60_000
# Bounds what one upload costs the server. The limit is wall-clock time, so a busy machine can reach it
# on any image: the samples, whose cost is known, run without one.
UPLOAD_BUDGET_MS = 10_000
ASSETS = pathlib.Path(__file__).resolve().parents[2] / "docs" / "assets"
ASSETS_URL = "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/main/docs/assets/"
# The languages whose words are on photos of their own, each in its folder of docs/assets/scenes: a
# parcel, a concert poster, a menu card and a market table, and a museum panel for the first six. What a
# language has no photo of, it shows in English, described in its language.
MUSEUMS = frozenset({"de", "es", "fr", "it", "ja", "pt-br"})
PHOTOS = MUSEUMS | {
    "af", "ar", "bg", "ca", "cs", "da", "el", "fi", "he", "hi", "hu", "id", "is", "ko", "lt", "ms", "nb", "nl",
    "pl", "ro", "ru", "sk", "sl", "sr", "sv", "ta", "th", "tr", "uk", "vi", "zh-cn", "zh-tw"}


class Sample(NamedTuple):
    """One of the repository's pictures: NAME.jpg to scan, NAME-thumb.webp to choose it."""
    name: str
    folder: str = "scenes"
    translated: frozenset[str] = frozenset()  # the languages that have it in their own folder

    def place(self, language: str) -> str:
        """The folder that holds the picture for a page in LANGUAGE."""
        return f"{self.folder}/{language}" if language in self.translated else self.folder

    @property
    def file(self) -> str:
        return f"{self.name}.jpg"

    @property
    def thumbnail(self) -> str:
        return f"{self.name}-thumb.webp"


# Together they show five formats: QR Code, Code 128, EAN-13, Aztec, Data Matrix. The last one holds no
# code, so a visitor also sees that answer.
SAMPLES = {item.name: item for item in (
    Sample("parcel", translated=PHOTOS), Sample("concert", translated=PHOTOS), Sample("drink"),
    Sample("cafe", translated=PHOTOS), Sample("boarding"), Sample("skincare"), Sample("museum", translated=MUSEUMS),
    Sample("market", translated=PHOTOS), Sample("coffee-without-code", "readme/objects"))}

# The names that every language writes the same way. The file of a language names the others.
FORMATS = {
    "data_matrix": "Data Matrix", "aztec": "Aztec", "pdf417": "PDF417", "maxi_code": "MaxiCode",
    "upc_a": "UPC-A", "upc_e": "UPC-E", "code128": "Code 128", "code39": "Code 39", "code93": "Code 93",
    "itf": "ITF", "data_bar": "GS1 DataBar", "data_bar_limited": "GS1 DataBar Limited",
    "data_bar_expanded": "GS1 DataBar Expanded", "telepen": "Telepen",
}
WIFI_FIELDS = ("ssid", "password", "security")


def sample(file: str, folder: str = "scenes") -> bytes:
    """A file of the sample pictures: this checkout's copy, else the one published on the main branch."""
    if (ASSETS / folder / file).is_file():
        return (ASSETS / folder / file).read_bytes()
    with urllib.request.urlopen(f"{ASSETS_URL}{folder}/{file}", timeout=20) as response:  # noqa: S310 - a fixed https address
        return response.read(MAX_BYTES + 1)[:MAX_BYTES]


def scan(data: bytes, profile: str = "fast", budget_ms: int | None = None) -> dict:
    """The engine's report for an encoded image, within the app's size limits.

    budget_ms None keeps the profile's own budget (fast 800, frame 80, full 4000 ms); 0 removes it.
    """
    if len(data) > MAX_BYTES:
        raise ValueError(f"The file is {len(data)} bytes; this app reads up to {MAX_BYTES} bytes.")
    if profile not in PROFILES:
        raise ValueError(f"Unknown profile {profile!r}.")
    if budget_ms is not None and not 0 <= budget_ms <= MAX_BUDGET_MS:
        raise ValueError(f"The time budget must be from 0 to {MAX_BUDGET_MS} ms.")
    return scanner.scan(data, profile, max_dimension=MAX_DIMENSION, max_pixels=MAX_PIXELS, budget_ms=budget_ms)


def rows(report: dict) -> list[dict]:
    """One row per code: its format, its text and its payload kind, under the engine's names."""
    return [{"format": row["symbology"], "text": row["content"]["text"],
             "kind": (row.get("payload") or {}).get("kind", "text")} for row in report["detections"]]


def names(row: dict, words: dict) -> tuple[str, str]:
    """The format and the kind of content of one row, in WORDS, the texts of a language."""
    return (words["formats"].get(row["format"]) or FORMATS.get(row["format"], row["format"]),
            words["kinds"].get(row["kind"], words["kinds"]["text"]))


def fields(detection: dict, words: dict) -> list[tuple[str, str]]:
    """The fields the engine decoded from a Wi-Fi or a GS1 payload; [] for the others."""
    payload = detection.get("payload") or {}
    if payload.get("kind") == "wifi":
        return [(words["fields"][key], str(payload[key])) for key in WIFI_FIELDS if payload.get(key)]
    if payload.get("kind") == "gs1":
        # The texts name the application identifiers a product label carries most often.
        return [(words["fields"].get(element["ai"], f"GS1 ({element['ai']})"), element["value"])
                for element in payload.get("elements") or []]
    return []


def refusal(error: ValueError) -> tuple[str, str]:
    """Why an image was refused, as the key of its text, and the engine's code, such as QRS-001."""
    found = re.search(r"QRS-\d{3}", str(error))
    code = found[0] if found else ""
    return {"QRS-001": "error_no_image", "QRS-002": "error_dimensions", "QRS-003": "error_dimensions"}.get(
        code, "error_other"), code


# --- the marks -----------------------------------------------------------------------------------

GRADIENT = ((122, 0, 255), (59, 91, 255), (25, 200, 185))
MAX_VIEW = 1500  # the longest side of the image shown; the scan reads the original


def _shade(position: float) -> tuple[int, int, int]:
    start = min(int(position * 2), 1)
    part = position * 2 - start
    return tuple(round(a + (b - a) * part) for a, b in zip(GRADIENT[start], GRADIENT[start + 1], strict=True))


def _stroke(draw: ImageDraw.ImageDraw, points: list, width: float) -> None:
    """A white casing under a line whose colour runs along the brand gradient, from left to right."""
    left, right = min(x for x, _ in points), max(x for x, _ in points)
    dots = []
    for (ax, ay), (bx, by) in zip(points, points[1:], strict=False):
        steps = max(1, math.ceil(math.dist((ax, ay), (bx, by))))
        dots += [(ax + (bx - ax) * step / steps, ay + (by - ay) * step / steps) for step in range(steps + 1)]
    for radius, colour in ((width, lambda x: "white"),
                           (width * 0.55, lambda x: _shade((x - left) / max(1, right - left)))):
        for x, y in dots:
            draw.ellipse((x - radius, y - radius, x + radius, y + radius), fill=colour(x))


def _tag_places(points: list, edge: float, size: tuple[int, int], away: float) -> list[tuple[float, float]]:
    """Where the number of a mark may go: outside a corner of an outline, or AWAY from an end of a line."""
    if len(points) == 5:
        cx, cy = sum(x for x, _ in points[:4]) / 4, sum(y for _, y in points[:4]) / 4
        places = [(x + math.copysign(edge * 0.9, x - cx), y + math.copysign(edge * 0.9, y - cy)) for x, y in points[:4]]
    else:
        (ax, ay), (bx, by) = sorted(points)[0], sorted(points)[-1]
        places = [(ax - edge * away, ay), (bx + edge * away, by)]
    return [(min(max(x, edge), size[0] - edge), min(max(y, edge), size[1] - edge)) for x, y in places]


def _covers(place: tuple[float, float], edge: float, boxes: list) -> bool:
    """Whether a number placed there would lie on one of the boxes, each (left, top, right, bottom)."""
    x, y = place
    return any(x - edge < right and x + edge > left and y - edge < bottom and y + edge > top
               for left, top, right, bottom in boxes)


def _detail(image: Image.Image, place: tuple[float, float], edge: float) -> float:
    """How much there is to see under a number placed there: it goes where it hides the least."""
    x, y = place
    box = (round(x - edge), round(y - edge), round(x + edge), round(y + edge))
    return ImageStat.Stat(image.crop(box).convert("L")).var[0]


def marked(data: bytes, report: dict) -> bytes:
    """The image as WebP, each code marked where the engine measured it and numbered in report order.

    A code measured by four corners gets an outline, a barcode measured along one line gets that line.
    """
    source = Image.open(io.BytesIO(data))
    source.seek(0)
    image = source.convert("RGB")
    scale = min(1.0, MAX_VIEW / max(image.size))
    if scale < 1:
        image = image.resize((round(image.width * scale), round(image.height * scale)), Image.Resampling.LANCZOS)
    unit = max(2.0, min(image.size) / 140)
    # The numbers sit outside the codes: a small image that has one gets a white border to hold them.
    border = round(unit * 9) if report["detections"] and min(image.size) < 700 else 0
    if border:
        image = ImageOps.expand(image, border, "white")
    zoom = 2  # drawn at twice the size, then reduced: smooth edges
    canvas = image.resize((image.width * zoom, image.height * zoom), Image.Resampling.BICUBIC)
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.load_default(size=unit * 5 * zoom)
    half = unit * 4 * zoom
    edge = half * 1.2  # half the side of a number with its white casing
    found = []
    for number, row in enumerate(report["detections"], 1):
        for occurrence in row.get("occurrences") or []:
            points = [((point["x"] * scale + border) * zoom, (point["y"] * scale + border) * zoom)
                      for point in occurrence["geometry"].get("points") or []]
            if len(points) >= 2:
                found.append((number, occurrence["geometry"]["kind"], points))
    room = unit * 2.6 * zoom  # what an outline and its casing take around a code
    boxes = [(min(x for x, _ in points) - room, min(y for _, y in points) - room,
              max(x for x, _ in points) + room, max(y for _, y in points) + room) for _, _, points in found]
    tags = []
    for at, (number, kind, points) in enumerate(found):
        line = kind != "quad" or len(points) != 4
        if not line:
            cx, cy = sum(x for x, _ in points) / 4, sum(y for _, y in points) / 4
            points = [(x + math.copysign(unit * 1.6 * zoom, x - cx), y + math.copysign(unit * 1.6 * zoom, y - cy))
                      for x, y in points]
            points.append(points[0])
        _stroke(draw, points, unit * zoom)
        taken = [(x - edge, y - edge, x + edge, y + edge) for _, x, y in tags]
        taken += [box for other, box in enumerate(boxes) if other != at or line]
        # A barcode is read with the empty margin beside its last bar: its number leaves that margin free,
        # or comes closer when another code stands there.
        for away in (2.7, 1.6):
            places = _tag_places(points, edge, canvas.size, away)
            free = [place for place in places if not _covers(place, edge, taken)]
            if free:
                break
        tags.append((number, *min(free or places, key=lambda place: _detail(canvas, place, edge))))
    for number, x, y in tags:
        draw.rounded_rectangle((x - edge, y - edge, x + edge, y + edge), half * 0.6, "white")
        draw.rounded_rectangle((x - half, y - half, x + half, y + half), half * 0.45, (91, 43, 255))
        draw.text((x, y), str(number), fill="white", font=font, anchor="mm")
    buffer = io.BytesIO()
    canvas.resize(image.size, Image.Resampling.LANCZOS).save(buffer, format="WEBP", quality=88)
    return buffer.getvalue()
