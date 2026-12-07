# Files

Adopt a real file from HOME into the repository, and manage the resulting link. This is Dort's core write path: a source copy, a manifest mapping and a link replacement as one recoverable transaction.

## Sub-features

- **Discover** (`2`): hidden `$HOME` entries and `$HOME/.config` entries, not repository sources. Marks entries Eligible / Group / Ignored.
- **Managed** (`1`): active mappings with their link state.
- **Ignored paths** (`3`): exclusions.
- **Adopt**: copy one regular file into `files/`, add a base-profile mapping, replace the destination with a symlink.
- **Add file mapping** (`n` from Managed): save a mapping for an existing repository source, then use Apply to link it.
- **Apply** (`a` from Managed): deploy all changed active links as one reviewed batch.
- **Unmanage** (`u`, or `U` for marked files): drop the mapping and keep the local file.
- **Remove**: delete the managed link, keep the repository source.
- **History**: per-operation records under `$XDG_STATE_HOME/dort/repositories/<id>/transactions/`.

## How to get to it (user POV)

Press `f` to open Managed. Press `2` for Discover or `3` for Ignored paths. In Discover, `Enter` opens details. On a wide terminal, `Tab` moves focus between the list and details without changing the selected file. `i` ignores the selected path, and Space marks or unmarks it. Press `a` to adopt the selected file or `A` to adopt marked files. Review the draft. Approving **Adopt all** copies the source and creates the link immediately. No Apply follows adoption. Press `g` to open Git.

CLI:

```sh
dort --repo "$DORT_REPO" files discover
dort --repo "$DORT_REPO" files list
dort --repo "$DORT_REPO" files add --id demorc --source files/demorc "$HOME/.demorc"
dort --repo "$DORT_REPO" files remove demorc --mode keep
```

## Driving it with drive.py (PTY harness)

Seeding a real dotfile first is required — Discover lists hidden HOME entries, and a run with only Dort's own config has nothing to find. `discover --json` returns `{"candidates": [{"entry": {...}, "link_state", "supported_for_adoption"}]}`, so the path lives at `candidates[].entry.path`, not `candidates[].path`.

```sh
python3 .pi/skills/verify-dort/drive.py cli my-proof --label discover -- \
  --json --repo @REPO files discover
```

Proven end to end on this repo:

```sh
python3 .pi/skills/verify-dort/drive.py cli my-proof --label add -- \
  --yes --repo @REPO files add --id demorc --source files/demorc @HOME/.demorc
[ -L "$HOME/.demorc" ] && readlink "$HOME/.demorc"
cat "$DORT_REPO/files/demorc"
grep -A4 demorc "$DORT_REPO/dort.toml"
ls "$XDG_STATE_HOME/dort/repositories/"*/transactions/
```

TUI reach, same run:

```sh
python3 .pi/skills/verify-dort/drive.py tui my-proof --label discover \
  "wait:loaded." "send:'f'" "wait:Managed" "send:'2'" "wait:Discover" "snap:discover"
```

## TUI adoption versus mapping

Follow [Manage your first file](../../../../docs/user/first-dotfile.md) from a fresh practice home. Seed `$HOME/.demo` before launching Dort. Choose **Create or attach**, press `Tab` to edit **Path**, and create the practice repository. Select `.demo` in **Files → Discover**, choose **Adopt**, and approve **Adopt all**. Confirm **Managed** shows **Linked**, check the link destination and source bytes, and verify the scratch directory is removed on quit. A file present only inside the repository is not a Discover candidate.

For a repository source, choose **Add file mapping** in **Files → Managed**. Use `Tab` to fill in the fields. Approve **Save manifest change**. Assert that the manifest changed and the home destination is still absent. Choose **Done**, then review and approve **Apply**. Confirm the destination is now a symlink and **Managed** shows **Linked**.

## Form pickers

Seed an inactive profile and an existing mapping with a required tool. From **Discover**, open **Adoption details** and click **Profiles (blank uses base)**. Click the inactive profile, press Esc, then reopen the picker. Confirm the profile is clear. Select it with Space and press Enter. Confirm it appears in the draft and `dort.toml` stays unchanged.

From **Managed**, select the mapping and press `e`. Open **Required tools** and confirm the saved tool is selected. Change the profiles, then open **F2 More** and press Enter on **Review changes**. Approve **Save manifest change**. Check that only the mapping profiles changed in `dort.toml` and that no link was created.

## Observable end state

An adoption worked when all four hold:

- `$HOME/<file>` is a symlink (`-L`) pointing at `$DORT_REPO/files/<source>`.
- The repository source holds the original bytes.
- `dort.toml` carries the mapping with `mode = "link"` and `profiles = ["base"]`.
- A new transaction directory exists under `$XDG_STATE_HOME/dort/repositories/<id>/transactions/`.

`files list` re-reads live state and should report `destination: Some(Symlink)`. That is the cheapest single check.

## Gotchas

- **Empty Discover.** Nothing seeded in `$HOME`, or the only entries are Dort's own config. Seed `.demorc` first.
- **`--yes` required.** Nonterminal and `--json` writes exit `2` without it, printing "write requires --yes in JSON/nonterminal mode". Pass `--dry-run` to preview without the flag.
- **`--dry-run` writes nothing.** It plans the source copy, manifest edit and link replacement, and creates no backup or journal. Confirm no destination file appeared and no transaction directory was added.
- **Adoption is destructive.** The destination is replaced by a link. Backups live under the repository, not in HOME.
- **`--confirm-remove ID`** is an extra guard beyond `--yes` for `files remove --mode remove`.
- **Approval needs the whole review.** If the review opens on a summary, choose **Full effects** (`F3`). Press `End` when **End Read** is shown. Confirm only once the footer names the `y` action.
- **`Left`/`Right` fold and unfold a tree group** when the file list has focus.
- **Preview follows links.** A selected link shows its target's content and names the followed path. Managed files preview their content too.
- **Discover names managed targets.** An already-managed target shows `Managed` with its ID and refuses adoption.
- **Groups cannot be adopted directly.** `.config` shows as Group; open it or mark its children.
- Ordinary **Apply** excludes generated files and secrets. See [Generated configuration](generated.md) and [Secrets](secrets.md) for their deployment paths.
- **Content preview reads the file.** A changed or oversized file withholds its content; the preview lists no bytes in reports.
