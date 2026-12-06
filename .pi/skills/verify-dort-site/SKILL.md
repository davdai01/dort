---
name: verify-dort-site
description: Verify the Dort website in Chromium against a local Cloudflare preview. Use for the user guide, homepage, install tabs, clipboard, and mobile layout changes.
---

# Verify the Dort website

## Launch

From the repo root:

```sh
cd website
pnpm install --frozen-lockfile
pnpm exec playwright install --only-shell chromium
```

`pnpm test` builds the site, starts Wrangler locally on `127.0.0.1:18787`, and waits for a response before running the browser tests. The homepage test checks for HTTP 200. It needs no Cloudflare login. Keep one test run per worktree because builds share `dist/`. Use a separate worktree and set `DORT_TEST_PORT` to an unused port for a parallel run.

## Doctor

From `website/`, run `node --version`, `pnpm ls --depth=0`, and `pnpm exec playwright install --list`. Check the Node.js version against `package.json` and look for Chromium Headless Shell in the browser list. If the port is busy, use another port. The tests refuse to reuse an existing server.

## Drive

Run `pnpm test` for every journey or add `--grep 'test name'` for one. See the [feature map](features/README.md) for selectors and expected results.

## Evidence

Keep `website/test-results/` or pass `--output /absolute/path` to save evidence elsewhere. The homepage and guide tests save desktop and mobile screenshots. Failed tests retain a trace. The install test compares the actual clipboard contents with the visible command without executing it.

## Cleanup

Playwright stops its own preview when the run ends. Leave the screenshots and traces in the output directory. If you started a manual preview with `pnpm run preview`, stop it with Ctrl+C.
