# User guide

Each page is static HTML. The guide groups pages under **Start here**, **Everyday tasks**, **Special cases**, **Get unstuck**, and **Reference**.

## How to get to it

Use **Guide** in the header to open `/docs/`, or **Quick start** on the homepage to open `/docs/getting-started/`. Both guide pages link to **Manage your first file** and **Use your setup on another machine** in the article. On a narrow screen, open **Browse the user guide** with Enter or a tap. The current page is marked, and the last group stays reachable by scrolling.

## Driving it with Playwright

From `website/`, run `pnpm test guide.spec.ts`. The tests disable JavaScript, open both entry pages, and follow their links to the first-file and second-machine guides. They check grouped navigation, active links, keyboard access, mobile scrolling, and old section links. Direct requests confirm each published page returns HTML and that raw Markdown, build files, and missing routes return 404.

Keep the desktop and mobile menu screenshots from `test-results/`. Use `pnpm test landing.spec.ts` to check the homepage's **Guide** and **Quick start** links.

## Gotchas

Use the local Wrangler preview for status checks. Vite dev and Wrangler serve directory URLs differently. When adding a Markdown page, also add it to `guideSections` in `website/scripts/guide.tsx`. The build rejects unlisted pages.
