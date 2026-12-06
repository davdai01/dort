# Dort website

The `dort.sh` homepage is a Vite build served by Cloudflare Workers Static Assets.

## Work locally

Use Node.js 22.13+ on the 22.x line, or Node.js 24+. Run these commands from `website/`:

```sh
npm ci
npm run dev
```

`npm run build` writes the static site to `dist/`. The Button, Badge, and Tabs source comes from the shadcn/ui New York registry.

## Verify

Run `npm run verify` to lint, typecheck, build, and check the Cloudflare configuration without deploying. Run the browser tests against a local Cloudflare preview:

```sh
npx playwright install --only-shell chromium
npm test
```

The tests check install links, keyboard navigation, copy, and the mobile fallback. Screenshots and failure traces stay in `test-results/`. For manual testing, run `npm run preview` and open `http://127.0.0.1:8787/`.

## Deploy to dort.sh

Deploy only when authorized to publish to `dort.sh`. The domain must be an active zone in the target Cloudflare account. The authorized deploy attaches the custom domain and Cloudflare manages its DNS record and certificate.

```sh
npx wrangler login
npm run verify
npm run deploy
```
