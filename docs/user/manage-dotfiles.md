# Manage dotfiles

A mapping tells Dort where the source file lives and where you want to use it. For example, `files/editorrc` is a source inside your repository. `~/.editorrc` is the destination in your home folder. When the file is **Linked**, opening `~/.editorrc` reads the repository file.

## Start with a file in your home folder

Use **Adopt** to bring an existing regular file into your repository. Keep credentials out of ordinary mappings. Use [Secrets](secrets.md) for private material.

1. Open **Files**, then **Discover**. Select an eligible file and choose **Adopt**. If Discover doesn't list the file, use **Manual adopt** in **F2 More** and enter its path.
2. Check the paths in the draft, then choose **Review read-only preview**. Read the source copy, mapping, and link replacement. Choose **Full effects** (`F3`) if offered and use `End` if the footer says **End Read**.
3. Approve when **Adopt all** appears. Dort copies the file, saves the mapping, and links the destination immediately. Check for **Linked** in **Managed**. For a complete example with an existing config file, see [Manage your first file](first-dotfile.md).

## Start with a file already in the repository

1. In **Files**, open **Managed** and choose **Add file mapping** (`n`). Press `Tab` to edit the fields. Give the mapping an ID such as `editor`. Enter `files/editorrc` as **Repository source** and `~/.editorrc` as **Home destination**. Blank profiles use `base`.
2. Choose **Review changes**. Approve **Save manifest change**. This saves the mapping and leaves the home path alone. Choose **Done** to return to **Managed**.
3. Choose **Apply** (`a`) in **Managed**. It reviews all active links. To review only the new mapping, mark it with `Space` and choose **Apply marked** instead. Read the effects and approve **Confirm changes**. Choose **Done**. Check that the file says **Linked**.

If Dort reports a conflict at the destination, read the reason in the file's details. Keep any unexpected file until you've decided what to do with it. See [common blockers](safety.md#common-blockers).

## Edit or stop managing a file

- To change a live file's contents, edit the repository source. Live links use those edits immediately. To keep a link at an approved commit instead, see [Update pinned files from Git](sync.md).
- To change its profiles or required tools, select the row in **Managed** and choose **Edit file mapping**. Saving changes the mapping only. To change a live link's source or destination, unmanage it first, then add the new mapping. If you kept a local file at the intended destination, move it aside before applying the new link or adopt it instead.
- To stop managing a link, select it in **Managed** and use **F2 More**. **Unmanage** removes the mapping and leaves a regular local copy in place of the link. **Delete link** removes the mapping and link without leaving a local copy. Both keep the repository source. Review the destination before approving.

## Move links between repositories

Use these workflows when an older repository and a newer one list the same Home paths. Both review before writing, keep the repository files, manifest and registration in place, and can be undone from **Recovery**.

- **Unmanage an old repository.** Select the old repository in **Overview**, open **F2 More**, and choose **Unmanage repository**. Review every installed link, including inactive profiles, and any skipped entries with reasons. Dort copies the bytes currently in use to regular Home files. For a pinned link this is the retained pinned version, not newer checkout bytes. Only pins replaced by the copied links are released.
- **Take over links in a new repository.** Open **Files / Managed** for the new repository, select an active link mapping, or mark the ones you want with `Space`. Choose **Take over links** (`L`). In a blocked **Apply** review, press `L` to review the selected or marked links, or **Esc** to go back and change marks. Check each previous and proposed link, whether the contents match, differ or cannot be compared, any blocked rows, and the exact pins released. Unselected pins and other mappings stay with the old repository. Ordinary **Apply** for the remaining files is unchanged.

Approval is separate from review. Read to the end, press `y` to write, or `Esc` to cancel with nothing changed.
