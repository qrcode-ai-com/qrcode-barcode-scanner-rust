#!/usr/bin/env python3
"""Start a built app on an iOS simulator and run a `flutter drive` command on it, with a limit.

  ios-simulator-drive.py run --udid UDID --runner APP --reports DIR --logs DIR [--limit SECONDS] -- COMMAND...
  ios-simulator-drive.py --self-test

APP is the Runner.app that `flutter build ios --simulator --debug --target FILE` made. The program
installs it, starts it paused with its Dart VM service on a free port of this machine, waits until
that port answers, and runs COMMAND with `--use-existing-app` and that address.

Left alone, `flutter drive` starts the app itself and learns the address from the simulator's log,
and nowhere else. On a hosted macOS runner that log is sometimes silent: the app runs, and the
command waits for good after "Xcode build done.".

A try whose app never answers, or that reaches --limit, is stopped with every process it started.
The log of the simulator is kept, its last lines about the app are printed, the simulator is shut
down and booted, and a second try starts from empty --reports.

Only silence gets a second try. A command that ends with an error has given its answer: a wrong
reading or a crash fails at once, so that a second try never turns it green.

The last line names the try that passed, or says that none did. Exit 0 when a try passed, 1 when
none did, 2 for usage. Stdlib only.
"""
import argparse
import os
import pathlib
import plistlib
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time

NAME = "ios-simulator-drive"
TRIES = 2
LIMIT = 300
ANSWER = 120
SHOWN = 60
# What `flutter drive` gives a debug app on a simulator, and an address without a secret part.
FLAGS = ("--enable-dart-profiling", "--start-paused", "--enable-checked-mode", "--verify-entry-points",
         "--disable-service-auth-codes")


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


def start(udid, runner, bundle, limit):
    """Start the app on a free port. The address its Dart VM service answers at, or None."""
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    for words in (("install", udid, str(runner)),
                  ("launch", "--terminate-running-process", udid, bundle, *FLAGS, f"--vm-service-port={port}")):
        code, text = simctl(*words, limit=limit)
        if code:
            say(f"simctl {words[0]} ended with {code}: {text.strip()[-300:]}")
            return None
    started = time.monotonic()
    while time.monotonic() - started < limit:
        try:
            socket.create_connection(("127.0.0.1", port), timeout=2).close()
        except OSError:
            time.sleep(0.5)
            continue
        say(f"the app answers on port {port}, {time.monotonic() - started:.0f} s after its start")
        return f"http://127.0.0.1:{port}/"
    say(f"the app did not answer on port {port} in {limit} s")
    return None


def reboot(udid):
    """Shut the simulator down and wait until it has booted again."""
    simctl("shutdown", udid)
    code, text = simctl("boot", udid)
    if code == 0:
        code, text = simctl("bootstatus", udid, "-b", limit=240)
    if code:
        say(f"the simulator did not boot again: {text.strip()[-300:]}")
    return code == 0


def run(udid, runner, reports, logs, limit, answer, command):
    logs.mkdir(parents=True, exist_ok=True)
    bundle = plistlib.loads((runner / "Info.plist").read_bytes())["CFBundleIdentifier"]
    app = bundle.rsplit(".", 1)[-1]
    for number in range(1, TRIES + 1):
        # A report of the try before must never be judged as a report of this one.
        shutil.rmtree(reports, ignore_errors=True)
        reports.mkdir(parents=True)
        say(f"try {number} of {TRIES}, limit {limit} s")
        started = time.monotonic()
        address = start(udid, runner, bundle, answer)
        code = address and attempt([*command, "--use-existing-app", address], logs / f"drive-try-{number}.log", limit)
        seconds = time.monotonic() - started
        if code == 0:
            say(f"passed on try {number} of {TRIES}, after {seconds:.0f} s")
            return 0
        ending = "had no answer from the app" if address is None else "reached its limit" if code is None else f"ended with exit code {code}"
        say(f"try {number} {ending} after {seconds:.0f} s")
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
import os, pathlib, subprocess, sys
open({str(calls)!r}, "a").write(" ".join(sys.argv[2:4]) + "\\n")
if sys.argv[2] == "boot" and os.environ.get("NO_BOOT"):
    print("Unable to boot device"); sys.exit(1)
