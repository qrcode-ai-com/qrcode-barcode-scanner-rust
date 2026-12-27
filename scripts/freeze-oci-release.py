#!/usr/bin/env python3
"""Freeze a qualified container image build as the record its publisher checks.

`distribution-checks.yml` builds and judges the image on `main`. This script reads that run
and its two artifacts, writes `distribution/docker/vX.Y.Z/release-X.Y.Z.json`, copies the
publisher of the previous version onto it, and points `oci-publish.yml` and its guard at both.
It uploads nothing: the `oci-vX.Y.Z` tag and its environment do (RELEASING.md).

    python3 scripts/freeze-oci-release.py --version X.Y.Z --previous A.B.C --run RUN
    python3 scripts/freeze-oci-release.py --version A.B.C --run RUN --compare
    python3 scripts/freeze-oci-release.py --self-test

Add `--security` when the version repairs a vulnerability: Artifact Hub then marks it as a security update.

A tag never moves. When the run of a tag stops before it uploads anything, repair the record on
`main` and freeze it with `--attempt 2`: its tag is `oci-vX.Y.Z-r2`, and the image keeps its version.
"""

import argparse
import ast
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import time
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "qrcode-ai-com/qrcode-barcode-scanner-rust"
WORKFLOW = "distribution-checks.yml"
PUBLISH_WORKFLOW = ROOT / ".github/workflows/oci-publish.yml"
GUARD = ROOT / "scripts/check-publish-guards.py"
IMAGE = "ghcr.io/qrcode-ai-com/qrcode-barcode-scanner"
ARCHITECTURES = ("amd64", "arm64")
LISTING = "distribution/artifacthub/LISTING.md"
# What Artifact Hub reads on the index alone, for each new version. Without a category it guesses
# one from the words of the page, and put a scanner under Security.
LISTING_VALUES = {
    "io.artifacthub.package.category": "data-processing",
    "io.artifacthub.package.keywords":
        "qr-code,barcode,qr-code-reader,barcode-reader,qr-code-scanner,barcode-scanner,"
        "data-matrix,pdf417,aztec,ean-13,code-128,gs1,offline,cli,json",
}
# The page of the image names the other registries that serve it, each with the same tag.
MIRRORS_KEY = "io.artifacthub.package.alternative-locations"
MIRRORS = ("public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner",
           "registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner")
SECURITY_KEY = "io.artifacthub.package.contains-security-updates"
VERSION = re.compile(r"\d+\.\d+\.\d+")


def require(condition, message):
    if not condition:
        raise SystemExit("freeze-oci-release: " + message)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def gh(path, raw=False):
    """Read the GitHub API. A dropped connection is tried again; every digest is checked after."""
    for attempt in range(5):
        read = subprocess.run(["gh", "api", path], check=False, stdout=subprocess.PIPE)
        if read.returncode == 0:
            return read.stdout if raw else json.loads(read.stdout)
        time.sleep(3 * (attempt + 1))
    raise SystemExit("freeze-oci-release: GitHub did not answer for " + path)


def folder(version):
    return ROOT / "distribution/docker" / f"v{version}"


def at_commit(commit, path):
    return subprocess.run(
        ["git", "show", f"{commit}:{path}"], cwd=ROOT, check=True, stdout=subprocess.PIPE
    ).stdout


def qualified_run(run_id):
    run = gh(f"repos/{REPOSITORY}/actions/runs/{run_id}")
    require(run["path"].endswith("/" + WORKFLOW), "the run is not a " + WORKFLOW + " run")
    require(run["conclusion"] == "success", "the run did not succeed")
    require(run["head_branch"] == "main" and run["event"] == "workflow_dispatch",
            "the run is not a dispatch on main")
    return run


def read_artifact(run_id, name, architecture, commit, version):
    listed = gh(f"repos/{REPOSITORY}/actions/runs/{run_id}/artifacts")["artifacts"]
    found = [a for a in listed if a["name"] == f"{name}-{architecture}"]
    require(len(found) == 1, f"{name}-{architecture} is not one artifact of the run")
    data = gh(f"repos/{REPOSITORY}/actions/artifacts/{found[0]['id']}/zip", raw=True)
    digest = "sha256:" + sha256(data)
    require(digest == found[0]["digest"], "the artifact differs from the digest GitHub lists")
    with tempfile.TemporaryFile() as handle:
        handle.write(data)
        with zipfile.ZipFile(handle) as archive:
            files = {entry: archive.read(entry) for entry in sorted(archive.namelist())}
    candidate, consumer, scan = (
        json.loads(files[entry]) for entry in ("candidate-bom.json", "consumer.json", "scan.json")
    )
    require(candidate["version"] == version and candidate["architecture"] == architecture,
            "the candidate names another version or architecture")
    require(candidate["packaging_revision"] == commit == consumer["packaging_revision"],
            "the image was not packaged at the run's commit")
    require(consumer["result"] == "PASS" and consumer["execution"] == "native-daemon",
            "the consumer receipt is not a native pass")
    require(scan["result"] == "PASS" and scan["problems"] == [] and scan["findings"]["total"] == 0,
            "the scan receipt is not a pass with zero findings")
    require(len({r["image_id"] for r in (candidate, consumer, scan)}) == 1,
            "the receipts name different images")
    record = {
        "id": found[0]["id"],
        "name": found[0]["name"],
        "official_zip_digest": digest,
        "files": {entry: sha256(content) for entry, content in files.items()},
        "archive_sha256": sha256(files["image.tar.gz"]),
        "image_id": candidate["image_id"],
        "config_size": candidate["config_size"],
        "raw_layers": [{k: layer[k] for k in ("digest", "size")} for layer in candidate["raw_layers"]],
        "binary_sha256": candidate["binary_sha256"],
        "consumer_case_exits": [case["exit"] for case in consumer["cases"]],
        "truth_profiles": consumer["truth_profiles"],
    }
    inspected = json.loads(files["image-inspect.json"])
    image = inspected[0] if isinstance(inspected, list) else inspected
    return record, candidate, image["Created"], image["Config"]["Labels"]


