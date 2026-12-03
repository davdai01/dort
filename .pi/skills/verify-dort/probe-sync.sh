#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd -P)
name=${1:-sync-proof}
driver="$root/.pi/skills/verify-dort/drive.py"
bin="$root/target/debug/dort"
python3 "$driver" new "$name"
trap 'python3 "$driver" cleanup "$name"' EXIT
eval "$(python3 "$driver" env "$name")"
cat > "$DORT_REPO/dort.toml" <<'MANIFEST'
schema = 1
[[files]]
id = "live"
source = "settings"
target = "~/.live"
mode = "link"
[[files]]
id = "pin"
source = "settings"
target = "~/.pin"
mode = "link"
MANIFEST
printf 'initial settings\n' > "$DORT_REPO/settings"
commit() { git -C "$1" add . && git -C "$1" -c user.name=Dort -c user.email=dort@example.invalid -c commit.gpgsign=false commit -m "$2"; }
commit "$DORT_REPO" initial
upstream="$HOME/../upstream"
git clone --no-local "$DORT_REPO" "$upstream"
upstream=$(cd "$upstream" && pwd -P)
git -C "$DORT_REPO" remote add origin "$upstream"
"$bin" --yes files apply
python3 "$driver" tui "$name" --label pin-review --size 30 120 "wait:loaded." "send:'f'" "wait:Managed" "send:'\x1b[B'" "send:'p'" "wait:Exact commit" "snap:pin-review" "send:'\x1b'"
[ "$(readlink "$HOME/.pin")" = "$DORT_REPO/settings" ]
python3 "$driver" tui "$name" --label pin-approve --size 30 120 "wait:loaded." "send:'f'" "wait:Managed" "send:'\x1b[B'" "send:'p'" "wait:Exact commit" "wait:y Pin version" "send:'y'" "wait:Pinned version change" "snap:pin-result"
retained=$(readlink "$HOME/.pin")
[ "$retained" != "$DORT_REPO/settings" ]
head=$(git -C "$DORT_REPO" rev-parse HEAD)
refs=$(git -C "$DORT_REPO" show-ref)
shasum "$DORT_REPO/.git/index" > "$DORT_EVIDENCE/index.sha1"
printf 'incoming settings\n' > "$upstream/settings"
commit "$upstream" incoming
incoming=$(git -C "$upstream" rev-parse HEAD)
"$bin" --dry-run --json git incoming > "$DORT_EVIDENCE/cli-fetch-preview.json"
state_repo=$(dirname "${retained%/versions/*}")
[ ! -e "$state_repo/inbox" ]
transactions=$(ls -1 "$state_repo/transactions")
python3 "$driver" tui "$name" --label fetch-cancel --size 32 140 "wait:loaded." "send:'g'" "wait:Git / Status" "send:'i'" "wait:Review fetch" "send:'\r'" "wait:Source:" "wait:y Check incoming" "send:'y'" "wait:New version available" "snap:activation-preview" "send:'\x1b'"
[ "$(readlink "$HOME/.pin")" = "$retained" ]
[ "$(ls -1 "$state_repo/transactions")" = "$transactions" ]
[ "$(cat "$HOME/.live")" = 'initial settings' ]
[ "$(git -C "$DORT_REPO" rev-parse HEAD)" = "$head" ]
[ "$(git -C "$DORT_REPO" show-ref)" = "$refs" ]
shasum -c "$DORT_EVIDENCE/index.sha1"
printf 'working tree edit\n' > "$DORT_REPO/settings"
[ "$(cat "$HOME/.live")" = 'working tree edit' ]
[ "$(cat "$HOME/.pin")" = 'initial settings' ]
"$bin" --dry-run --json git activate "$incoming" > "$DORT_EVIDENCE/cli-activate-preview.json"
python3 "$driver" tui "$name" --label fetch-activate --size 32 140 "wait:loaded." "send:'g'" "wait:Git / Status" "send:'i'" "wait:Review fetch" "send:'\r'" "wait:Source:" "wait:y Check incoming" "send:'y'" "wait:New version available" "send:'\x1b[F'" "wait:y Activate pinned version" "send:'y'" "wait:Pinned version change" "snap:activation-result"
[ "$(cat "$HOME/.pin")" = 'incoming settings' ]
[ "$(cat "$HOME/.live")" = 'working tree edit' ]
[ "$(cat "$retained")" = 'initial settings' ]
[ "$(git -C "$DORT_REPO" show-ref)" = "$refs" ]
shasum -c "$DORT_EVIDENCE/index.sha1"
{
 "$bin" files list; "$bin" files pins; "$bin" recovery list; readlink "$HOME/.live"; readlink "$HOME/.pin";
 printf 'Checkout: %s\nPinned: %s\n' "$head" "$incoming"
} > "$DORT_EVIDENCE/files-and-recovery.txt"
printf 'third settings\n' > "$upstream/settings"
commit "$upstream" third
third=$(git -C "$upstream" rev-parse HEAD)
"$bin" --yes --json git incoming > "$DORT_EVIDENCE/cli-fetched.json"
[ "$(cat "$HOME/.pin")" = 'incoming settings' ]
"$bin" --yes --json git activate "$third" > "$DORT_EVIDENCE/cli-activated.json"
[ "$(cat "$HOME/.pin")" = 'third settings' ]
[ "$(cat "$HOME/.live")" = 'working tree edit' ]
[ "$(git -C "$DORT_REPO" show-ref)" = "$refs" ]
shasum -c "$DORT_EVIDENCE/index.sha1"
printf 'CLI activation and link checks passed.\n' > "$DORT_EVIDENCE/cli-outcome.txt"
trap - EXIT
python3 "$driver" cleanup "$name"
python3 "$driver" doctor
