"""The packed node in a real ComfyUI server, used the way a person uses it.

  python server_acceptance.py --comfyui DIR --archive node.zip --images DIR --out DIR [--gallery]

DIR is a ComfyUI checkout whose requirements, and the node's requirements.txt, are installed in the
Python that runs this program, with Playwright and its Chromium. The archive is what `comfy node
pack` writes, so the test installs exactly what the Comfy Registry serves. IMAGES holds
mixed-code128-qr.png, comfyui-sola.png and comfyui-forma.png.

First through the server's API: the node, its templates, its thumbnails and its help page are
served, with the names and the help page of each language; an image with a QR code and a Code 128, an image with no code, a file that is not an image
and a file that is missing each give the exact answer. Then in the interface: each template is
opened, run and read on the node itself. With --gallery the templates are opened from the template
browser and run with the Run button, and the pictures are kept; without it, for an older interface,
they are loaded and queued through the page's own `app` object.
"""
import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
import uuid
import zipfile

PACK = "qrcode-barcode-scanner-nodes"
NODE = "QRCodeAIScanCodes"
QR, CODE128 = "https://qrc-ai.com/76xMa", "STOCK-4827"
GUIDE = "https://qrcode-ai.com/en-US/qr-code-scanner/integrations/comfyui"
MIXED = f"image 1: 2 found: qr_code {QR!r}, code128 {CODE128!r}"
TEMPLATES = {
    "verify-a-product-label": f"image 1: 1 found: code128 {CODE128!r}\nexpected {CODE128!r}: found",
    "check-a-qr-code": f"image 1: 1 found: qr_code {GUIDE!r}\nexpected {GUIDE!r}: found",
}


class Server:
    def __init__(self, comfyui, base, port, log):
        self.url = f"http://127.0.0.1:{port}"
        self.log = log
        command = [sys.executable, "main.py", "--cpu", "--listen", "127.0.0.1", "--port", str(port),
                   "--disable-auto-launch", "--base-directory", str(base),
                   "--database-url", "sqlite:///:memory:"]
        self.process = subprocess.Popen(command, cwd=comfyui, stdout=log.open("w"), stderr=subprocess.STDOUT)

    def wait(self, seconds):
        for _ in range(seconds):
            if self.process.poll() is not None:
                raise SystemExit(f"ComfyUI stopped at start:\n{self.log.read_text(errors='replace')[-4000:]}")
            try:
                return self.get("/system_stats")["system"]
            except (urllib.error.URLError, ConnectionError, TimeoutError):
                time.sleep(1)
        raise SystemExit(f"ComfyUI did not answer:\n{self.log.read_text(errors='replace')[-4000:]}")

    def open(self, path, body=None, kind="application/json"):
        request = urllib.request.Request(self.url + path, body, {"Content-Type": kind} if body else {})
        return urllib.request.urlopen(request, timeout=30)

    def get(self, path):
        with self.open(path) as answer:
            return json.load(answer)

    def upload(self, name, data):
        """What the "choose file to upload" button of Load Image sends."""
        line = uuid.uuid4().hex
        body = (f"--{line}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"{name}\"\r\n"
                "Content-Type: image/png\r\n\r\n").encode() + data + f"\r\n--{line}--\r\n".encode()
        with self.open("/upload/image", body, f"multipart/form-data; boundary={line}") as answer:
            assert json.load(answer)["name"] == name

    def run(self, prompt):
        """Queue a prompt: ("refused", errors), or (status, the text each node displays, errors)."""
        try:
            with self.open("/prompt", json.dumps({"prompt": prompt}).encode()) as answer:
                run = json.load(answer)["prompt_id"]
        except urllib.error.HTTPError as error:
            return "refused", json.load(error)["node_errors"]
        for _ in range(300):
            history = self.get(f"/history/{run}")
            if history:
                break
            time.sleep(0.2)
        status, outputs = history[run]["status"], history[run]["outputs"]
        errors = [detail for kind, detail in status["messages"] if kind == "execution_error"]
        return status["status_str"], {key: value["text"][0] for key, value in outputs.items() if "text" in value}, errors


def check(name, got, expected):
    if got != expected:
        raise SystemExit(f"FAIL {name}\n  expected {expected!r}\n  got      {got!r}")
    print(f"ok   {name}")


