#!/bin/sh
# Runs the workspace tests and writes a JUnit report to the path given as $1.
# Shipcraft calls it as the suite command (`.shipcraft.toml`); extra arguments
# go to cargo-nextest, so a caller can select tests.
set -u
if [ $# -lt 1 ]; then
  echo "usage: scripts/test-junit.sh <junit-path> [nextest arguments]" >&2
  exit 2
fi
out=$1
shift
cd "$(dirname "$0")/.." || exit 2
report=target/nextest/shipcraft/junit.xml
rm -f "$report"
cargo nextest run --workspace --profile shipcraft "$@"
status=$?
if [ -f "$report" ]; then
  mkdir -p "$(dirname "$out")" && cp "$report" "$out" || exit 1
fi
exit $status
