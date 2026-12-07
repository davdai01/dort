# Contributing to Dort

Bug reports, feature suggestions, documentation, and code changes are welcome.
Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Report a problem or suggest a change

- Check the [user guide](docs/user/README.md) and search [existing issues](https://github.com/katesongsy/dort/issues) first.
- Use the [issue templates](https://github.com/katesongsy/dort/issues/new/choose) for bugs and feature requests.
- Report suspected vulnerabilities privately using the [security policy](SECURITY.md).

Before posting, remove secrets and personal details from dotfiles, manifests,
logs, screenshots, and patches. Use sample files when you can.

## Build and test

Install [Rust with rustup](https://rustup.rs/) and Python 3. The repository pins
the Rust version in [`rust-toolchain.toml`](rust-toolchain.toml).

From the repository root:

```sh
cargo build --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
python3 scripts/test.py full
```

See the [validation guide](docs/validation.md) for focused tests and extra checks.

## Open a pull request

1. For a large change, open an issue first to discuss the scope.
2. Keep the pull request focused. Add tests for behavior changes and update the
   [user guide](docs/user/README.md) when a workflow changes.
3. Give new configuration options a TUI flow that validates changes before
   saving. For new TUI designs, follow the [design guide](docs/design-system.md).
4. Describe what changed, link related issues, and list the checks you ran.
   Include before-and-after captures for visible TUI changes.
