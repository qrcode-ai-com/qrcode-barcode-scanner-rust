"""update-pen.py against a stand-in for CodePen's API and for the site. Nothing leaves the machine.

    python3 examples/codepen/test/test_update_pen.py
"""
import contextlib
import http.server
import importlib.util
import io
import json
import os
import pathlib
import threading
import unittest
from unittest import mock

FOLDER = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("update_pen", FOLDER / "update-pen.py")
update_pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(update_pen)
KEY = "cp_user_not_a_real_key"


class CodePen(http.server.BaseHTTPRequestHandler):
    def answer(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def handle_one(self):
        pen, size = self.server.pen, int(self.headers.get("Content-Length") or 0)
        body = json.loads(self.rfile.read(size)) if size else None
        self.server.asked.append((self.command, self.path, body))
        if self.headers["Authorization"] != f"Bearer {KEY}":
            return self.answer(401, {"error": "invalid or missing API key"})
        if self.command == "GET" and self.path.endswith("/files"):
            return self.answer(200, [{"path": f"/{name}", "content": text} for name, text in self.server.files.items()])
        if self.command == "PUT":
            if body["expected_version_id"] != pen["saved_version"]["id"] or self.server.moved:
                return self.answer(409, {"code": "CONFLICT", "message": "the head has moved"})
            if not body["dry_run"]:
                self.server.files.update({one["path"]: one["content"] for one in body["files"]})
                pen["saved_version"] = {"id": "v2"}
            return self.answer(200, {"pen": pen, "version": {}, "build": {"status": "Success", "errors": []}})
        if self.command == "PATCH":
            pen.update(body)
        return self.answer(200, pen)

    do_GET = do_PUT = do_PATCH = handle_one

    def log_message(self, *_):
        pass


class UpdatePen(unittest.TestCase):
    def setUp(self):
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), CodePen)
        self.server.asked, self.server.moved = [], False
        self.server.files = {name: "an older text" for name in update_pen.FILES}
        self.server.pen = {"editor": "V2", "access": "Public", "saved_version": {"id": "v1"}, "title": "old", "description": "old",
                           "tags": ["old"], "urls": {"editor": "https://codepen.io/editor/x", "preview": "https://preview.example/x"}}
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)

    def run_it(self, *arguments, key=KEY, missing=()):
        said = io.StringIO()
        environment = {"CODEPEN_API": f"http://127.0.0.1:{self.server.server_port}", "CODEPEN_API_KEY": key}
        with mock.patch.dict(os.environ, environment), mock.patch("sys.argv", ["update-pen.py", *arguments]), \
                mock.patch.object(update_pen, "missing_pictures", lambda: list(missing)), \
                contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
            try:
                code = update_pen.main()
            except SystemExit as stop:
                code, _ = stop.code, said.write(str(stop.code))
        self.assertNotIn(KEY, said.getvalue())
        return code, said.getvalue()

    def writes(self):
        return [method for method, _, _ in self.server.asked if method != "GET"]

    def test_the_default_only_reads(self):
        code, said = self.run_it()
        self.assertEqual((code, self.writes()), (1, []))
        self.assertIn("differs  script.js: other text", said)

    def test_publish_writes_the_three_files_and_the_texts_then_agrees(self):
        code, said = self.run_it("--publish")
        self.assertEqual((code, self.writes()), (0, ["PUT", "PATCH"]))
        self.assertIn("saved    https://codepen.io/editor/x", said)
        self.assertEqual(self.server.files, {name: (FOLDER / name).read_text(encoding="utf-8") for name in update_pen.FILES})
        self.assertEqual(self.server.pen["tags"], update_pen.TAGS)
        self.assertEqual(self.run_it()[0], 0)

    def test_try_saves_nothing(self):
        code, said = self.run_it("--try")
        self.assertEqual((code, self.writes()), (0, ["PUT"]))
        self.assertIn("nothing was saved", said)
        self.assertEqual(self.server.files["script.js"], "an older text")

    def test_publish_waits_for_the_pictures(self):
        code, said = self.run_it("--publish", missing=["https://site.example/scenes/parcel.jpg"])
        self.assertEqual((code, self.writes()), (1, []))
        self.assertIn("pages.yml", said)

    def test_a_pen_saved_in_between_is_not_overwritten(self):
        self.server.moved = True
        code, said = self.run_it("--publish")
        self.assertIn("HTTP 409", code)
        self.assertEqual(self.server.files["script.js"], "an older text")

    def test_a_refused_key_and_no_key(self):
        self.assertIn("HTTP 401", self.run_it(key="cp_user_other")[0])
        self.assertIn("CODEPEN_API_KEY", self.run_it(key="")[0])


if __name__ == "__main__":
    unittest.main()
