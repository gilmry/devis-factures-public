#!/usr/bin/env bash
# Gate `socle` — les quatre classes de tests des stories de harnais du Sprint 0
# (harness/tests/s0-*.sh), puis des stories de harnais suivantes (s1-*.sh : 1.5, 1.7 ; s6-*.sh : 6.14 ; s7-*.sh : 7.5 ; s8-*.sh : 8.1, 8.2), jouées dans l'ordre. Exit 0 = 🟢, 1 = 🔴 (au moins un test rouge).
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fail=0
for t in "$ROOT"/harness/tests/s0-*.sh "$ROOT"/harness/tests/s1-*.sh "$ROOT"/harness/tests/s6-*.sh "$ROOT"/harness/tests/s7-*.sh "$ROOT"/harness/tests/s8-*.sh; do
  bash "$t" || fail=1
  echo ""
done
if [ "$fail" = 0 ]; then echo "socle: 🟢 quatre classes vertes pour chaque story"; else echo "socle: 🔴"; fi
exit "$fail"