def scan_prompt(sample, image, profile, expected):
    """The prompt the node ships for API users, with one PreviewAny on each output to read it.

    The time limit differs from the shipped prompt's, so the node scans again: ComfyUI 0.3.75 leaves
    what a cached node displayed out of its history.
    """
    prompt = json.loads(json.dumps(sample))
    prompt["1"]["inputs"]["image"] = image
    prompt["2"]["inputs"].update(profile=profile, expected_text=expected, budget_ms=60_000)
    for slot, output in enumerate(("texts", "report_json", "matches", "count")):
        prompt[output] = {"class_type": "PreviewAny", "inputs": {"source": ["2", slot]}}
    return prompt


def through_the_api(server, pack):
    info = server.get(f"/object_info/{NODE}")[NODE]
    check("the node is registered", (info["display_name"], info["category"], info["output_name"]),
          ("Scan QR Codes and Barcodes", "image/analysis", ["texts", "report_json", "matches", "count"]))
    check("the template browser lists both workflows",
          sorted(server.get("/workflow_templates")[PACK]), sorted(TEMPLATES))
    for path in [f"/api/workflow_templates/{PACK}/{name}.{kind}" for name in TEMPLATES for kind in ("json", "jpg")] + [
            f"/extensions/{PACK}/docs/{NODE}.md", f"/extensions/{PACK}/scan-result.js"]:
        with server.open(path) as answer:
            check(f"served: {path}", (answer.status, len(answer.read()) > 200), (200, True))

    # What the interface reads to speak another language: /i18n holds the names of every pack.
    names = {path.parent.name: json.loads(path.read_text(encoding="utf-8"))
             for path in (pack / "locales").glob("*/nodeDefs.json")}
    served = {code: texts["nodeDefs"] for code, texts in server.get("/i18n").items()
              if NODE in texts.get("nodeDefs", {})}
    check("the names of the node are served in 14 languages", (len(names), served), (14, names))
    for code in sorted(names):
        for kind in ("md", "webp"):
            with server.open(f"/extensions/{PACK}/docs/{NODE}/{code}.{kind}") as answer:
                check(f"served: the help page in {code}, {kind}", answer.read(),
                      (pack / f"web/docs/{NODE}/{code}.{kind}").read_bytes())

    sample = json.loads((pack / "api/scan-mixed-fixture.json").read_text(encoding="utf-8"))
    status, shown, _ = server.run(sample)
    check("the prompt for API users, unchanged", (status, shown),
          ("success", {"2": f"{MIXED}\nexpected {CODE128!r}: found"}))
    for profile in ("fast", "frame", "full"):
        status, shown, _ = server.run(scan_prompt(sample, "mixed-code128-qr.png", profile, CODE128))
        reports = json.loads(shown.pop("report_json"))
        check(f"QR code and Code 128, {profile}", (status, shown), ("success", {
            "2": f"{MIXED}\nexpected {CODE128!r}: found", "texts": f"{QR}\n{CODE128}", "matches": "True", "count": "2"}))
        check(f"the report of that image, {profile}",
              [(row["symbology"], row["content"]["text"]) for row in reports[0]["detections"]],
              [("qr_code", QR), ("code128", CODE128)])
    _, shown, _ = server.run(scan_prompt(sample, "mixed-code128-qr.png", "fast", "STOCK-4828"))
    check("another product number", (shown["2"], shown["matches"], shown["count"]),
          (f"{MIXED}\nexpected 'STOCK-4828': not found", "False", "2"))
    status, shown, _ = server.run(scan_prompt(sample, "blank.png", "full", ""))
    check("an image with no code", (status, shown["2"], shown["texts"], shown["matches"], shown["count"]),
          ("success", "image 1: no code found", "", "False", "0"))
    status, shown, errors = server.run(scan_prompt(sample, "broken.png", "fast", ""))
    check("a file that is not an image", (status, shown, [row["node_type"] for row in errors]),
          ("error", {}, ["LoadImage"]))
    status, errors = server.run(scan_prompt(sample, "missing.png", "fast", ""))
    check("a file that is missing", (status, errors["1"]["errors"][0]["details"]),
          ("refused", "image - Invalid image file: missing.png"))


