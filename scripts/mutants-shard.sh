#!/usr/bin/env bash
# One shard of the weekly mutation run (deep-checks.yml), in two passes.
#
#   scripts/mutants-shard.sh SHARD COUNT [cargo mutants option...]
#
# The unit tests catch nearly every mutant: 38 of the 40 read in run
# 52296688945. They are one test binary for each of the two crates, and every
# test is 34 more, compiled and linked again for each mutant. So a first
# pass runs the unit tests alone, and a second one every test, on the mutants
# that the first missed or left hanging. The second has the last word: a mutant
# is missed only when every test passes with it.
#
# Leaves mutants.out and mutants-exit-code.txt, and the same two in every-test/
# when there was a second pass: scripts/check-mutants-outcome.py reads both. It
# exits 0 when cargo-mutants gave a verdict (0 success, 2 missed, 3 timeouts),
# with its own exit code otherwise.
set -euo pipefail

shard=$1 count=$2
shift 2
mutants=(cargo mutants -p qrcode-ai-gs1 -p qrcode-barcode-scanner --all-features)
# --cargo-arg=--locked reaches every cargo call: a stale lockfile is a baseline
# failure, never a silent re-resolution.
options=(--test-package "qrcode-ai-gs1,qrcode-barcode-scanner" --in-place --profile=mutants
  --cargo-arg=--locked --minimum-test-timeout 120 --timeout-multiplier 3)

pass() { # FOLDER [option...]
  local folder=$1 status=0
  shift
  "${mutants[@]}" "${options[@]}" --output "$folder" "$@" || status=$?
  echo "$status" > "$folder/mutants-exit-code.txt"
  case "$status" in
    0 | 2 | 3) echo "cargo-mutants exited $status: judged by mutants-summary" ;;
    *)
      echo "::error::cargo-mutants exited $status on shard $shard (1 usage, 4 baseline failure, 70 internal error)"
      exit "$status"
      ;;
  esac
}

pass . --cargo-arg=--lib --sharding round-robin --shard "$shard/$count" "$@"

left=$(mktemp)
cat mutants.out/missed.txt mutants.out/timeout.txt > "$left" 2> /dev/null || true
if [ ! -s "$left" ]; then
  echo "the unit tests left nothing to a second pass"
  exit 0
fi
echo "to the second pass:"
cat "$left"
# `--iterate` skips the mutants that an earlier run caught. The list of those is
# made here from every mutant but the ones left: with `--shard`, `--iterate`
# would cut its shard in a shorter list, and test other mutants. Without
# colors: the workflow asks cargo for them, and a name in colors matches no
# name, so the second pass began again with every mutant of the two crates.
mkdir -p every-test/mutants.out
every=$(mktemp)
"${mutants[@]}" --colors never --list > "$every"
grep -vxFf "$left" "$every" > every-test/mutants.out/caught.txt
found=$(($(wc -l < "$every") - $(wc -l < every-test/mutants.out/caught.txt)))
if [ "$found" -ne "$(wc -l < "$left")" ]; then
  echo "::error::$found of the $(wc -l < "$left") mutants left are in the list of every mutant"
  exit 1
fi
pass every-test --iterate "$@"
