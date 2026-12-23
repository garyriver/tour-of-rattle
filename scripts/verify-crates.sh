#!/usr/bin/env bash
set -euo pipefail

# Verifies all 20 Tour of Rattle lessons and their variants using `rattle-run`
# on x86-64 Linux. Pass `--capture-snapshots` to write real compiler diagnostics,
# open goals, exit codes, stdout, and O3 x86-64 disassembly into content/snapshots/.

CAPTURE=0
if [[ "${1:-}" == "--capture-snapshots" ]]; then
  CAPTURE=1
fi

if ! command -v rattle-run >/dev/null 2>&1; then
  echo "error: rattle-run not found on PATH (install mikamika06/rattleup on x86-64 Linux)" >&2
  exit 2
fi

npx tsx scripts/run-ci-verification.ts "$CAPTURE"
