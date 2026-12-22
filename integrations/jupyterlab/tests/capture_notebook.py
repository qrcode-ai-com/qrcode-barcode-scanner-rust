#!/usr/bin/env python3
"""Take the picture of the README: the scan panel beside a notebook that uses what it read.

  python capture_notebook.py OUT_DIR [--only light|dark]

Run it with the Python of an environment that holds JupyterLab, pandas and the extension
(`pip install jupyterlab pandas jupyterlab-qrcode-barcode-scanner`), after `npm ci` in
tests/wasm-browser, which brings Playwright; it drives the installed Chrome (QRSCAN_BROWSER_CHANNEL,
default chrome). It starts JupyterLab on a small folder: the market photo of docs/assets/scenes, a
list of the stall and a notebook. capture-notebook.mjs then runs the notebook, right-clicks the photo
in the file browser, chooses "Scan for QR codes and barcodes", moves the panel beside the notebook
and saves scanner-panel-light.png and scanner-panel-dark.png. It fails unless the panel lists exactly
the codes that scenes.json gives for the photo, and the notebook's table shows the three of its list.
"""
import argparse
import json
import pathlib
import shutil
import sys
import tempfile

from lab_acceptance import BROWSER, CHANNEL, ROOT, running_lab, step

HERE = pathlib.Path(__file__).resolve().parent
SCENES = ROOT / "docs" / "assets" / "scenes"
SCENE, PHOTO = "market", "market-table.jpg"

# In-store numbers: they name no real product.
STALL = """code,item,price,status
2400612002399,Lemons,2.10,11 nets left
2400612002405,Limes,2.40,18 punnets left
CRATE-07,Basil,1.80,24 bunches left
CRATE-08,Mint,1.80,9 bunches left
48120612,Receipt of 12 June,14.50,paid
"""
SCANNED = ["2400612002405", "CRATE-07", "48120612"]


def cell(number, kind, *lines):
    code = {"execution_count": None, "outputs": []} if kind == "code" else {}
    return {"cell_type": kind, "id": f"cell-{number}", "metadata": {}, "source": "\n".join(lines), **code}


NOTEBOOK = {
    "cells": [
        cell(1, "markdown", "# Saturday market", "Scan the photo, then look its codes up in the list of the stall."),
        cell(2, "code", "from IPython.display import Image", f"Image('{PHOTO}', width=570)"),
        cell(3, "code", "import pandas as pd", "# copied from the scan panel", f"codes = {SCANNED}",
             "stall = pd.read_csv('stall.csv', dtype={'code': str})", "stall[stall.code.isin(codes)]"),
    ],
    "metadata": {"kernelspec": {"display_name": "Python 3 (ipykernel)", "language": "python", "name": "python3"}},
    "nbformat": 4, "nbformat_minor": 5,
}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("out", type=pathlib.Path)
    parser.add_argument("--scenes", type=pathlib.Path, default=SCENES, help="the folder of scenes.json")
    parser.add_argument("--only", choices=("light", "dark"))
    args = parser.parse_args(argv)
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    scenes = json.loads((args.scenes / "scenes.json").read_text(encoding="utf-8"))["scenes"]
    scene = next(entry for entry in scenes if entry["name"] == SCENE)
    source = args.scenes / scene["image"]["file"]
    with tempfile.TemporaryDirectory(prefix="qrscan-jupyterlab-") as temp:
        root = pathlib.Path(temp) / "market"
        root.mkdir()
        shutil.copyfile(source, root / PHOTO)
        (root / "stall.csv").write_text(STALL, encoding="utf-8")
        (root / "saturday-market.ipynb").write_text(json.dumps(NOTEBOOK), encoding="utf-8")
        expected = root.parent / "expected.json"
        expected.write_text(json.dumps({
            "panel": sorted(f"{entry['symbology']} {entry['text']}" for entry in scene["codes"]), "table": SCANNED,
        }), encoding="utf-8")
        with running_lab(root, pathlib.Path(temp)) as base:
            for theme in [args.only] if args.only else ["light", "dark"]:
                step(f"the {theme} picture", [
                    "node", HERE / "capture-notebook.mjs", f"{base}/lab/tree/saturday-market.ipynb?reset", PHOTO, expected,
                    out / f"scanner-panel-{theme}.png", "--theme", theme, "--channel", CHANNEL,
                ], cwd=BROWSER)


if __name__ == "__main__":
    sys.exit(main())
