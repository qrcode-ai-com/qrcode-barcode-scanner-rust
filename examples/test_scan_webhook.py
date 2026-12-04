# SPDX-License-Identifier: MIT
"""Exercise the documented scanner-to-HTTP pipeline using the mixed public fixture."""

import contextlib
import hashlib
import hmac
import http.server
import io
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import threading
import unittest
from unittest.mock import patch

import scan_webhook


ROOT = Path(__file__).resolve().parents[1]
SAMPLE = ROOT / "fixtures" / "symbology" / "mixed-code128-qr.png"


def run_example(report, arguments, environment):
    output = io.StringIO()
    with patch.object(sys, "argv", ["scan_webhook.py", *arguments]), \
            patch.object(sys, "stdin", io.StringIO(report)), \
            patch.dict(os.environ, environment, clear=True), \
            contextlib.redirect_stdout(output):
        scan_webhook.main()
    return output.getvalue()


@contextlib.contextmanager
def receiver(status=204):
    requests = []

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            body = self.rfile.read(int(self.headers["Content-Length"]))
            requests.append((self.path, self.headers, body))
            self.send_response(status)
            if status == 307:
                self.send_header("Location", "/another-receiver")
            self.end_headers()

        def log_message(self, *args):
            pass

    with contextlib.ExitStack() as stack:
        if os.environ.get("QRSCAN_TEST_SOCKETPAIR") == "1":
            # Restricted runners can still exchange full HTTP messages on a local socket pair.
            client, peer = socket.socketpair()
            stack.callback(client.close)
            stack.callback(peer.close)
            peer.settimeout(4)
            stack.enter_context(patch("http.client.HTTPConnection.connect", lambda connection: setattr(connection, "sock", client)))
            worker = threading.Thread(target=Handler, args=(peer, ("127.0.0.1", 0), None))
            port = 8000
        else:
            server = stack.enter_context(http.server.HTTPServer(("127.0.0.1", 0), Handler))
            server.timeout = 4
            worker = threading.Thread(target=server.handle_request)
            port = server.server_port
        worker.start()
        try:
            yield f"http://127.0.0.1:{port}/receive?channel=labels", requests
        finally:
            worker.join(timeout=5)


class ScanWebhookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = subprocess.check_output(
            ["qrscan", "--profile", "frame", "--budget-ms", "0", "--", str(SAMPLE)], text=True
        )

    def test_preview_ignores_configured_endpoint(self):
        with patch("socket.create_connection", side_effect=AssertionError("unexpected outbound connection")):
            output = run_example(self.report, [], {"QRSCAN_WEBHOOK_URL": "https://receiver.invalid"})
        event = json.loads(output)
        self.assertEqual(event["type"], "scan.completed")
        self.assertCountEqual(event["detections"], [{"symbology": "qr_code"}, {"symbology": "code128"}])
        self.assertNotIn("STOCK-4827", output)

    def test_scan_to_signed_json(self):
        with receiver() as (target, calls):
            run_example(self.report, ["--send", "--include-values"], {
                "QRSCAN_WEBHOOK_URL": target, "QRSCAN_WEBHOOK_SECRET": "test-key",
            })
        self.assertEqual(len(calls), 1)
        path, headers, body = calls[0]
        self.assertEqual(path, "/receive?channel=labels")
        self.assertEqual(headers["Content-Type"], "application/json")
        signature = hmac.new(b"test-key", body, hashlib.sha256).hexdigest()
        self.assertEqual(headers["X-QRScan-Signature"], "sha256=" + signature)
        event = json.loads(body)
        self.assertFalse(event["budget_exhausted"])
        self.assertCountEqual([row["content"]["text"] for row in event["detections"]],
                              ["https://qrc-ai.com/76xMa", "STOCK-4827"])

    def test_empty_and_older_reports(self):
        report = json.loads(self.report)
        report["detections"] = []
        report["trace"]["budget_exhausted"] = True
        event = json.loads(run_example(json.dumps(report), [], {}))
        self.assertEqual(event["detections"], [])
        self.assertTrue(event["budget_exhausted"])
        del report["trace"]["budget_exhausted"]
        self.assertIsNone(json.loads(run_example(json.dumps(report), [], {}))["budget_exhausted"])

    def test_redirect_is_an_error(self):
        with receiver(307) as (target, calls):
            with self.assertRaisesRegex(SystemExit, "HTTP 307"):
                run_example(self.report, ["--send"], {"QRSCAN_WEBHOOK_URL": target})
        self.assertEqual(len(calls), 1)

    def test_invalid_input_is_never_delivered(self):
        with patch("socket.create_connection", side_effect=AssertionError("unexpected outbound connection")):
            with self.assertRaisesRegex(SystemExit, "complete JSON scan report"):
                run_example("{}", ["--send"], {"QRSCAN_WEBHOOK_URL": "https://receiver.invalid"})
            with self.assertRaisesRegex(SystemExit, "HTTPS"):
                run_example(self.report, ["--send"], {"QRSCAN_WEBHOOK_URL": "http://receiver.invalid"})


if __name__ == "__main__":
    unittest.main()
