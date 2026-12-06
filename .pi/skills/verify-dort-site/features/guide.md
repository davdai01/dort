# User guide

## Sub-features

Direct links, guide navigation, and section links. Each page is static HTML.

## How to get to it (user POV)

Choose **Guide** in the header to open `/docs/`, or choose **Read the guide** on the homepage to open `/docs/getting-started/`. On a narrow screen, open **Browse the user guide** to see all pages.

## Driving it with Playwright

From `website/`, run `pnpm test guide.spec.ts`. The tests open the command reference directly with JavaScript disabled, check the code blocks and guide navigation, and follow a Markdown link to a section on another page. They check all guide URLs, missing pages, and the mobile menu.

## Gotchas

Use the local Wrangler preview to check status codes. Vite dev and Wrangler use different rules for serving files at directory URLs.
