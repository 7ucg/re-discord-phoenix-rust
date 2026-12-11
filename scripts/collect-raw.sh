#!/usr/bin/env bash
# Regenerate the static dumps normally kept in raw/ (gitignored: see .gitignore). This reproduces
# the raw/ inputs the analysis docs (README.md, ARCHITECTURE.md, module-map.md, ...) reference,
# from a local Phoenix install or from bin/+lib/ populated per README's "Install and use Phoenix"
# section. Each binary that is missing locally is skipped silently, so this degrades gracefully
# when only some binaries are present.
#
# NOT covered here: the strace-based runtime capture (the sandboxed logged-out run). That needs a
# throwaway profile and is not scripted; see runtime.md for that recipe.
#
# Usage: scripts/collect-raw.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/raw"
mkdir -p "$OUT"

declare -A done_names=()

dump() {  # $1 = path to ELF
  local path="$1" name
  [[ -f "$path" ]] || return 0
  name="$(basename "$path")"
  [[ -n "${done_names[$name]:-}" ]] && return 0
  file "$path" 2>/dev/null | grep -q ELF || return 0
  done_names[$name]=1
  strings -n 6 "$path" > "$OUT/strings-$name.txt"
  readelf -d "$path" > "$OUT/readelf-d.$name.txt" 2>&1
  ldd "$path" > "$OUT/ldd.$name.txt" 2>&1 || true
  objdump -T "$path" > "$OUT/objdump-T.$name.txt" 2>&1
}

dump "$ROOT/bin/discord-phoenix"  # the main binary, explicitly
for f in "$ROOT"/bin/* "$ROOT"/lib/discord-phoenix/*; do
  [[ -f "$f" ]] && dump "$f"
done
