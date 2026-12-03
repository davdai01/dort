# Update pinned files from Git

A live link reads its file from the checkout. Edits and branch switches can change what you use immediately. A pinned link reads a retained file for one exact commit. Fetch cannot change a pinned link.

## Pin a live link

Use a live link if an app needs to edit the source. Dort keeps pinned copies read-only and cannot switch a pin back to live.

1. Apply your file mapping as a live link and commit its source. The checkout source must match the committed content and executable bit.
2. Open **Files / Managed**, select the live link, and choose **Pin version** (`p`). Or run `dort files pin ID`.
3. Review and approve the link change. The first pin uses `HEAD`. Other pins in the same repository use the group's existing commit.

Use the file details or `dort files list` to distinguish live and pinned links. Run `dort files pins` to see the active commit and check all pins, including inactive ones.

## Check incoming and activate a commit

1. Open **Git** (`g`) and choose **Check incoming** (`i`). Leave the remote and branch blank to use the checkout's upstream. Without an upstream, Dort uses `origin` and the current branch, or `main` for a detached checkout. You can choose a configured remote name, an absolute local Git path, or a credential-free HTTPS URL.
2. Press `Tab` to enter a different remote or branch. Review and approve the fetch. Dort writes to a private inbox. The checkout, index, branch references, and Home files stay in place.
3. If a new version is available, read the path list and the pinned link changes. Approve activation separately. `Esc` leaves your current version in use. For a long review, use `End` and wait for the approval action before pressing `y`.

The CLI uses two commands:

```sh
dort git incoming --remote origin --branch main
dort git activate FULL_COMMIT_ID
```

Copy the full commit ID from the incoming review. Use `--dry-run` to preview either command without writing or fetching. Non-interactive writes require `--yes` on each command. Activation uses the exact commit even if the remote branch moves again. It changes pinned links only. Paths in the review may include tool or secret declarations. Sync never installs tools, deploys secrets, or displays file bodies.

## Fix a blocked pin

- **Home link changed.** Move the unexpected file or link aside. Select the pinned row and choose **Repair pin** (`p`), or run `dort files repair-pin ID`. Repair restores a missing link and never replaces an unrelated file.
- **Pin no longer matches its mapping.** Restore its original ID, source and Home path. Broken or missing retained files never fall back to checkout content. Restore Dort's private state from a trusted backup.
- **Incoming history or source is invalid.** Check the correct branch or restore the missing source upstream. Dort refuses rewinds, divergent history, external content filters, and unsupported Git settings. Dort never runs Git hooks.
- **Activation stopped partway through.** Open **Recovery** and review the interrupted pin operation. On the CLI, use `dort recovery list` and `dort recovery rollback REPOSITORY_ID OPERATION_ID`. Recovery restores the previous links if the observed files still match.

Keep Dort's private state on the same filesystem as the pinned links. Keep a backup of that state. Dort retains earlier files and fetched commits without automatic cleanup. Pin destinations must use ASCII paths. Dort supports local repositories and credential-free HTTPS remotes with full history. Use the main checkout for sync. Do not use an older Dort binary to write against pin state.
