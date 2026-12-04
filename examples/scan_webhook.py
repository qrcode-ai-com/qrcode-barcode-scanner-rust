#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Turn a QR Code & Barcode Scanner JSON report on stdin into a webhook event."""

import argparse
import hashlib
import hmac
import http.client
import json
import os
import sys
import time
import uuid
from urllib.parse import urlsplit


def scan_event(report, include_values):
    if not isinstance(report["detections"], list) or not isinstance(report["trace"], dict):
        raise ValueError("invalid scanner report")
    results = []
    for detection in report["detections"]:
        item = {"symbology": detection["symbology"]}
        if include_values:
            item["content"] = detection["content"]
        results.append(item)
    return {
        "type": "scan.completed",
        "version": 1,
        "id": str(uuid.uuid4()),
        "created_at": int(time.time()),
        "scanner": report["versions"]["scanner"],
        "budget_exhausted": report["trace"].get("budget_exhausted"),
        "detections": results,
    }


def deliver(url, body, secret):
    target = urlsplit(url)
    if not target.hostname or target.username is not None or target.fragment:
        raise ValueError("use a webhook URL with a host and without user credentials or a fragment")
    if target.scheme == "https":
        transport = http.client.HTTPSConnection
    elif target.scheme == "http" and target.hostname in {"127.0.0.1", "::1"}:
        transport = http.client.HTTPConnection
    else:
        raise ValueError("use HTTPS, or HTTP to a loopback IP for local testing")

    headers = {"Content-Type": "application/json"}
    if secret:
        signature = hmac.new(secret.encode("utf-8"), body, hashlib.sha256).hexdigest()
        headers["X-QRScan-Signature"] = "sha256=" + signature
    path = target.path or "/"
    if target.query:
        path += "?" + target.query
    connection = transport(target.hostname, target.port, timeout=10)
    try:
        connection.request("POST", path, body=body, headers=headers)
        status = connection.getresponse().status
    finally:
        connection.close()
    if not 200 <= status < 300:
        raise RuntimeError(f"receiver returned HTTP {status}")
    return status


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--send", action="store_true", help="POST once to QRSCAN_WEBHOOK_URL")
    parser.add_argument("--include-values", action="store_true", help="include decoded content and raw bytes (base64)")
    args = parser.parse_args()
    try:
        event = scan_event(json.load(sys.stdin), args.include_values)
    except (ValueError, KeyError, TypeError):
        sys.exit("Expected a complete JSON scan report on stdin.")
    body = json.dumps(event, ensure_ascii=True, separators=(",", ":"), allow_nan=False).encode("utf-8")
    if not args.send:
        print(body.decode("utf-8"))
        return
    target = os.environ.get("QRSCAN_WEBHOOK_URL")
    if not target:
        sys.exit("Set QRSCAN_WEBHOOK_URL to the receiver you control.")
    try:
        status = deliver(target, body, os.environ.get("QRSCAN_WEBHOOK_SECRET"))
    except RuntimeError as error:
        sys.exit(str(error))
    except ValueError:
        sys.exit("Use a valid HTTPS webhook URL without user credentials or a fragment, or HTTP to a loopback IP.")
    except (OSError, http.client.HTTPException):
        sys.exit("Webhook delivery failed. Check the receiver and its TLS configuration.")
    print(f"Webhook received HTTP {status}.", file=sys.stderr)


if __name__ == "__main__":
    main()
