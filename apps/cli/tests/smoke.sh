#!/usr/bin/env bash
# Release checks of the real program on each system (run by .github/workflows/cli.yml on
# GitHub's virtual machines). The power actions run with SOFFITTA_DRY_RUN=1, so nothing shuts
# down or sleeps; Keep awake really holds for a few seconds.
# Usage: tests/smoke.sh path/to/soffitta
set -u
B="$1"
fails=0
check() { # name, wanted exit code, got exit code, output, text that must be in it
  if [ "$3" != "$2" ]; then echo "FAIL $1: exit $3, wanted $2"; echo "$4"; fails=$((fails+1)); return; fi
  if [ -n "${5:-}" ] && ! printf '%s' "$4" | grep -q -- "$5"; then echo "FAIL $1: no \"$5\" in:"; echo "$4"; fails=$((fails+1)); return; fi
  echo "ok   $1"
}
run() { out=$("$@" 2>&1 </dev/null); code=$?; }

run "$B" --version;                          check version 0 "$code" "$out" "soffitta 1."
run "$B" --help;                             check help 0 "$code" "$out" "soffitta shutdown"
run "$B" --lang el --help;                   check help-greek 0 "$code" "$out" "χρονόμετρα"
run "$B";                                    check no-command 2 "$code" "$out" "soffitta awake"
run "$B" frob;                               check unknown-command 2 "$code" "$out" "frob"
run "$B" shutdown;                           check shutdown-no-time 2 "$code" "$out"
run "$B" shutdown in soon;                   check shutdown-bad-time 2 "$code" "$out" "soon"
run "$B" shutdown in 5m --restart --sleep;   check shutdown-two-actions 2 "$code" "$out"
run "$B" awake for 2h -- echo hi;            check awake-time-and-command 2 "$code" "$out"
run "$B" focus --rounds 1;                   check focus-bad-rounds 2 "$code" "$out"
run "$B" breaks --eyes off --stand off;      check breaks-nothing 2 "$code" "$out"

export SOFFITTA_DRY_RUN=1
run "$B" shutdown in 3s;                     check shutdown-dry 0 "$code" "$out" "dry run:"
run "$B" shutdown in 2s --restart --quiet;   check restart-dry-quiet 0 "$code" "$out" "dry run:"
run "$B" --lang el shutdown in 2s --sleep;   check sleep-dry-greek 0 "$code" "$out" "Ύπνος"
unset SOFFITTA_DRY_RUN

run "$B" awake for 3s;                       check awake-for 0 "$code" "$out" "Sleep allowed again"
run "$B" awake --screen for 2s;              check awake-screen 0 "$code" "$out" "Sleep allowed again"
if [ "$(uname -s | cut -c1-5)" = "MINGW" ] || [ "${OS:-}" = "Windows_NT" ]; then
  run "$B" awake -- cmd //c "exit 3"
else
  run "$B" awake -- sh -c "exit 3"
fi
check awake-command-exit-code 3 "$code" "$out" "exit code 3"
run "$B" awake -- no-such-program-xyz;       check awake-missing-command 1 "$code" "$out"

# Long-running ones: they must keep running until stopped (no crash).
for cmd in "focus" "breaks"; do
  "$B" $cmd </dev/null >"out-$cmd.txt" 2>&1 &
  pid=$!
  sleep 3
  if kill -0 "$pid" 2>/dev/null; then echo "ok   $cmd-keeps-running"; kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
  else wait "$pid"; echo "FAIL $cmd ended early (exit $?):"; cat "out-$cmd.txt"; fails=$((fails+1)); fi
  rm -f "out-$cmd.txt"
done

# Ctrl+C (SIGINT) cancels with exit 130 (Unix; Windows has no kill -INT for console apps here).
if [ "${OS:-}" != "Windows_NT" ]; then
  export SOFFITTA_DRY_RUN=1
  "$B" shutdown in 5m >out-int.txt 2>&1 </dev/null &
  pid=$!; sleep 1; kill -INT "$pid"; wait "$pid"; code=$?
  check shutdown-ctrl-c 130 "$code" "$(cat out-int.txt)" "Cancelled"
  "$B" awake >out-int.txt 2>&1 </dev/null &
  pid=$!; sleep 1; kill -INT "$pid"; wait "$pid"; code=$?
  check awake-ctrl-c 130 "$code" "$(cat out-int.txt)" "Stopped"
  rm -f out-int.txt
  unset SOFFITTA_DRY_RUN
fi

echo "$fails failed"
[ "$fails" = 0 ]