def tag_name(version, attempt=1):
    return f"oci-v{version}" + (f"-r{attempt}" if attempt > 1 else "")


def listing_values(version, inherited, security):
    """The annotations of the index of VERSION, from those INHERITED from the version before. A version says for
    itself whether it repairs a vulnerability: that word is never inherited."""
    values = {key: value for key, value in inherited.items() if key != SECURITY_KEY}
    values |= LISTING_VALUES | {MIRRORS_KEY: ",".join(f"{mirror}:{version}" for mirror in MIRRORS)}
    return values | ({SECURITY_KEY: "true"} if security else {})


def build_record(version, run_id, template, inherited, tag):
    commit = qualified_run(run_id)["head_sha"]
    name = "qrscan-oci" + version.replace(".", "")
    read = {a: read_artifact(run_id, name, a, commit, version) for a in ARCHITECTURES}
    engine = {candidate["engine_source"] for _, candidate, _, _ in read.values()}
    sources = {json.dumps(c["source_file_sha256"], sort_keys=True) for _, c, _, _ in read.values()}
    require(len(engine) == 1 and len(sources) == 1, "the two builds used different sources")
    engine = engine.pop()
    files = [entry.replace("v" + template["version"], "v" + version)
             for entry in template["source_file_sha256"]]
    # The Dockerfile holds the texts: the index says what the labels of both images say.
    texts = [{key: labels.get(key) for key in template["annotations"]}
             for _, _, _, labels in read.values()]
    require(texts[0] == texts[1] and all(texts[0].values()),
            "the two images do not carry the same labels")
    annotations = texts[0] | {
        "org.opencontainers.image.documentation":
            f"https://github.com/{REPOSITORY}/tree/main/distribution/docker/v{version}",
        "org.opencontainers.image.revision": engine,
        "org.opencontainers.image.version": version,
    }
    listing = inherited | annotations | {
        "io.artifacthub.package.license": annotations["org.opencontainers.image.licenses"],
        "io.artifacthub.package.readme-url":
            f"https://raw.githubusercontent.com/{REPOSITORY}/{commit}/{LISTING}",
        # The index is never dated before one of its members.
        "org.opencontainers.image.created": max(created for _, _, created, _ in read.values()),
    }
    return {
        "schema": 1,
        "version": version,
        "tag": tag,
        "repository": REPOSITORY,
        "image": IMAGE,
        "engine_source": engine,
        "producer_source": commit,
        "producer_run": run_id,
        "producer_workflow": WORKFLOW,
        "image_packaging_revision": commit,
        "annotations": annotations,
        "index_annotations": listing,
        "artifacts": {a: read[a][0] for a in ARCHITECTURES},
        "source_file_sha256": {entry: sha256(at_commit(commit, entry)) for entry in files},
    }


def next_patch(version):
    major, minor, patch = version.split(".")
    return f"{major}.{minor}.{int(patch) + 1}"


def replaced(text, pairs, where):
    for old, new in pairs:
        require(old in text, f"{where} no longer holds {old}")
        text = text.replace(old, new)
    return text


def publisher(text, record, digest, template, previous_digest):
    """The previous publisher, on this record. Its refusal cases move with the versions."""
    version, previous = record["version"], template["version"]
    quoted = '"{}"'.format
    text = text.replace(template["tag"] + '"', tag_name(previous) + '"')
    # The refusal cases name the version before and the next patch: moved first, through marks.
    before = re.search(r'"refs/tags/oci-v(\d+\.\d+\.\d+)",\n\s+"refs/tags/oci-v'
                       + re.escape(next_patch(previous)), text)
    require(before, "the previous publisher has no refusal cases to move")
    text = replaced(
        text,
        [(before.group(1), "@BEFORE@"), (next_patch(previous), "@NEXT@"), (previous, version),
         ("@BEFORE@", previous), ("@NEXT@", next_patch(version)),
         (previous_digest, digest),
         (template["engine_source"], record["engine_source"]),
         (template["producer_source"], record["producer_source"]),
         (str(template["producer_run"]), str(record["producer_run"]))],
        "the previous publisher",
    )
    text = replaced(text, [(tag_name(version) + '"', record["tag"] + '"')], "the previous publisher")
    # The publisher names the license it accepts, on the image and on the listing.
    licenses = "org.opencontainers.image.licenses"
    text = replaced(text, [(quoted(template["annotations"][licenses]),
                            quoted(record["annotations"][licenses]))], "the previous publisher")
    # The publisher accepts the listing keys it names, and no other.
    keywords = '    "io.artifacthub.package.keywords",\n'
    now, then = set(record["index_annotations"]), set(template["index_annotations"])
    text = replaced(text, [(keywords, keywords + "".join(f'    "{key}",\n' for key in sorted(now - then)))],
                    "the previous publisher")
    return replaced(text, [(f'    "{key}",\n', "") for key in sorted(then - now)], "the previous publisher")


