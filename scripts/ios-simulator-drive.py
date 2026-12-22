#!/usr/bin/env python3
"""Run a `flutter drive` command on an iOS simulator, with a limit and one second try.

  ios-simulator-drive.py run --udid UDID --app NAME --reports DIR --logs DIR [--limit SECONDS] -- COMMAND...
  ios-simulator-drive.py --self-test

`flutter drive` sometimes prints "Xcode build done." and then nothing more, on a hosted macOS
runner: the app never answers the driver. A try that reaches --limit is stopped with every process
it started. The log of the simulator is kept, its last lines about the app are printed, the
simulator is shut down and booted, and the command runs a second time from empty --reports.

Only silence gets a second try. A command that ends with an error has given its answer: a wrong
reading or a crash fails at once, so that a second try never turns it green.

The last line names the try that passed, or says that none did. Exit 0 when a try passed, 1 when
none did, 2 for usage. Stdlib only.
"""
import argparse
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time

NAME = "ios-simulator-drive"
TRIES = 2
LIMIT = 480
SHOWN = 60


def say(text):
    print(f"{NAME}: {text}", flush=True)


def stop(process):
    """End the command and all it started: `flutter drive` leaves children that hold the output."""
    for sign, grace in ((signal.SIGTERM, 10), (signal.SIGKILL, 10)):
        try:
            os.killpg(process.pid, sign)
        except (ProcessLookupError, PermissionError):
            pass
        try:
            process.wait(timeout=grace)
        except subprocess.TimeoutExpired:
            continue
    return process.returncode


def attempt(command, log, limit):
    """The command's exit code, or None when it reached the limit. Its output is shown and kept."""
    with open(log, "wb") as kept:
        process = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, start_new_session=True)

        def copy():
            while chunk := process.stdout.read1(65536):
                kept.write(chunk)
                kept.flush()
                sys.stdout.buffer.write(chunk)
                sys.stdout.buffer.flush()

        reader = threading.Thread(target=copy, daemon=True)
        reader.start()
        try:
            code = process.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            stop(process)
            code = None
        reader.join(timeout=10)
    return code


def simctl(*words, limit=60):
    """One simctl command: its exit code and output. It never stops the program that reports."""
    try:
        done = subprocess.run(["xcrun", "simctl", *words], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=limit)
        return done.returncode, done.stdout.decode("utf-8", "replace")
    except (OSError, subprocess.TimeoutExpired) as problem:
        return 1, f"{type(problem).__name__}: simctl {words[0]}\n"


def evidence(udid, app, logs, number, seconds):
    """Keep what the simulator says about the app, and print the end of it."""
    # The app's own process is Runner. An app that never started leaves only the lines of the
    # system that name it, so both are read.
    predicate = f'process == "Runner" OR eventMessage CONTAINS[c] "{app}"'
    code, text = simctl("spawn", udid, "log", "show", "--last", f"{int(seconds) + 60}s", "--style", "compact",
                        "--predicate", predicate, limit=120)
    kept = logs / f"simulator-try-{number}.log"
    kept.write_text(text, encoding="utf-8")
    lines = [line for line in text.splitlines() if line.strip()]
    say(f"the simulator's log about {app}, last {min(SHOWN, len(lines))} of {len(lines)} lines"
        + ("" if code == 0 else f" (log show ended with {code})"))
    for line in lines[-SHOWN:]:
        print(f"  {line[:400]}", flush=True)
    code, text = simctl("io", udid, "screenshot", str(logs / f"simulator-try-{number}.png"))
    if code:
        say(f"no picture of the screen: {text.strip()[-200:]}")


def reboot(udid):
    """Shut the simulator down and wait until it has booted again."""
    simctl("shutdown", udid)
    code, text = simctl("boot", udid)
    if code == 0:
        code, text = simctl("bootstatus", udid, "-b", limit=240)
    if code:
        say(f"the simulator did not boot again: {text.strip()[-300:]}")
    return code == 0


def run(udid, app, reports, logs, limit, command):
    logs.mkdir(parents=True, exist_ok=True)
    for number in range(1, TRIES + 1):
        # A report of the try before must never be judged as a report of this one.
        shutil.rmtree(reports, ignore_errors=True)
        reports.mkdir(parents=True)
        say(f"try {number} of {TRIES}, limit {limit} s")
        started = time.monotonic()
        code = attempt(command, logs / f"drive-try-{number}.log", limit)
        seconds = time.monotonic() - started
        if code == 0:
            say(f"passed on try {number} of {TRIES}, after {seconds:.0f} s")
            return 0
        say(f"try {number} {'reached its limit' if code is None else f'ended with exit code {code}'} after {seconds:.0f} s")
        evidence(udid, app, logs, number, seconds)
        if code is not None:
            say("FAILED: the command gave its answer, so it is not run again")
            return 1
        if number < TRIES and not reboot(udid):
            say("FAILED: no simulator for a second try")
            return 1
    say(f"FAILED: none of the {TRIES} tries ended in time")
    return 1


