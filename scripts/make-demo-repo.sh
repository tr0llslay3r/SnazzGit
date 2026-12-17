#!/usr/bin/env bash
# Generate a demo repository with a busy, multi-branch history for trying out
# SnazzGit and taking README screenshots.
#
#   ./scripts/make-demo-repo.sh [target-dir]   (default: ../snazzgit-demo-repo)
#
# Creates: a fictional small TypeScript project ("tidewatch", a tide-table CLI),
# several authors, main/develop, merged and still-open feature branches,
# hotfixes, release branches, tags, a bare "origin" remote with some branches
# pushed, a stash, and uncommitted changes ready for (line-level) staging.
set -euo pipefail

TARGET="${1:-$(cd "$(dirname "$0")/../.." && pwd)/snazzgit-demo-repo}"
if [[ -e "$TARGET" ]]; then
  echo "Refusing to overwrite existing $TARGET" >&2
  exit 1
fi
ORIGIN="$TARGET.origin.git"

mkdir -p "$TARGET"
cd "$TARGET"
git init -q -b main
git config user.name "Demo"
git config user.email "demo@example.com"
git config commit.gpgsign false
git config tag.gpgsign false

# Fixed, increasing timestamps so the graph is stable between runs.
T=$(date -d "2026-09-01 09:00" +%s)
AUTHORS=(
  "Ada Brook|ada@example.com"
  "Bo Lindqvist|bo@example.com"
  "Chidi Okafor|chidi@example.com"
  "Dana Reyes|dana@example.com"
  "Emil Novak|emil@example.com"
)

# c <author-index> <message> <file> <content-line>  — append a line and commit
c() {
  local who="${AUTHORS[$1]}" msg="$2" file="$3" line="$4"
  T=$((T + 3600 * (3 + RANDOM % 20)))
  mkdir -p "$(dirname "$file")"
  [[ -n "$line" ]] && printf '%s\n' "$line" >> "$file"
  git add "$file"
  GIT_AUTHOR_NAME="${who%%|*}" GIT_AUTHOR_EMAIL="${who##*|}" \
  GIT_COMMITTER_NAME="${who%%|*}" GIT_COMMITTER_EMAIL="${who##*|}" \
  GIT_AUTHOR_DATE="@$T" GIT_COMMITTER_DATE="@$T" \
    git commit -q -m "$msg"
}

# m <author-index> <branch> <message>  — no-ff merge into the current branch
m() {
  local who="${AUTHORS[$1]}"
  T=$((T + 3600 * (2 + RANDOM % 6)))
  GIT_AUTHOR_NAME="${who%%|*}" GIT_AUTHOR_EMAIL="${who##*|}" \
  GIT_COMMITTER_NAME="${who%%|*}" GIT_COMMITTER_EMAIL="${who##*|}" \
  GIT_AUTHOR_DATE="@$T" GIT_COMMITTER_DATE="@$T" \
    git merge -q --no-ff -m "$3" "$2"
}

RANDOM=42

# --- Project bootstrap on main ---
cat > README.md <<'EOF'
# tidewatch

Tide tables in your terminal.
EOF
git add README.md
c 0 "Initial commit" package.json '{ "name": "tidewatch", "version": "0.1.0" }'
c 0 "Add tide prediction core" src/tides.ts 'export function predict(station: string) { return []; }'
c 1 "Add CLI entry point" src/cli.ts 'import { predict } from "./tides";'
c 0 "Set up CI workflow" .ci/pipeline.yml 'steps: [lint, test, build]'
git tag -a v0.1.0 -m "First preview" >/dev/null

git switch -q -c develop
c 1 "Add station lookup by name" src/stations.ts 'export const stations = new Map<string, string>();'
c 2 "Add unit tests for predict()" test/tides.test.ts 'test("predict returns array", () => {});'

# --- Feature branches off develop ---
git switch -q -c feature/moon-phases
c 2 "Compute moon phase for a date" src/moon.ts 'export function phase(d: Date) { return 0; }'
c 2 "Show moon phase next to tide table" src/cli.ts '// moon phase column'

git switch -q develop
git switch -q -c feature/colors
c 3 "Add color themes for output" src/colors.ts 'export const themes = ["ocean", "mono"];'
c 3 "Respect NO_COLOR" src/colors.ts 'if (process.env.NO_COLOR) { /* disable */ }'

git switch -q develop
c 1 "Cache station metadata on disk" src/cache.ts 'export const cacheDir = "~/.cache/tidewatch";'

git switch -q feature/moon-phases
c 2 "Handle southern hemisphere moon icons" src/moon.ts '// flip icon south of equator'

git switch -q develop
m 0 feature/colors "Merge branch 'feature/colors' into develop"

git switch -q -c feature/json-output
c 4 "Add --json output flag" src/json.ts '// --json'
c 4 "Document JSON schema" docs/json.md '# JSON output'

