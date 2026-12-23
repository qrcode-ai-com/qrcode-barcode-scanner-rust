#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Tell the search engines that use IndexNow (Bing and others) which pages of the publisher site to read again.

Run it after the site is public. It reads the public sitemap and the public key file, then sends the
addresses in one request. Without --send it only prints them. The key is public by design: it proves
that the request comes from someone who can write to the site.
"""
import argparse
import json
import pathlib
import re
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
ENDPOINT = "https://api.indexnow.org/indexnow"
AGENT = {"User-Agent": "qrcode-barcode-scanner-site"}


def read(url):
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=30) as answer:
            return answer.read().decode()
    except urllib.error.HTTPError as refusal:
        sys.exit(f"{url} answers {refusal.code}: publish the site first")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--send", action="store_true", help="send the addresses")
    options = parser.parse_args()
    config = json.loads((ROOT / "distribution/publisher/site.json").read_text())
    origin, key = config["origin"], config["index_now"]
    if read(f"{origin}/{key}.txt") != key:
        sys.exit(f"{origin}/{key}.txt does not hold the key of site.json")
    pages = re.findall(r"<loc>([^<]+)</loc>", read(f"{origin}/sitemap.xml"))
    if not pages or not all(page.startswith(f"{origin}/") for page in pages):
        sys.exit("the public sitemap names no page of this site")
    print(*pages, sep="\n")
    if not options.send:
        return 0
    body = json.dumps({"host": origin.removeprefix("https://"), "key": key, "urlList": pages}).encode()
    request = urllib.request.Request(ENDPOINT, body, {**AGENT, "Content-Type": "application/json; charset=utf-8"})
    try:
        with urllib.request.urlopen(request, timeout=30) as answer:
            status = answer.status
    except urllib.error.HTTPError as refusal:
        sys.exit(f"IndexNow answered {refusal.code}")
    print(f"IndexNow answered {status}: {'received' if status == 200 else 'received, the key is being checked'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
