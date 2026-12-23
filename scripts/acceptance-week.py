#!/usr/bin/env python3
"""Say what a run of the destination acceptance workflow proved.

  acceptance-week.py report (--run ID | --jobs FILE)
  acceptance-week.py --self-test

`report` prints one line per job of a run of .github/workflows/destination-acceptance.yml, in one of
these states:

  passed       the package installed, scanned and uninstalled
  broken       a step failed: the line names it
  stopped      it had a machine and did not finish: its time ran out, or somebody stopped the run
  no machine   no hosted machine took the job, so it says nothing about the package
  waiting      the same, and the job is still in the queue
  running      a machine is on it
  not asked    the run did not include it

GitHub shows a job that no machine took as "cancelled", like one that somebody stopped. Its own
record tells them apart: no runner is named and no step exists. `report` reads a run at any time, so
it also answers while a job is still in the queue.

It reads the GitHub API through `gh`, with the token of the environment. Stdlib only.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys

REPOSITORY = os.environ.get("GITHUB_REPOSITORY", "qrcode-ai-com/qrcode-barcode-scanner-rust")
WORKFLOW = "destination-acceptance.yml"
REPORTER = "Report"  # the job of the workflow that runs this program
STATES = ("broken", "stopped", "no machine", "waiting", "running", "passed", "not asked")


def jobs_of(run):
    """Every job of a run, at its last attempt: a job that was run again counts once."""
    path = f"repos/{REPOSITORY}/actions/runs/{run}/jobs?filter=latest&per_page=100"
    done = subprocess.run(["gh", "api", "--paginate", "--slurp", path], capture_output=True, text=True, timeout=120)
    if done.returncode != 0:
        raise SystemExit(f"acceptance-week: gh api {path}: {done.stderr.strip()}")
    return [job for answer in json.loads(done.stdout) for job in answer["jobs"]]


def moment(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))


def classify(job, now):
    """(state, what happened) of one job of the jobs API."""
    machine = " ".join(job.get("labels") or []) or "hosted"
    if job["status"] != "completed":
        if job.get("runner_id"):
            return "running", "still running"
        minutes = int((now - moment(job["created_at"])).total_seconds() // 60)
        return "waiting", f"no {machine} machine yet, {minutes} minutes in the queue"
    if job["conclusion"] == "success":
        return "passed", ""
    if job["conclusion"] == "skipped":
        return "not asked", ""
    if not job.get("runner_id"):
        minutes = int((moment(job["completed_at"]) - moment(job["created_at"])).total_seconds() // 60)
        return "no machine", f"no {machine} machine took the job in {minutes} minutes"
    stopped = [step["name"] for step in job.get("steps") or []
               if step.get("conclusion") not in ("success", "skipped")]
    if stopped and stopped[0] == "Set up job":
        return "no machine", f"the {machine} machine did not start the job"
    where = f"at the step “{stopped[0]}”" if stopped else "outside its steps"
    if job["conclusion"] == "failure":
        return "broken", f"failed {where}"
    return "stopped", f"it did not finish: stopped {where}"


def rows(jobs, now=None):
    """One (state, job name, what happened, address) per job, the ones to read first."""
    now = now or datetime.datetime.now(datetime.timezone.utc)
    found = [(*classify(job, now), job) for job in jobs if job["name"] != REPORTER]
    # A skipped matrix keeps its expressions in its name: "PyPI package · Python ${{ matrix.python }}".
    listed = [(state, re.sub(r" · [^·]*\$\{\{.*", "", job["name"]), what, job.get("html_url") or "")
              for state, what, job in found]
    return sorted(listed, key=lambda row: (STATES.index(row[0]), row[1]))


def cell(text):
    return text.replace("|", "\\|").replace("\n", " ")


def table(listed):
    lines = ["| State | Check | What happened |", "| --- | --- | --- |"]
    for state, name, what, address in listed:
        lines.append(f"| {state} | {f'[{cell(name)}]({address})' if address else cell(name)} | {cell(what)} |")
    return "\n".join(lines)


def summary(listed):
    asked = [row for row in listed if row[0] != "not asked"]
    count = {state: sum(row[0] == state for row in asked) for state in STATES}
    head = ", ".join(f"{count[state]} {state}" for state in STATES if count[state]) or "nothing ran"
    lines = [f"### Public destinations: {head}", ""]
    if asked:
        lines += [table(asked), ""]
    if count["no machine"] or count["waiting"]:
        lines += ["A job without a machine says nothing about its package. Run that job again.", ""]
    skipped = [row[1] for row in listed if row[0] == "not asked"]
    if skipped:
        lines += ["Not asked: " + ", ".join(skipped) + ".", ""]
    return "\n".join(lines)


def report(args):
    jobs = json.load(open(args.jobs, encoding="utf-8"))["jobs"] if args.jobs else jobs_of(args.run)
    print(summary(rows(jobs)))
    return 0


# --------------------------------------------------------------------------------------- self-test

def unlisted(workflow):
    """What the workflow forgets: a consumer that Report does not wait for, or that a dispatch cannot choose."""
    text = workflow[workflow.index("\njobs:\n"):]
    jobs = re.findall(r"(?m)^  ([a-z][a-z0-9-]*):$", text)
    waited = re.search(r"(?m)^  report:\n    name: Report\n    needs:\n((?:      - .+\n)+)", text)
    choices = re.search(r"(?m)^        options:\n((?:          - .+\n)+)", workflow)
    listed = [re.findall(r"- (\S+)", found[1]) if found else [] for found in (waited, choices)]
    consumers = [job for job in jobs if job not in ("self-test", "report")]
    return ([f"Report does not wait for {job}" for job in ["self-test", *consumers] if job not in listed[0]]
            + [f"a dispatch cannot choose {job}" for job in consumers if job not in listed[1]])


def self_test():
    root = pathlib.Path(__file__).resolve().parent.parent
    workflow = (root / ".github/workflows" / WORKFLOW).read_text(encoding="utf-8")
    failures = unlisted(workflow)
    if unlisted(workflow + "\n  new-package:\n    name: New\n") != failures + [
            "Report does not wait for new-package", "a dispatch cannot choose new-package"]:
        failures.append("a consumer that nothing lists goes unseen")

    def job(name, conclusion="success", status="completed", runner=1000062846, steps=()):
        return {"name": name, "status": status, "conclusion": conclusion, "runner_id": runner,
                "labels": ["macos-15"], "html_url": "https://example.test/job",
                "created_at": "2026-12-22T07:42:15Z", "completed_at": "2026-12-22T07:58:38Z",
                "steps": [{"name": step, "conclusion": result} for step, result in steps]}

    now = moment("2026-12-22T08:42:15Z")
    failed = [("Set up job", "success"), ("Install it", "failure"), ("Close the receipt", "skipped")]
    # The record of a job no machine took is copied from a real run: cancelled, runner 0, no step.
    cases = [
        (job("a"), "passed", ""),
        (job("a", "skipped", runner=None), "not asked", ""),
        (job("a", "failure", steps=failed), "broken", "failed at the step “Install it”"),
        (job("a", "cancelled", steps=[("Set up job", "success"), ("Scan", "cancelled")]), "stopped",
         "it did not finish: stopped at the step “Scan”"),
        (job("a", "cancelled", runner=0), "no machine", "no macos-15 machine took the job in 16 minutes"),
        (job("a", "failure", runner=0), "no machine", "no macos-15 machine took the job in 16 minutes"),
        (job("a", "failure", steps=[("Set up job", "failure")]), "no machine", "the macos-15 machine did not start the job"),
        (job("a", None, "queued", runner=0), "waiting", "no macos-15 machine yet, 60 minutes in the queue"),
        (job("a", None, "in_progress"), "running", "still running"),
    ]
    for given, state, what in cases:
        if classify(given, now) != (state, what):
            failures.append(f"{given['status']}/{given['conclusion']}: {classify(given, now)}, want {(state, what)}")

    passed, broken = job("npm"), job("Homebrew | tap", "failure", steps=failed)
    absent = job("macOS", "cancelled", runner=0)
    skipped = job("MCP adapter · Node.js ${{ matrix.node }} · ${{ matrix.host.runner }}", "skipped", runner=None)
    reporter = job("Report", None, "in_progress")
    listed = rows([passed, skipped, absent, broken, reporter], now)
    if [row[0] for row in listed] != ["broken", "no machine", "passed", "not asked"]:
        failures.append(f"order: {listed}")
    text = summary(listed)
    for needle in ("1 broken, 1 no machine, 1 passed", "Homebrew \\| tap", "Not asked: MCP adapter.",
                   "says nothing about its package"):
        if needle not in text:
            failures.append(f"summary: {needle!r} is missing")
    for failure in failures:
        print(f"SELF-TEST FAILED · {failure}", file=sys.stderr)
    print(f"self-test: {'FAILED' if failures else 'ok'} ({len(cases)} job records, the summary, "
          "the jobs of the workflow)")
    return 1 if failures else 0


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if argv == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("report", help="print the state of each job of a run")
    source = one.add_mutually_exclusive_group(required=True)
    source.add_argument("--run", help="the run's number")
    source.add_argument("--jobs", help="a saved answer of the jobs API")
    args = parser.parse_args(argv)
    return report(args)


if __name__ == "__main__":
    sys.exit(main())