git switch -q develop
m 2 feature/moon-phases "Merge branch 'feature/moon-phases' into develop"

# --- Hotfix on main, merged into main and develop ---
git switch -q main
git switch -q -c fix/timezone-offset
c 3 "Fix off-by-one hour around DST change" src/tides.ts '// use UTC internally'
git switch -q main
m 0 fix/timezone-offset "Merge branch 'fix/timezone-offset'"
git tag -a v0.1.1 -m "DST hotfix" >/dev/null
git switch -q develop
m 0 main "Merge branch 'main' into develop"

git switch -q feature/json-output
c 4 "Add stable field ordering in JSON" src/json.ts 'export const fieldOrder = ["time", "height"];'
git switch -q develop
m 1 feature/json-output "Merge branch 'feature/json-output' into develop"

# --- Release 0.2 ---
git switch -q -c release/0.2
c 0 "Bump version to 0.2.0" package.json '// 0.2.0'
c 0 "Update changelog for 0.2.0" CHANGELOG.md '## 0.2.0 - moon phases, colors, JSON output'
git switch -q main
m 0 release/0.2 "Merge branch 'release/0.2'"
git tag -a v0.2.0 -m "Release 0.2.0" >/dev/null
git switch -q develop
m 0 release/0.2 "Merge branch 'release/0.2' into develop"

# --- Work in flight: several open branches at the top of the graph ---
git switch -q -c feature/offline-mode
c 1 "Bundle harmonic constants for offline use" src/offline.ts 'export const bundled = true;'
c 1 "Fall back to bundled data without network" src/offline.ts '// fallback'

git switch -q develop
git switch -q -c feature/tide-chart
c 3 "Draw ASCII tide chart" src/chart.ts 'export function chart() {}'

git switch -q develop
c 2 "Speed up station search with a trie" src/stations.ts '// trie index'

git switch -q feature/tide-chart
c 3 "Scale chart to terminal width" src/chart.ts '// scale'
c 4 "Mark high and low water on the chart" src/chart.ts '// markers'

git switch -q main
git switch -q -c fix/crash-unknown-station
c 4 "Don't crash on unknown station name" src/errors.ts '// friendly error'
git switch -q main
m 0 fix/crash-unknown-station "Merge branch 'fix/crash-unknown-station'"
git tag -a v0.2.1 -m "Crash fix" >/dev/null

git switch -q develop
git switch -q -c feature/i18n
c 0 "Extract user-facing strings" src/i18n.ts 'export const en = {};'
c 0 "Add German translation" src/i18n/de.ts 'export const de = {};'

git switch -q feature/offline-mode
c 1 "Warn when bundled data is older than a year" src/offline.ts '// staleness warning'

git switch -q develop
m 2 main "Merge branch 'main' into develop"
c 2 "Refactor CLI argument parsing" src/args.ts 'export function parseArgs() {}'

git switch -q feature/i18n
c 0 "Add Dutch translation" src/i18n/nl.ts 'export const nl = {};'

git switch -q develop
git switch -q -c release/0.3
c 0 "Bump version to 0.3.0-rc.1" package.json '// 0.3.0-rc.1'

git switch -q feature/tide-chart
c 3 "Add legend to tide chart" src/chart.ts '// legend'

# --- Remote with some branches pushed (shows origin/* refs in the graph) ---
git init -q --bare "$ORIGIN"
git remote add origin "$ORIGIN"
git push -q origin main develop feature/offline-mode feature/tide-chart release/0.3 --tags
# origin is one commit behind on feature/tide-chart: local work not pushed yet
git push -q -f origin feature/tide-chart~1:feature/tide-chart

# --- Stash and uncommitted changes on develop for the staging area ---
git switch -q develop
echo "// TODO: retry with backoff" >> src/cache.ts
git stash push -q -m "WIP: cache retry experiment"

cat > src/format.ts <<'EOF'
export function formatHeight(m: number): string {
  return m.toFixed(1) + " m";
}

export function formatTime(d: Date): string {
  return d.toISOString().slice(11, 16);
}

export function formatRow(t: Date, h: number): string {
  return formatTime(t) + "  " + formatHeight(h);
}
EOF
git add src/format.ts
c 1 "Add output formatting helpers" src/format.ts ""

# Several independent edits in one hunk: good for trying line-level staging.
cat > src/format.ts <<'EOF'
export function formatHeight(m: number, unit = "m"): string {
  return m.toFixed(2) + " " + unit;
}

export function formatTime(d: Date, tz = "UTC"): string {
  return d.toLocaleTimeString("en-GB", { timeZone: tz, hour: "2-digit", minute: "2-digit" });
}

export function formatRow(t: Date, h: number): string {
  return formatTime(t) + " | " + formatHeight(h);
}
EOF
echo "- Offline mode (in progress)" >> CHANGELOG.md
echo "notes.txt" > .scratch-notes.txt

echo "Demo repo ready: $TARGET"
echo "Remote:          $ORIGIN"
