# Homepage

## Sub-features

Product overview, links to the guide and releases, and skip navigation.

## How to get to it (user POV)

Open `/`. Choose **Read the guide**, or press Tab first to find **Skip to content**.

## Driving it with Playwright

From `website/`, run `ppnpm test --grep 'shows Dort'`. The test opens `/`, verifies the heading and link targets, and uses the skip link to focus the main content. It also checks the favicon and expects HTTP 404 at `/missing`.

## Gotchas

The guide and quick-start links stay on the site. The release link points to GitHub; the test checks its URL without opening it.