if sys.argv[2] == "spawn":
    print("SpringBoard: com.example.pubdevConsumer was asked to open")
if sys.argv[2] == "launch":
    launches = pathlib.Path({str(root)!r}, "launches")
    launches.write_text(launches.read_text() + "x")
    port = [word for word in sys.argv if word.startswith("--vm-service-port=")][0].partition("=")[2]
    if str(len(launches.read_text())) not in os.environ.get("SILENT", ""):
        subprocess.Popen([sys.executable, "-c", "import socket, sys, time\\n"
            "s = socket.create_server(('127.0.0.1', int(sys.argv[1])))\\ntime.sleep(15)", port],
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
""")
        fake.chmod(0o755)
        runner = root / "Runner.app"
        runner.mkdir()
        (runner / "Info.plist").write_bytes(plistlib.dumps({"CFBundleIdentifier": "com.example.pubdevConsumer"}))
        # Each stand-in counts its tries in a file; `hang` starts a child that keeps the output open.
        drive = root / "drive.py"
        drive.write_text("""
import os, pathlib, subprocess, sys, time
plan, count, reports = sys.argv[1].split(","), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
number = int(count.read_text()) if count.exists() else 0
count.write_text(str(number + 1))
print("drives " + " ".join(sys.argv[4:]), flush=True)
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
            (root / "launches").write_text("")
            done = subprocess.run(
                [sys.executable, __file__, "run", "--udid", "U", "--runner", str(runner), "--reports", str(work / "reports"),
                 "--logs", str(work / "logs"), "--limit", "3", "--answer", "3", "--", sys.executable, str(drive), plan, str(work / "count"), str(work / "reports")],
                env={**os.environ, **setting, "PATH": f"{root / 'bin'}{os.pathsep}{os.environ['PATH']}"},
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
            asked = calls.read_text().split("\n")
            found = {
                "exit code": done.returncode == code,
                "tries": ((work / "count").read_text() if (work / "count").exists() else "0") == str(tries),
                "last line": says in done.stdout.strip().splitlines()[-1],
                "reboot": ("shutdown U" in asked and "boot U" in asked) == rebooted,
                "no stale report": "STALE REPORT" not in done.stdout,
                "simulator's log shown": ("SpringBoard: com.example.pubdevConsumer" in done.stdout) == (plan != "0" or "SILENT" in setting),
                "output shown and kept": done.stdout.count("drives --use-existing-app http://127.0.0.1:") == tries
                    and sum("drives --use-existing-app" in log.read_text() for log in (work / "logs").glob("drive-try-*.log")) == tries,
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
        case("an app that never answers gets a second try", "0", 0, 1, "passed on try 2 of 2", True, SILENT="1")
        case("two apps that never answer stay red", "0", 1, 0, "none of the 2 tries ended in time", True, SILENT="1,2")
        case("a simulator that does not boot again stays red", "hang,0", 1, 1, "no simulator for a second try", True, NO_BOOT="1")
    print(f"self-test: {'FAILED' if failures else 'ok'} (8 cases)")
    return 1 if failures else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    commands = parser.add_subparsers(dest="step")
    one = commands.add_parser("run")
    one.add_argument("--udid", required=True)
    one.add_argument("--runner", required=True, type=pathlib.Path, help="the built Runner.app")
    one.add_argument("--reports", required=True, type=pathlib.Path)
    one.add_argument("--logs", required=True, type=pathlib.Path)
    one.add_argument("--limit", type=int, default=LIMIT, help="seconds for the command")
    one.add_argument("--answer", type=int, default=ANSWER, help="seconds for the app to answer")
    one.add_argument("command", nargs="+")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.step != "run":
        parser.error("choose run or --self-test")
    if not (args.runner / "Info.plist").is_file():
        parser.error(f"{args.runner} holds no Info.plist: build the app first")
    return run(args.udid, args.runner, args.reports, args.logs, args.limit, args.answer, args.command)


if __name__ == "__main__":
    sys.exit(main())
