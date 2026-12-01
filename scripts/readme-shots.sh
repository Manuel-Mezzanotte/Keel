#!/bin/bash
# Draws the pictures of the README, assets/readme/*.webp, with Keel itself:
# real windows, drawn off screen on the demo project of demo-project.sh, in
# English, then framed as macOS frames a window and made WebP.
#
#   scripts/readme-shots.sh [only]      # only: e.g. "debug,pulls"
#
# Keel runs with a home of its own, so no prompt, chat or path of yours ends
# up in a picture, and with a `gh` that answers about one pull request of
# the demo project. The work folder stays in $TMPDIR, with the PNGs.
# Needs cwebp (brew install webp) and Python with Pillow.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
only="${1:-}"
command -v cwebp >/dev/null || { echo "readme-shots: cwebp is missing (brew install webp)" >&2; exit 1; }
python3 -c "import PIL" 2>/dev/null || { echo "readme-shots: Python's Pillow is missing" >&2; exit 1; }

work="$(mktemp -d "${TMPDIR:-/tmp}/keel-readme.XXXXXX")"
echo "== Work folder: $work"
cd "$root"
cargo build -q -p keel --features snapshots

echo "== The demo project, built and with its tests ready"
scripts/demo-project.sh "$work/regata" >/dev/null
(cd "$work/regata" && cargo build -q && cargo test -q --no-run 2>/dev/null)
head="$(git -C "$work/regata" rev-parse tack-now)"
base="$(git -C "$work/regata" rev-parse main)"

echo "== A gh that answers about one pull request"
mkdir -p "$work/bin" "$work/gh"
python3 - "$work/gh" "$head" "$base" <<'X'
import json, sys
out, head, base = sys.argv[1:4]
pull = {
    "number": 7, "title": "Tack now: the marks of the course",
    "author": {"login": "marta-sole"}, "headRefName": "tack-now", "baseRefName": "main",
    "isDraft": False, "state": "OPEN", "updatedAt": "2026-11-12T17:40:00Z",
    "reviewDecision": "REVIEW_REQUIRED", "url": "https://github.com/regata/regata/pull/7",
    "statusCheckRollup": [
        {"name": "build", "status": "COMPLETED", "conclusion": "SUCCESS",
         "detailsUrl": "https://github.com/regata/regata/actions/runs/31/job/310"},
        {"name": "test", "status": "COMPLETED", "conclusion": "SUCCESS",
         "detailsUrl": "https://github.com/regata/regata/actions/runs/31/job/311"},
    ],
    "body": "The marks of the course, in the order they are rounded, so the leaderboard can say which one each boat is heading for.",
    "headRefOid": head, "baseRefOid": base, "mergeable": "MERGEABLE",
    "additions": 8, "deletions": 0,
    "files": [{"path": "src/lib/course.ts", "additions": 8, "deletions": 0}],
    "reviews": [],
    "comments": [
        {"author": {"login": "luca-ferri"}, "body": "Nice. Punta Alta comes before Secca Nord on the new course?", "createdAt": "2026-11-12T16:10:00Z"},
        {"author": {"login": "marta-sole"}, "body": "Yes, since the committee moved the start line.", "createdAt": "2026-11-12T16:25:00Z"},
    ],
}
threads = [
    {"id": 1, "path": "src/lib/course.ts", "line": 6, "side": "RIGHT", "user": {"login": "ada-riva"},
     "body": "After the last mark this stays on Finish: good.", "created_at": "2026-11-12T17:05:00Z", "in_reply_to_id": None},
    {"id": 2, "path": "src/lib/course.ts", "line": 6, "side": "RIGHT", "user": {"login": "marta-sole"},
     "body": "That is what the Math.min is for.", "created_at": "2026-11-12T17:20:00Z", "in_reply_to_id": 1},
]
json.dump(pull, open(f"{out}/pull.json", "w"))
json.dump([pull], open(f"{out}/list.json", "w"))
json.dump(threads, open(f"{out}/comments.json", "w"))
X
cat > "$work/bin/gh" <<X
#!/bin/sh
cd '$work/gh'
case "\$*" in
  "pr list"*) cat list.json ;;
  "pr view"*) cat pull.json ;;
  "api --paginate"*) cat comments.json ;;
  *) exit 2 ;;
esac
X
chmod +x "$work/bin/gh"

echo "== A home of its own"
node_dir="$(dirname "$(command -v node 2>/dev/null || echo /opt/homebrew/bin/node)")"
path="$work/bin:$node_dir:/opt/homebrew/bin:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin"
mkdir -p "$work/home"
touch "$work/home/.hushlogin"
cat > "$work/home/.zshenv" <<X
export PATH="$path"
export RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo"
X
# Again after /etc/zprofile, whose path_helper puts the system's first.
cp "$work/home/.zshenv" "$work/home/.zprofile"
cat > "$work/home/.zshrc" <<'X'
PROMPT='%F{cyan}regata%f %# '
X

echo "== Port 5173 kept busy, for the dev server that fails"
node -e 'require("node:http").createServer().listen(5173)' &
busy=$!
trap 'kill "$busy" 2>/dev/null || true' EXIT

echo "== Keel draws the pictures"
data="$work/data"
mkdir -p "$data"
echo 0.1.4 > "$data/welcome-seen"
cat > "$data/settings.json" <<'X'
{
  "keel.language": "en",
  "keel.languageServers.autoInstall": false,
  "keel.languageServers.disabled": [
    "rust-analyzer", "vtsls", "eslint", "tailwindcss", "json", "css", "html",
    "emmet", "yaml", "taplo", "marksman", "bash", "shellcheck", "shfmt",
    "dockerfile", "basedpyright", "ruff", "clangd", "jdtls", "lemminx",
    "csharp-ls", "sqruff", "prisma", "spring-boot"
  ],
  "extensions.autoCheckUpdates": false,
  "update.automatic": false,
  "editor.minimap.enabled": true,
  "files.exclude": { "**/target": true }
}
X
env -i HOME="$work/home" SHELL=/bin/zsh TERM=xterm-256color LANG=en_US.UTF-8 \
  USER="$(id -un)" LOGNAME="$(id -un)" TMPDIR="${TMPDIR:-/tmp}" PATH="$path" \
  RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo" \
  KEEL_DATA_DIR="$data" KEEL_SNAPSHOTS="$work/shots" KEEL_SNAPSHOTS_SET=readme \
  KEEL_SNAPSHOTS_WAIT="${KEEL_SNAPSHOTS_WAIT:-4500}" KEEL_SNAPSHOTS_ONLY="$only" \
  "$root/target/debug/keel" "$work/regata" "$work/regata/src/components/Leaderboard.tsx" >/dev/null

echo "== Framed and made WebP"
python3 "$root/scripts/readme-frame.py" "$work/shots" "$work/framed" \
  theme-chiaro theme-mezzanotte theme-nero split claude tests changes graph search debug pulls terminal
for png in "$work/framed"/*.png; do
  name="$(basename "$png" .png)"
  cwebp -quiet -q 84 -alpha_q 90 -m 6 "$png" -o "$root/assets/readme/$name.webp"
  echo "assets/readme/$name.webp"
done