def in_the_interface(server, pack, out, gallery):
    from playwright.sync_api import sync_playwright

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 720}, device_scale_factor=1.5)
        sent, broken = [], []
        page.on("request", lambda request: sent.append(request.post_data_json)
                if request.method == "POST" and request.url.endswith("/prompt") else None)
        page.on("response", lambda answer: broken.append((answer.status, answer.url))
                if answer.status >= 400 and PACK in answer.url else None)
        page.goto(server.url, wait_until="domcontentloaded")
        page.wait_for_function("window.app && window.app.graph && window.app.extensionManager", timeout=120_000)
        page.wait_for_timeout(5000)

        def result(previous=None):
            """The text in the box on the node, once it differs from PREVIOUS."""
            box = page.get_by_label("Scan result")
            for _ in range(150):
                if box.count() and box.first.input_value() not in ("", previous):
                    return box.first.input_value()
                page.wait_for_timeout(200)
            page.screenshot(path=str(out / "no-result.png"))
            raise SystemExit("FAIL no result on the node: see no-result.png")

        for name, expected in TEMPLATES.items():
            if gallery:
                page.evaluate("window.app.extensionManager.command.execute('Comfy.BrowseTemplates')")
                page.get_by_text(PACK, exact=True).first.click()
                page.wait_for_timeout(2000)
                page.screenshot(path=str(out / "templates.png"))
                page.get_by_text(name).last.click()
            else:
                workflow = json.loads((pack / f"example_workflows/{name}.json").read_text(encoding="utf-8"))
                page.evaluate("async (workflow) => { await window.app.loadGraphData(workflow) }", workflow)
            page.wait_for_function(
                "(name) => window.app.graph._nodes.some((node) => node.type === name)", arg=NODE, timeout=30_000)
            page.wait_for_timeout(2000)

            def queue():
                if gallery:
                    page.get_by_role("button", name="Run", exact=True).first.click()
                else:
                    page.evaluate("window.app.queuePrompt(0)")

            queue()
            first = result()
            check(f"{name}: the node shows its result", first, expected)
            inputs = next(node["inputs"] for node in sent[-1]["prompt"].values() if node["class_type"] == NODE)
            check(f"{name}: the box is not sent to the server", sorted(inputs),
                  ["budget_ms", "expected_text", "image", "profile"])
            saved = page.evaluate(
                "(name) => window.app.graph.serialize().nodes.find((node) => node.type === name).widgets_values", NODE)
            check(f"{name}: the box is not saved with the workflow", len(saved), 3)
            # The minimap covers the corner of the canvas; close it as a person would.
            if gallery:
                page.evaluate("""() => { const setting = window.app.extensionManager.setting;
                                         if (setting.get('Comfy.Minimap.Visible')) setting.set('Comfy.Minimap.Visible', false) }""")
            page.wait_for_timeout(6000)  # the "job completed" notice leaves
            page.screenshot(path=str(out / f"{name}.png"))
            page.evaluate("""(name) => { const node = window.app.graph._nodes.find((node) => node.type === name);
                                         node.widgets.find((widget) => widget.name === 'expected_text').value = 'STOCK-4828' }""", NODE)
            queue()
            check(f"{name}: another expected text", result(first).splitlines()[-1], "expected 'STOCK-4828': not found")
        check("every file of the pack loads", broken, [])
        browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--comfyui", type=pathlib.Path, required=True)
    parser.add_argument("--archive", type=pathlib.Path, required=True)
    parser.add_argument("--images", type=pathlib.Path, required=True)
    parser.add_argument("--out", type=pathlib.Path, required=True)
    parser.add_argument("--port", type=int, default=8288)
    parser.add_argument("--gallery", action="store_true")
    options = parser.parse_args()
    from PIL import Image

    out = options.out.resolve()
    base = out / "base"
    shutil.rmtree(base, ignore_errors=True)
    pack = base / "custom_nodes" / PACK
    pack.mkdir(parents=True)
    (base / "input").mkdir()
    zipfile.ZipFile(options.archive).extractall(pack)
    server = Server(options.comfyui.resolve(), base, options.port, out / "server.log")
    try:
        system = server.wait(300)
        print(f"ComfyUI {system.get('comfyui_version')}, Python {sys.version.split()[0]}, {system['os']}")
        for name in ("mixed-code128-qr.png", "comfyui-sola.png", "comfyui-forma.png"):
            server.upload(name, (options.images / name).read_bytes())
        Image.new("RGB", (640, 480), "white").save(out / "blank.png")
        server.upload("blank.png", (out / "blank.png").read_bytes())
        server.upload("broken.png", b"this is not an image")
        through_the_api(server, pack)
        in_the_interface(server, pack, out, options.gallery)
    finally:
        server.process.terminate()
        server.process.wait(30)
    log = (out / "server.log").read_text(errors="replace")
    check("the server imported the node", "IMPORT FAILED" in log, False)
    print("the packed node passed in a real ComfyUI server")


if __name__ == "__main__":
    os.environ.setdefault("PYTHONUTF8", "1")
    main()