def self_test():
    """The same program with a stand-in for xcrun and small commands in place of flutter."""
    failures = 0
    with tempfile.TemporaryDirectory() as folder:
        root = pathlib.Path(folder)
        (root / "bin").mkdir()
        calls = root / "calls"
        fake = root / "bin/xcrun"
        fake.write_text(f"""#!{sys.executable}
import os, sys
open({str(calls)!r}, "a").write(" ".join(sys.argv[2:4]) + "\\n")
if sys.argv[2] == "boot" and os.environ.get("NO_BOOT"):
    print("Unable to boot device"); sys.exit(1)
if sys.argv[2] == "spawn":
    print("SpringBoard: com.example.pubdevConsumer was asked to open")
""")
        fake.chmod(0o755)
        # Each stand-in counts its tries in a file; `hang` starts a child that keeps the output open.
        drive = root / "drive.py"
        drive.write_text("""
import os, pathlib, subprocess, sys, time
plan, count, reports = sys.argv[1].split(","), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
number = int(count.read_text()) if count.exists() else 0
count.write_text(str(number + 1))
print("Xcode build done.", flush=True)
if list(reports.iterdir()): print("STALE REPORT", flush=True)
(reports / "fast.json").write_text(str(number + 1))
if plan[number] == "hang":
    child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
    pathlib.Path(sys.argv[2] + ".child").write_text(str(child.pid))
    time.sleep(60)
sys.exit(int(plan[number]))
""")

        def alive(pid):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                return False
            return True

        def case(title, plan, code, tries, says, rebooted, **setting):
            nonlocal failures
            work = pathlib.Path(tempfile.mkdtemp(dir=root))
            calls.write_text("")
            done = subprocess.run(
                [sys.executable, __file__, "run", "--udid", "U", "--app", "pubdevConsumer", "--reports", str(work / "reports"),
                 "--logs", str(work / "logs"), "--limit", "3", "--", sys.executable, str(drive), plan, str(work / "count"), str(work / "reports")],
                env={**os.environ, **setting, "PATH": f"{root / 'bin'}{os.pathsep}{os.environ['PATH']}"},
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
            asked = calls.read_text().split("\n")
            found = {
                "exit code": done.returncode == code,
                "tries": (work / "count").read_text() == str(tries),
                "last line": says in done.stdout.strip().splitlines()[-1],
                "reboot": ("shutdown U" in asked and "boot U" in asked) == rebooted,
                "no stale report": "STALE REPORT" not in done.stdout,
                "simulator's log shown": ("SpringBoard: com.example.pubdevConsumer" in done.stdout) == (plan != "0"),
                "output shown and kept": done.stdout.count("Xcode build done.") == tries
                    and all("Xcode build done." in (work / f"logs/drive-try-{n}.log").read_text() for n in range(1, tries + 1)),
            }
            child = work / "count.child"
            if child.exists():
                time.sleep(0.3)
                found["children stopped"] = not alive(int(child.read_text()))
            wrong = [name for name, good in found.items() if not good]
            failures += bool(wrong)
            print(f"{'FAIL' if wrong else 'ok  '}  {title}" + (f": {', '.join(wrong)}\n{done.stdout}" if wrong else ""))

        case("a first try that passes runs once", "0", 0, 1, "passed on try 1 of 2", False)
        case("a hang gets a second try, which can pass", "hang,0", 0, 2, "passed on try 2 of 2", True)
        case("two hangs stay red", "hang,hang", 1, 2, "none of the 2 tries ended in time", True)
        case("a wrong reading is not run again", "1,0", 1, 1, "gave its answer", False)
        case("a hang and then a wrong reading stay red", "hang,1", 1, 2, "gave its answer", True)
        case("a simulator that does not boot again stays red", "hang,0", 1, 1, "no simulator for a second try", True, NO_BOOT="1")
    print(f"self-test: {'FAILED' if failures else 'ok'} (6 cases)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="step")
    one = commands.add_parser("run")
    one.add_argument("--udid", required=True)
    one.add_argument("--app", required=True, help="a word of the app's bundle identifier")
    one.add_argument("--reports", required=True, type=pathlib.Path)
    one.add_argument("--logs", required=True, type=pathlib.Path)
    one.add_argument("--limit", type=int, default=LIMIT)
    one.add_argument("command", nargs="+")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.step != "run":
        parser.error("choose run or --self-test")
    if not args.app.isalnum():
        parser.error("--app is one word of letters and digits")
    return run(args.udid, args.app, args.reports, args.logs, args.limit, args.command)


if __name__ == "__main__":
    sys.exit(main())