def retarget(path, record, template):
    pairs = [("v" + template["version"], "v" + record["version"]),
             (str(template["producer_run"]), str(record["producer_run"])),
             (template["producer_source"], record["producer_source"])]
    pairs += [(str(template["artifacts"][a]["id"]), str(record["artifacts"][a]["id"]))
              for a in ARCHITECTURES]
    path.write_text(replaced(path.read_text(), pairs, path.name))


def dump(record):
    return json.dumps(record, indent=2, ensure_ascii=False) + "\n"


def self_test():
    """Follow the last frozen version by two invented ones, a security update then an ordinary one, without network."""
    frozen = max(ROOT.glob("distribution/docker/v*/release-*.json"),
                 key=lambda path: [int(part) for part in path.stem.removeprefix("release-").split(".")])
    template, digest = json.loads(frozen.read_text()), sha256(frozen.read_bytes())
    text = frozen.with_name("publish.py").read_text()
    for security in (True, False):
        version = next_patch(template["version"])
        listing = listing_values(version, template["index_annotations"], security)
        require(listing[MIRRORS_KEY] == f"public.ecr.aws/w6p7l2o2/qrcode-barcode-scanner:{version},"
                f"registry.gitlab.com/qrcode-ai-com/qrcode-barcode-scanner:{version}", "a mirror has another tag")
        require(listing.get(SECURITY_KEY) == ("true" if security else None), "a version inherits a security update")
        record = template | {"version": version, "tag": tag_name(version), "index_annotations": listing}
        text = publisher(text, record, sha256(dump(record).encode()), template, digest)
        [keys] = [ast.literal_eval(node.value) for node in ast.parse(text).body
                  if isinstance(node, ast.Assign) and node.targets[0].id == "LISTING_KEYS"]
        require(keys == set(listing) - set(record["annotations"]), "the publisher would refuse its own record")
        template, digest = record, sha256(dump(record).encode())
    print("self-test: ok (a security update, then an ordinary version)")


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--version", required=True)
    parser.add_argument("--previous", help="the last frozen version, whose publisher is copied")
    parser.add_argument("--run", required=True, type=int, help="the distribution-checks run")
    parser.add_argument("--attempt", type=int, default=1,
                        help="2 or more when an earlier tag of this version uploaded nothing")
    parser.add_argument("--security", action="store_true",
                        help="this version repairs a vulnerability, and its page says so")
    parser.add_argument("--compare", action="store_true",
                        help="rebuild a frozen record and compare it, writing nothing")
    options = parser.parse_args()
    base = options.version if options.compare else options.previous
    for version in (options.version, base):
        require(version and VERSION.fullmatch(version), "a version is X.Y.Z")
    source = folder(base) / f"release-{base}.json"
    template = json.loads(source.read_text())
    record = build_record(options.version, options.run, template,
                          template["index_annotations"] if options.compare
                          else listing_values(options.version, template["index_annotations"], options.security),
                          template["tag"] if options.compare
                          else tag_name(options.version, options.attempt))
    if options.compare:
        require(record == template, "the rebuilt record differs from the frozen one")
        print(f"{source.relative_to(ROOT)} is what run {options.run} gives")
        return
    target = folder(options.version)
    written = dump(record)
    (target / f"release-{options.version}.json").write_text(written)
    (target / "publish.py").write_text(
        publisher((folder(base) / "publish.py").read_text(), record,
                  sha256(written.encode()), template, sha256(source.read_bytes())))
    (target / "publish.py").chmod((folder(base) / "publish.py").stat().st_mode & 0o777)
    for path in (PUBLISH_WORKFLOW, GUARD):
        retarget(path, record, template)
    # The publisher reads its own record here, not for the first time in the run of the tag.
    subprocess.run([sys.executable, target / "publish.py", "self-test"], check=True)
    print(f"froze {options.version} from run {options.run} at {record['producer_source'][:12]}")
    for architecture in ARCHITECTURES:
        artifact = record["artifacts"][architecture]
        print(f"  {architecture}: artifact {artifact['id']}, image {artifact['image_id'][:19]}")


if __name__ == "__main__":
    sys.exit(main())
