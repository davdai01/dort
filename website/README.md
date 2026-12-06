# Dort website

The `dort.sh` homepage is a Vite build served by Cloudflare Workers Static Assets.

## Work locally

Use Node.js 22.13+ on the 22.x line, or Node.js 24+, with pnpm 10.34.5. Run these commands from `website/`:

```sh
pnpm install --frozen-lockfile
pnpm run dev
```

`pnpm run build` writes the static site to `dist/`. The Button, Badge, and Tabs source comes from the shadcn/ui New York registry. Keep optional dependencies enabled so pnpm installs the prebuilt esbuild and workerd binaries without running their install scripts.

## Verify

Run `pnpm run verify` to lint, typecheck, build, and check the Cloudflare configuration without deploying. Run the browser tests against a local Cloudflare preview:

```sh
pnpm exec playwright install --only-shell chromium
pnpm test
```

The tests check install links, keyboard navigation, copy, and the mobile fallback. Screenshots and failure traces stay in `test-results/`. For manual testing, run `pnpm run preview` and open `http://127.0.0.1:8787/`.

## Deploy to dort.sh

Deploy only when authorized to publish to `dort.sh`. The domain must be an active zone in the target Cloudflare account. The authorized deploy attaches the custom domain and Cloudflare manages its DNS record and certificate.

```sh
pnpm exec wrangler login
pnpm run verify
pnpm run deploy
```
