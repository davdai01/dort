# Generated files and templates

[User guide](README.md) · [Command reference](commands.md)

## Interactive interface

### Generated files

In **Files**, press `4` to open **Generated**. Press `s` or choose **New generated file**. Enter a file ID and a Home destination. Press `Tab` or `Shift+Tab` to move between fields. In **Template**, `Enter` adds a newline. Use the arrows, `Home`, and `End` to edit, or paste several lines at once. Jinja tags are colored here and in a template source view, so expressions, statements, comments, strings and keywords read apart. Keep secrets out of templates and inputs.

Templates use Jinja. Use `{{ name }}` or `{{ inputs.name }}` for a manifest input. Use `{{ host.os }}` for the operating system or `{{ host.hostname }}` for the hostname. Every host value is read from this computer with no setup. See [Jinja templates](manifest.md#jinja-templates) for examples and all host values.

Press `Tab` to the **Template content** row, then `Space` or `Enter` to open **Template content**. The list offers three choices. **In dort.toml** keeps a short template with the mapping. **Existing template file** opens the template file picker and saves a path under `templates/`. **New template file** asks for a path such as `templates/editor.jinja` and keeps its text in **Template**. Use the arrows or a click to select, `Enter` to apply, and `Esc` to keep the draft unchanged. The review shows the folder, the escaped text, mode `0644`, the mapping destination and the rendered output. One approval writes the file and the mapping. When the mapping is not written, the file stays and the result names its path; approving the same draft again writes the mapping alone.

Choose **Open in editor** (`F5`) to edit the template in an external editor. Set `VISUAL` or `EDITOR` before starting Dort, for example `VISUAL='code --wait'`. Dort tries `VISUAL` first. Choose an editor command that waits until you close the file. The editor gets a temporary copy of the template. Save and exit the editor to return to the draft.

Press Esc to leave the field, then Enter to continue. You can also click **Continue**. Leave unused inputs unset. Use `F6` to set an empty string or unset a value. **Referenced** marks fields the template may use, even in branches that do not run. For `{{ local.name }}`, press `Space` or click to declare the name.

Choose **Review generated file** after entering inputs. Check the resolved values, their sources, and the output. Press `y` when **Save generated file** is ready. Esc from review returns to the draft. Leaving with unsaved changes asks whether to discard them. If a declared local input needs a value, choose **Save declaration only**. Saving changes only `dort.toml`.

Select the saved file and open **Local inputs** (`l`). Select a name and press `Enter` to set its value. Blank sets an empty string. **Clear** (`F6`) makes a set value unset. Review the change, scroll to the end, then press `y` to save it only on this machine. Keep secrets out of local inputs. Preview again to see the new output before deployment.

Select a saved template in **Generated**. Press `Enter` or `v` for **Preview generated file**. Scroll with the arrows or page keys. `End` jumps to the end of the output. `Esc` returns to the selected template. Press `e` for **Edit generated file**. Open **Files / Templates** to edit a repository template file. `F3` opens the details pane, which offers **Preview**, **Edit** and **Inputs** for the selected template.

The preview shows the resolved inputs and their sources, the proposed output, and the file's status. **Update available** means the template output or permissions changed while the deployed file stayed the same. A local edit, permission change or deletion takes precedence. The preview leaves your local file alone.

Press `h` in **Generated** for **Host values**. The page lists `host.os`, `host.arch`, `host.user`, `host.hostname`, `host.home` and `host.config_home` with the text this computer supplies. Values are read when you open the page, and nothing needs enabling. A value this computer cannot read shows the reason instead. `Esc` returns to **Generated**.

For a new file, choose **Review deployment** (`R`). Read the destination, permissions and escaped output. Scroll to the end, then press `y` when **Deploy generated file** appears. `Esc` cancels the review.

When the preview says **Update available**, choose **Review update** (`R`). Read the permission change and the exact lines marked `OLD` and `NEW`. Scroll to the end, then press `y` when **Update generated file** appears.

Press `d` on a saved generated file for **Delete generated file**. Read the review. It names the deployed Home file and the template file, and both stay in place. Only the mapping leaves `dort.toml`, so the deployment record still knows the file. Scroll to the end, then press `y`. The result names the private copy of the previous manifest, and the row leaves the page.

For local edits or changed permissions, **Review replacement** (`R`) compares the exact local file with the proposed output. Dort keeps the local file at the private path shown in the review if you approve. For a tracked deletion, **Review recreation** (`R`) shows the exact output and permissions. Dort creates the file only if the destination is still missing and its folder already exists. Scroll to the end before pressing `y`. Press `Esc` to keep the local file or leave it missing.

### Repository template files

Press `5` in **Files** to open **Templates**. The list shows repository paths, mapping counts, and whether you can edit each path. Wide terminals read the selected source on the right; `Tab` moves focus, the arrow keys scroll, and `Esc` returns to the list. Press `Enter` to view the selected source full screen without rendering it. Narrow terminals show the source after `Enter`. Template text colors Jinja tags. **Read only** files can be viewed but not edited here.

Press `s` for **New template file**, or press `Enter` in an editable source view. For a new file, enter a repository-relative path such as `templates/editor.jinja`. When `templates/` is missing, the review creates it first with mode `0755`. A subfolder you name must already exist. Dort edits only `.jinja` files under `templates/`.

Press `d` on an editable row for **Delete template file**. Dort deletes the file only when no mapping uses it, and names every mapping that does. The review shows the text and the private path that keeps the file. The file moves there instead of being unlinked. The source view offers **Edit template file** on `Enter` and **Delete template file** on `d` for editable files.

Use `Tab` to move between fields. In **Template**, `Enter` adds a line. Press `Esc` to leave the field, then `Enter` to review. Read the escaped source and scroll to the end before pressing `y`. Saving leaves mappings and Home files unchanged. An edit shows the private paths where Dort kept the reviewed and replaced copies. Keep secrets out of template files.

Choose **Open in editor** (`F5`) in the template field to edit the draft in `VISUAL` or `EDITOR`. The editor gets a temporary copy, and only the draft changes. Save and exit the editor to return to the field.

## CLI

### List, view, or change template files

```sh
dort files templates list
dort files templates show templates/editor.jinja
dort --dry-run files templates create templates/editor.jinja --from ./draft.jinja
dort --yes files templates create templates/editor.jinja --from ./draft.jinja
dort --dry-run files templates edit templates/editor.jinja --from ./draft.jinja
dort --yes files templates edit templates/editor.jinja --from ./draft.jinja
dort --dry-run files templates delete templates/editor.jinja
dort --yes files templates delete templates/editor.jinja
```

Use a regular UTF-8 file for `--from`. Keep secrets out of the proposed text. When `templates/` is missing, `create` makes it with mode `0755` first. A named subfolder must already exist. `delete` refuses a file that any mapping uses and moves the file to private state instead of unlinking it. Review with `--dry-run`, or omit `--yes` in a terminal to review and confirm. `--json` gives the exact text for `show` and `--dry-run`. If a write needs attention, inspect the template and any retained copy before retrying.

### Preview a generated file

```sh
dort --repo PATH files preview-generated editor-settings
dort --repo PATH --json files preview-generated editor-settings
```

Renders the template with its declared inputs. If Dort recorded the deployment, the status distinguishes template changes from local edits, permission changes, and deletion. A file over 128 KiB or one that cannot be read safely stays unverified. Dort never reads the contents of an unrecorded destination. JSON includes the status, proposed text, and resolved values with their sources. No files are written.

### Read or change local inputs

```sh
dort files local-inputs editor-settings
dort --dry-run files set-local-input editor-settings editor vim
dort --yes files set-local-input editor-settings editor vim
dort --yes files clear-local-input editor-settings editor
```

Use the registered repository and the declared name without `local.`. Use `--repo PATH` to select another registered repository. Pass `''` to set an empty string. Clearing unsets the value and keeps its declaration. These commands leave the manifest and generated file in place. JSON reads and dry runs show the selected values; write results report only what changed. Never pass secrets as values.

### Deploy a generated file

```sh
dort --dry-run files deploy-generated editor-settings
dort files deploy-generated editor-settings
dort --json --dry-run files deploy-generated editor-settings
dort --json --yes files deploy-generated editor-settings
```

Review the destination, permissions, resolved inputs, and exact rendered output before confirming. Use a registered repository. JSON and nonterminal writes require `--yes`.

First deployment creates one regular file at a missing path below HOME. Create the destination folder first. Dort refuses symlinks, shared writable folders, protected paths, inactive profiles and files with tool requirements. The default mode is `0600`. The mode cannot grant group or other users write access.

A successful first deployment records what Dort wrote. If recording fails, Dort leaves the file in place and warns that future previews may not be able to verify it. A pre-existing file without a record stays untouched, even if it matches the template. If you delete a recorded file, first deployment cannot recreate it. Bulk file apply and environment apply do not deploy templates.

### Update a generated file

```sh
dort files update-generated editor-settings --dry-run
dort files update-generated editor-settings
dort --json --dry-run files update-generated editor-settings --profile dev
dort --json --yes files update-generated editor-settings --profile dev
```

Dort updates only a file that still matches its last deployment. Read the resolved inputs, permission changes, escaped content changes, and final newline status. If the full review cannot fit, split the change into smaller steps. JSON and nonterminal writes require `--yes`. A dry run cannot approve a later write.

The update replaces the file and keeps the previous file in a private folder beside it. Dort reports the path. The destination filesystem must support exchanging the two files. A local edit, permission change or deletion prevents an update.

### Replace or recreate a tracked generated file

```sh
dort files replace-generated editor-settings --dry-run
dort files replace-generated editor-settings
dort files recreate-generated editor-settings --dry-run
dort files recreate-generated editor-settings
```

`replace-generated` requires local edits or changed permissions. Read the escaped comparison, permission changes and private path. Dort keeps the exact local file at that path on success. As with an update, the filesystem must support exchanging files.

`recreate-generated` requires a tracked deletion and an existing, safe destination folder. Read the exact escaped output and permissions. Dort leaves any file that appears at the destination untouched. The filesystem must support moving a file without replacing an existing one.

JSON and nonterminal writes require `--yes`. A dry run never writes or approves a later run.

### Delete a generated mapping

```sh
dort files delete-generated editor-settings --dry-run
dort files delete-generated editor-settings
dort --json --dry-run files delete-generated editor-settings
dort --json --yes files delete-generated editor-settings
```

Removes one `mode = "template"` mapping from `dort.toml`. The deployed Home file and the template file stay in place, and the deployment record keeps the file, so adding the same mapping again finds it. Dort refuses a link or secret mapping, an unregistered repository and a manifest that changed since the review. Read the review, then approve. The result names the deployed file, the template file and the private copy of the previous manifest.
