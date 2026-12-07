# Homepage

## Sub-features

Product overview, responsive captures of the Dort terminal UI, guide links, and skip navigation.

## How to get to it (user POV)

Open `/`. Choose **Quick start** for installation help or **Interactive interface** for TUI keys. Press Tab first to find **Skip to content**.

## Driving it with Playwright

From `website/`, run `pnpm test --grep 'shows Dort|narrow touch'`. The desktop test checks the wide capture, skip link, and Interactive interface section link. The narrow touch test checks the compact capture and its full-size link.

## Gotchas

The guide and quick-start links stay on the site. The release link points to GitHub; the test checks its URL without opening it.
