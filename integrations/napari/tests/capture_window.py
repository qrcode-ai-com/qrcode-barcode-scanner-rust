"""Open a napari window, scan an image with the plugin's dock widget and save the window.

  python capture_window.py --out FILE.png [--scene NAME] [--theme dark|light] [--size WIDTHxHEIGHT]

The workflow integration-python-hosts runs it under a virtual display (xvfb) with a pinned PyQt6, in
a new environment holding the plugin's built wheel and napari. It does what a person does: opens the
image file in napari, adds the plugin's widget the way the Plugins menu does, sets the `full`
profile and presses Run. It fails unless the scan outlined exactly the codes of the image in a new
shapes layer, each labelled with its format and text. It then writes a PNG of the whole window
(canvas, layer list, the plugin's form and napari's notification) and prints its size and SHA-256.

The image is the mixed sample, or with --scene a photo of docs/assets/scenes, whose codes
scenes.json gives. The pictures of the README are `--scene skincare --size 1440x800` in the two
themes. For a scene the window also shows napari's own features table on the new layer, and the
canvas is zoomed to the photo's whole height around its codes, as a scroll and a drag do.

After the picture it opens two more files the same way: an image with no code, which must add no
layer, and a broken PNG, which napari must refuse. Then it presses Run on what the plugin cannot
scan: a stack, a window that holds only a points layer, and an empty window. Each must give one
warning that says what to do, and no error. It sends nothing anywhere.
"""
import argparse
import hashlib
import json
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

