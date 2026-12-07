# Manage your first file

Create a practice repository, adopt a sample dotfile, and check that Dort linked it. You need [Dort](getting-started.md#installation) and a trusted Git executable on PATH. Use only the sample file, not your real dotfiles.

## Open a practice home

Paste this block into a shell such as Bash or Zsh. The parentheses run it in a subshell, so your usual home and working directory stay in place. When Dort exits, the shell removes only the practice directory it created.

```sh
(
  scratch=$(mktemp -d "${TMPDIR:-/tmp}/dort-practice.XXXXXX") || exit 1
  trap 'rm -rf -- "$scratch"' EXIT
  cd -P "$scratch" || exit 1
  export HOME="$PWD/home"
  export XDG_CONFIG_HOME="$HOME/.config"
  export XDG_STATE_HOME="$HOME/.local/state"
  mkdir -p "$HOME" || exit 1
  printf 'hello\n' > "$HOME/.demo" || exit 1
  dort
)
```

## Create the repository

1. In **Overview**, choose **Create or attach** (`n`).
2. Press `Tab` to edit **Path**, then enter `repo`. This name creates a new folder inside the practice directory.
3. Choose **Review read-only preview**. Check the path, then approve **Confirm changes**. If the footer says **End Read**, press `End` to reach the last effect before approving. The setup result names the new repository. Choose **Done**.

## Adopt the sample file

Adoption copies a file into Git's working tree. Never adopt credentials as ordinary files. Use [Secrets](secrets.md) for credentials, and read [Safety](safety.md#sensitive-content) before adopting real files.

1. Open **Files** (`f`), then **Discover** (`2`). Discover finds hidden files in your home folder, so `.demo` appears as **Eligible**.
2. Select `.demo` and choose **Adopt** (`a`). Keep the suggested ID `demo` and source `files/.demo`. Leave **Profiles** blank to use `base`.
3. Choose **Review read-only preview**. Check that Dort will copy `.demo` to `files/.demo` in the repository and replace the home file with a link to that copy. If you see a summary, choose **Full effects** (`F3`). Press `End` if the footer says **End Read**.
4. When **Adopt all** appears, press `y`. The review contains only the sample file. Dort copies it and creates the link in the same operation. No separate **Apply** is needed.
5. Open **Managed** (`1`). The `demo` row says **Linked**. Press `Enter` on the row to inspect the source and destination.

Press `q` to quit and remove the practice directory. Next, learn to [manage your own dotfiles](manage-dotfiles.md) or [share your setup with another machine](another-machine.md).
