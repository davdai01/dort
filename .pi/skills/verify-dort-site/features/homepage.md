# Homepage

## Sub-features

Product overview, links to the guide and releases, and skip navigation.

## How to get to it (user POV)

Open `/`. Choose **Read the guide**, or press Tab first to find **Skip to content**.

## Driving it with Playwright

From `website/`, run `npm test -- --grep 'shows Dort'`. The test opens `/`, verifies the heading and link targets, and uses the skip link to focus the main content. It also checks the favicon and expects HTTP 404 at `/missing`.

## Gotchas

The link targets point to GitHub. This test checks their URLs without depending on GitHub being reachable.
