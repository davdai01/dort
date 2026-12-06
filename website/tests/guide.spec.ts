import { expect, test } from "@playwright/test"

const guidePaths = [
  "/docs/",
  "/docs/getting-started/",
  "/docs/manifest/",
  "/docs/commands/",
  "/docs/safety/",
  "/docs/commands-generated/",
  "/docs/commands-git/",
  "/docs/commands-recovery/",
  "/docs/commands-tools/",
  "/docs/secrets/",
  "/docs/sync/",
]

test.use({ javaScriptEnabled: false })

test("serves the guide directly and follows Markdown links without JavaScript", async ({ page, baseURL }, info) => {
  await page.setViewportSize({ width: 1440, height: 1000 })
  const origins = new Set<string>()
  page.on("request", (request) => origins.add(new URL(request.url()).origin))

  expect((await page.goto("/docs/commands/"))?.status()).toBe(200)
  await expect(page).toHaveTitle("Command reference | Dort")
  await expect(page.locator("link[rel=canonical]")).toHaveAttribute("href", "https://dort.sh/docs/commands/")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Command reference")
  await expect(page.locator("script")).toHaveCount(0)
  await expect(page.locator("pre code").filter({ hasText: "dort files discover" })).toBeVisible()
  const navigation = page.getByRole("navigation", { name: "User guide" })
  await expect(navigation.getByRole("link", { name: "Command reference", exact: true })).toHaveAttribute("aria-current", "page")
  const links = await navigation.getByRole("link").all()
  expect((await Promise.all(links.map((link) => link.getAttribute("href")))).sort()).toEqual([...guidePaths].sort())
  await page.screenshot({ path: info.outputPath("guide-desktop.png") })

  await page.keyboard.press("Tab")
  await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused()
  await page.keyboard.press("Enter")
  const main = page.getByRole("main")
  await expect(main).toBeFocused()
  await main.getByRole("link", { name: "User guide" }).click()
  await expect(page).toHaveURL("/docs/")
  await expect(main.getByRole("table")).toBeVisible()
  await main.getByRole("link", { name: "Upgrade from v0.1.0" }).click()
  await expect(page).toHaveURL("/docs/manifest/#upgrade-from-v010")
  const heading = main.getByRole("heading", { name: "Upgrade from v0.1.0" })
  await expect(heading).toHaveAttribute("id", "upgrade-from-v010")
  await expect(heading).toBeInViewport()
  expect([...origins]).toEqual([baseURL])
})

test("opens the guide menu without JavaScript on mobile", async ({ page }, info) => {
  await page.setViewportSize({ width: 320, height: 680 })
  await page.goto("/docs/")
  const navigation = page.getByRole("navigation", { name: "User guide" })
  await expect(navigation).toBeHidden()
  await page.getByText("Browse the user guide", { exact: true }).click()
  await expect(navigation.getByRole("link")).toHaveCount(guidePaths.length)
  await page.screenshot({ path: info.outputPath("guide-mobile-menu.png") })
  await navigation.getByRole("link", { name: "Getting started" }).click()
  await expect(page).toHaveURL("/docs/getting-started/")
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Getting started")
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320)
  await page.getByRole("banner").getByRole("link", { name: "Dort" }).click()
  await expect(page).toHaveURL("/")
})

test("serves each guide route and returns real 404s outside the published pages", async ({ request }) => {
  for (const path of guidePaths) {
    const response = await request.get(path)
    expect(response.status(), path).toBe(200)
    expect(response.headers()["content-type"]).toContain("text/html")
  }
  for (const path of ["/docs/no-such-guide/", "/docs/user/README.md", "/AGENTS.md", "/scripts/guide.tsx"]) {
    expect((await request.get(path)).status(), path).toBe(404)
  }
})
