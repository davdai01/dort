# Getting started

Dort runs on macOS, Linux, and WSL. To manage a repository, keep a trusted Git executable on PATH.

## Installation

Install the latest release:

```sh
curl -fsSL https://raw.githubusercontent.com/katesongsy/dort/main/install.sh | bash
```

The installer verifies the download. If it prints a line to add Dort to your PATH, run that line before opening Dort.

```sh
dort
```

On first launch, Dort opens **Overview**. Choose **Create or attach** to create a local repository or register a Git checkout you already have. Choose **Clone repository** to get a copy of a configured repository.

- [Manage your first file](first-dotfile.md) to bring an existing config file into Git.
- [Use your setup on another machine](another-machine.md) if you already have a configured repository.

Use `F1` for help with the current screen and `q` to quit.

### Script

See [installer options](installation.md#script) to select a release, change the install location, or skip prerequisite installs.

### Homebrew

If you already use Homebrew, see [install with Homebrew](installation.md#homebrew).

### Prebuilt archives

See [download and verify a release archive](installation.md#prebuilt-archives).

### Cargo or source

See [install with Cargo or build from a checkout](installation.md#cargo-or-source).

## Use an existing repository

Follow [Use your setup on another machine](another-machine.md) to clone or attach a Git repository that has a valid `dort.toml`.

## Tools

See [Choose profiles and check tools](profiles-and-tools.md) to check what is installed or review a missing-tool install.

## Next steps

Read [Safety and troubleshooting](safety.md) before adopting files or approving package-manager commands. Find other tasks in the [user guide](README.md).