PLUGIN = "napari-qrcode-barcode-scanner"
WIDGET = "Scan QR codes and barcodes"
REPOSITORY = pathlib.Path(__file__).resolve().parents[3]
SAMPLE = REPOSITORY / "fixtures" / "symbology" / "mixed-code128-qr.png"
SAMPLE_CODES = [("qr_code", "https://qrc-ai.com/76xMa"), ("code128", "STOCK-4827")]
SCENES = REPOSITORY / "docs" / "assets" / "scenes"


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--out", type=pathlib.Path, required=True)
    parser.add_argument("--scene", help="a photo named in scenes.json, instead of the mixed sample")
    parser.add_argument("--scenes", type=pathlib.Path, default=SCENES, help="the folder of scenes.json")
    parser.add_argument("--theme", choices=("dark", "light"), default="dark", help="napari's theme")
    parser.add_argument("--size", default="1440x900", help="the window's size, WIDTHxHEIGHT")
    args = parser.parse_args(argv)
    width, height = (int(part) for part in args.size.split("x"))
    source, codes_of_source = SAMPLE, SAMPLE_CODES
    if args.scene:
        scenes = json.loads((args.scenes / "scenes.json").read_text(encoding="utf-8"))["scenes"]
        scene = next(entry for entry in scenes if entry["name"] == args.scene)
        source = args.scenes / scene["image"]["file"]
        codes_of_source = [(code["symbology"], code["text"]) for code in scene["codes"]]

    import napari
    from napari_qrcode_barcode_scanner._widget import format_name
    from napari.utils.notifications import NotificationSeverity, notification_manager
    from qtpy.QtCore import Qt
    from qtpy.QtTest import QTest

    expected = [f"{format_name(symbology)}: {text}" for symbology, text in codes_of_source]
    viewer = napari.Viewer(title="napari: QR Code & Barcode Scanner", show=True)
    viewer.theme = args.theme
    try:
        viewer.window.resize(width, height)
        dock, form = viewer.window.add_plugin_dock_widget(PLUGIN, WIDGET)
        # Wide enough to read the widget's title, as a drag of its edge does.
        viewer.window._qt_window.resizeDocks([dock], [300], Qt.Orientation.Horizontal)

        def scan(path):
            """Open a file, choose it in the form, press Run: the codes layer or None, and the message."""
            [image] = viewer.open(path, plugin="napari")
            form.image.value = image
            form.call_button.native.click()
            QTest.qWait(1500)  # napari's notification slides in
            name = f"{image.name} codes"
            message = notification_manager.records[-1].message if notification_manager.records else None
            return image, viewer.layers[name] if name in viewer.layers else None, message

        form.profile.value = "full"
        image, codes, message = scan(source)
        found = [] if codes is None else [str(label) for label in codes.text.values]
        count = "1 code" if len(expected) == 1 else f"{len(expected)} codes"
        want = f"{image.name}: {count} found. " + "; ".join(expected)
        if found != expected or len(codes.data) != len(expected) or message != want:
            print(f"capture: the scan labelled {found} and said {message!r}, want {expected} and {want!r}",
                  file=sys.stderr)
            return 1
        viewer.layers.selection.active = image
        viewer.reset_view()
        if args.scene:
            # napari's own table of the codes layer: format and text of each code.
            viewer.layers.selection.active = codes
            table, _ = viewer.window.add_plugin_dock_widget("napari", "Features table widget")
            QTest.qWait(300)
            viewer.window._qt_window.resizeDocks([dock, table], [480, 480], Qt.Orientation.Horizontal)
            viewer.window._qt_window.resizeDocks([dock, table], [1, 1000], Qt.Orientation.Vertical)
            QTest.qWait(600)
            rows, columns = image.data.shape[:2]
            view_height, view_width = viewer.window._qt_viewer.canvas.size
            viewer.camera.zoom = view_height / rows
            half = min(view_width / viewer.camera.zoom, columns) / 2
            middle = float(np.mean([np.asarray(shape)[:, -1].mean() for shape in codes.data]))
            viewer.camera.center = (rows / 2, min(max(middle, half), columns - half))
        QTest.qWait(600)
        args.out.parent.mkdir(parents=True, exist_ok=True)
        pixels = viewer.screenshot(canvas_only=False, flash=False)
        Image.fromarray(np.asarray(pixels)[..., :3]).save(args.out, optimize=True)

        with tempfile.TemporaryDirectory() as folder:
            blank = pathlib.Path(folder) / "blank.png"
            Image.new("RGB", (320, 240), "white").save(blank)
            _, codes, message = scan(blank)
            if codes is not None or message != "blank: no QR code or barcode found.":
                print(f"capture: an image with no code gave the layer {codes} and {message!r}", file=sys.stderr)
                return 1
            broken = pathlib.Path(folder) / "broken.png"
            broken.write_bytes(source.read_bytes()[:200])
            before = [layer.name for layer in viewer.layers]
            try:
                viewer.open(broken, plugin="napari")
            except Exception as error:  # the reader's own error; its class is napari's business
                refused = type(error).__name__
            else:
                print("capture: napari opened a broken PNG", file=sys.stderr)
                return 1
            if [layer.name for layer in viewer.layers] != before:
                print("capture: a broken PNG changed the layer list", file=sys.stderr)
                return 1

        def run_on_a_mistake():
            """Press Run and give what napari recorded for that press alone."""
            notification_manager.records.clear()
            form.call_button.native.click()
            QTest.qWait(500)
            return [(record.severity, record.message) for record in notification_manager.records]

        stack = viewer.add_image(np.zeros((3, 64, 64), np.uint8), name="stack")
        form.image.value = stack
        mistakes = {"a stack": run_on_a_mistake()}
        viewer.layers.clear()
        viewer.add_points(np.zeros((3, 2)), name="spots")
        mistakes["a points layer alone"] = run_on_a_mistake()
        viewer.layers.clear()
        mistakes["an empty window"] = run_on_a_mistake()
        nothing = "Open or select an image layer to scan."
        answers = {"a stack": "Right-click the layer, then Split Stack: the scanner reads 2D images, "
                              "and 'stack' has 3 dimensions.",
                   "a points layer alone": nothing, "an empty window": nothing}
        for what, answer in answers.items():
            if mistakes[what] != [(NotificationSeverity.WARNING, answer)]:
                print(f"capture: Run on {what} gave {mistakes[what]}, want one warning {answer!r}", file=sys.stderr)
                return 1
    finally:
        viewer.close()
    data = args.out.read_bytes()
    with Image.open(args.out) as saved:
        print(f"capture: {args.out} {saved.width}x{saved.height}, sha256 {hashlib.sha256(data).hexdigest()}, "
              f"napari {napari.__version__}, labelled {found}")
    print(f"capture: an image with no code added no layer; a broken PNG was refused by napari ({refused})")
    print(f"capture: Run on {', '.join(answers)} gave one warning each and no error")
    return 0


if __name__ == "__main__":
    sys.exit(main())
