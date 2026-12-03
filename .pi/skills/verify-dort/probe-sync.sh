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
python3 "$driver" tui "$name" --label no-previous-versions --size 20 96 \
  "wait:loaded." "send:'g'" "wait:v Versions" "send:'v'" "wait:No previous pinned versions." \
  "snap:empty-versions" "send:'\x1b'"
retained=$(readlink "$HOME/.pin")
[ "$retained" != "$DORT_REPO/settings" ]
head=$(git -C "$DORT_REPO" rev-parse HEAD)
refs=$(git -C "$DORT_REPO" show-ref)
record_state() {
  {
    git -C "$DORT_REPO" rev-parse HEAD
    git -C "$DORT_REPO" show-ref
    shasum "$DORT_REPO/.git/index"
    for file in "$HOME/.live" "$HOME/.pin"; do
      printf '%s -> %s: %s\n' "$file" "$(readlink "$file")" "$(<"$file")"
    done
  } > "$DORT_EVIDENCE/$1.txt"
}
record_state before-fetch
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
record_state after-fetch-cancel
cmp "$DORT_EVIDENCE/before-fetch.txt" "$DORT_EVIDENCE/after-fetch-cancel.txt"
printf 'working tree edit\n' > "$DORT_REPO/settings"
[ "$(cat "$HOME/.live")" = 'working tree edit' ]
[ "$(cat "$HOME/.pin")" = 'initial settings' ]
record_state after-checkout-edit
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
record_state after-activation
check_blocked() {
  local label=$1 reason=$2 status=0
  "$bin" --yes git incoming > "$DORT_EVIDENCE/$label.txt" 2>&1 || status=$?
  printf 'Exit: %s\n' "$status" >> "$DORT_EVIDENCE/$label.txt"
  [ "$status" = 4 ]
  grep -q "$reason" "$DORT_EVIDENCE/$label.txt"
  record_state "after-$label"
  cmp "$DORT_EVIDENCE/after-activation.txt" "$DORT_EVIDENCE/after-$label.txt"
}
rm "$upstream/settings"
commit "$upstream" 'Remove pinned source'
check_blocked missing-source 'missing'
printf 'incoming settings\n' > "$upstream/settings"
printf 'settings filter=required\n' > "$upstream/.gitattributes"
commit "$upstream" 'Declare required filter'
check_blocked content-filter 'external content filter'
printf 'CLI activation, blocked incoming reviews and link checks passed.\n' > "$DORT_EVIDENCE/cli-outcome.txt"
third_link=$(readlink "$HOME/.pin")
transactions=$(ls -1 "$state_repo/transactions")
python3 "$driver" cli "$name" --label versions -- --json git versions
python3 "$driver" cli "$name" --label restore-preview -- --dry-run --json git restore-version "$head"
refused=0
python3 "$driver" cli "$name" --label restore-no-approval -- --json git restore-version "$head" || refused=$?
[ "$refused" = 2 ]
python3 "$driver" tui "$name" --label restore-cancel --size 22 100 \
  "wait:loaded." "send:'g'" "wait:v Versions" "send:'v'" "wait:Pinned versions" \
  "send:'\x1b[B'" "send:'\r'" "wait:Exact commit: $head" "wait:Active commit: $third" \
  "send:'\r'" "snap:restore-review" "send:'\x1b'" "wait:Pinned versions" "send:'\x1b'"
[ "$(ls -1 "$state_repo/transactions")" = "$transactions" ]
[ "$(readlink "$HOME/.pin")" = "$third_link" ]
python3 "$driver" tui "$name" --label restore-approve --size 17 64 \
  "wait:loaded." "send:'g'" "wait:v Versions" "send:'v'" "wait:Pinned versions" \
  "send:'\x1b[B'" "send:'\r'" "wait:Exact commit: $head" "send:'y'" "sleep:0.15" \
  "wait:Exact commit: $head" "snap:early-y" "send:'\x1b[F'" \
  "wait:y Restore pinned version" "send:'y'" "wait:Restore pinned version completed." "snap:restored"
[ "$(readlink "$HOME/.pin")" = "$retained" ]
[ "$(cat "$HOME/.pin")" = 'initial settings' ]
record_state after-tui-restore
PATH=/no-external-programs "$bin" --yes --json git restore-version "$incoming" > "$DORT_EVIDENCE/cli-restored.json"
[ "$(cat "$HOME/.pin")" = 'incoming settings' ]
[ "$(readlink "$HOME/.live")" = "$DORT_REPO/settings" ]
[ "$(cat "$HOME/.live")" = 'working tree edit' ]
[ "$(git -C "$DORT_REPO" rev-parse HEAD)" = "$head" ]
[ "$(git -C "$DORT_REPO" show-ref)" = "$refs" ]
shasum -c "$DORT_EVIDENCE/index.sha1"
record_state after-cli-restore
python3 "$driver" cli "$name" --label unpin-preview -- --dry-run --json files unpin pin
python3 "$driver" tui "$name" --label unpin-cancel --size 30 120 \
  "wait:loaded." "send:'f'" "wait:Managed" "send:'\x1b[B'" "send:'s'" \
  "wait:Switch to live" "snap:unpin-review" "send:'\x1b'"
record_state after-unpin-cancel
cmp "$DORT_EVIDENCE/after-cli-restore.txt" "$DORT_EVIDENCE/after-unpin-cancel.txt"
python3 "$driver" tui "$name" --label unpin-approve --size 30 120 \
  "wait:loaded." "send:'f'" "wait:Managed" "send:'\x1b[B'" "send:'s'" \
  "wait:y Switch to live" "send:'y'" "wait:Switch to live completed." "snap:live-again"
[ "$(readlink "$HOME/.pin")" = "$DORT_REPO/settings" ]
[ "$(<"$HOME/.pin")" = 'working tree edit' ]
record_state after-tui-unpin
printf 'initial settings\n' > "$DORT_REPO/settings"
"$bin" --yes files pin pin > "$DORT_EVIDENCE/repin.txt"
[ "$(readlink "$HOME/.pin")" = "$retained" ]
"$bin" --yes --json files unpin pin > "$DORT_EVIDENCE/cli-unpin.json"
[ "$(readlink "$HOME/.pin")" = "$DORT_REPO/settings" ]
[ "$(git -C "$DORT_REPO" show-ref)" = "$refs" ]
shasum -c "$DORT_EVIDENCE/index.sha1"
record_state after-cli-unpin
"$bin" --yes files pin pin > "$DORT_EVIDENCE/pin-before-pull.txt"
rm "$upstream/.gitattributes"
printf 'settings pulled with Git\n' > "$upstream/settings"
commit "$upstream" 'Update the checkout source'
git -C "$DORT_REPO" pull --ff-only origin main > "$DORT_EVIDENCE/git-pull.txt" 2>&1
[ "$(<"$HOME/.live")" = 'settings pulled with Git' ]
[ "$(<"$HOME/.pin")" = 'initial settings' ]
record_state after-git-pull
pulled=$(git -C "$DORT_REPO" rev-parse HEAD)
"$bin" --yes --json git incoming > "$DORT_EVIDENCE/fetch-after-pull.json"
[ "$(<"$HOME/.pin")" = 'initial settings' ]
"$bin" --yes --json git activate "$pulled" > "$DORT_EVIDENCE/activate-after-pull.json"
[ "$(<"$HOME/.pin")" = 'settings pulled with Git' ]
record_state after-activate-pulled
trap - EXIT
python3 "$driver" cleanup "$name"
python3 "$driver" doctor
