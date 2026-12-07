import { expect, test } from "@playwright/test"

const guideGroups = [
  { name: "Start here", paths: ["/docs/", "/docs/getting-started/", "/docs/first-dotfile/", "/docs/another-machine/"] },
  { name: "Everyday tasks", paths: ["/docs/manage-dotfiles/", "/docs/profiles-and-tools/", "/docs/sync/"] },
  { name: "Special cases", paths: ["/docs/commands-generated/", "/docs/secrets/"] },
  { name: "Get unstuck", paths: ["/docs/safety/", "/docs/commands-recovery/"] },
  { name: "Reference", paths: ["/docs/installation/", "/docs/manifest/", "/docs/commands/", "/docs/commands-tools/", "/docs/commands-git/"] },
]
const guidePaths = guideGroups.flatMap(({ paths }) => paths)
const firstTasks = [
  { link: "Manage your first file", path: "/docs/first-dotfile/" },
  { link: "Use your setup on another machine", path: "/docs/another-machine/" },
]

test.use({ javaScriptEnabled: false })

for (const { name, entry } of [{ name: "the guide home", entry: "/docs/" }, { name: "Quick start", entry: "/docs/getting-started/" }]) {
  test(`reaches both onboarding tasks from ${name} without JavaScript`, async ({ page, baseURL }) => {
    const origins = new Set<string>()
    page.on("request", (request) => origins.add(new URL(request.url()).origin))
    const main = page.getByRole("main")

    for (const { link, path } of firstTasks) {
      expect((await page.goto(entry))?.status()).toBe(200)
      await main.getByRole("link", { name: link, exact: true }).first().click()
      await expect(page).toHaveURL(path)
      await expect(main.getByRole("heading", { level: 1 })).toHaveText(link)
      await expect(page.locator("script")).toHaveCount(0)
    }
    expect([...origins]).toEqual([baseURL])
  })
}

test("serves the command reference and grouped desktop navigation", async ({ page }, info) => {
  await page.setViewportSize({ width: 1440, height: 650 })
  expect((await page.goto("/docs/commands/"))?.status()).toBe(200)
  await expect(page).toHaveTitle("Command reference | Dort")
  await expect(page.locator("link[rel=canonical]")).toHaveAttribute("href", "https://dort.sh/docs/commands/")
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toHaveText("Command reference")
  await expect(page.locator("pre code").filter({ hasText: "dort files discover" })).toBeVisible()

  const navigation = page.getByRole("navigation", { name: "User guide" })
  await expect(navigation.getByRole("heading")).toHaveText(guideGroups.map(({ name }) => name))
  for (const { name, paths } of guideGroups) {
    const links = await navigation.getByRole("region", { name }).getByRole("link").all()
    expect(await Promise.all(links.map((link) => link.getAttribute("href"))), name).toEqual(paths)
  }
  await expect(navigation.locator('[aria-current="page"]')).toHaveText("Command reference")
  await page.screenshot({ path: info.outputPath("guide-desktop.png"), fullPage: true })

  await page.keyboard.press("Tab")
  await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused()
  await page.keyboard.press("Enter")
  await expect(page.getByRole("main")).toBeFocused()

  const lastLink = navigation.getByRole("link", { name: "Git commands" })
  await lastLink.scrollIntoViewIfNeeded()
  await expect(lastLink).toBeInViewport()
  await lastLink.click()
  await expect(page).toHaveURL("/docs/commands-git/")
})

test("opens and scrolls the grouped guide menu without JavaScript on mobile", async ({ page }, info) => {
  await page.setViewportSize({ width: 320, height: 680 })
  await page.goto("/docs/first-dotfile/")
  const navigation = page.getByRole("navigation", { name: "User guide" })
  const summary = page.getByText("Browse the user guide", { exact: true })
  await expect(navigation).toBeHidden()
  await summary.focus()
  await page.keyboard.press("Enter")
  await expect(navigation.getByRole("heading")).toHaveText(guideGroups.map(({ name }) => name))
  await expect(navigation.locator('[aria-current="page"]')).toHaveText("Manage your first file")
  await expect(navigation.getByRole("link")).toHaveCount(guidePaths.length)
  await page.screenshot({ path: info.outputPath("guide-mobile-menu.png"), fullPage: true })

  await navigation.getByRole("region", { name: "Get unstuck" }).getByRole("link", { name: "Safety and troubleshooting" }).click()
  await expect(page).toHaveURL("/docs/safety/")
  await expect(navigation).toBeHidden()
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320)
  await page.getByRole("banner").getByRole("link", { name: "Guide", exact: true }).click()
  await expect(page).toHaveURL("/docs/")
})

test("shows how to adopt and commit existing tmux settings", async ({ page }) => {
  await page.goto("/docs/first-dotfile/")
  const main = page.getByRole("main")
  await expect(main.getByText("Adopt all", { exact: true })).toBeVisible()
  await expect(main.getByText(/tmux still reads ~\/\.tmux\.conf/)).toBeVisible()
  await expect(main.getByText("git add -- dort.toml files/.tmux.conf")).toBeVisible()
  await expect(main.getByRole("link", { name: "Use your setup on another machine" })).toHaveAttribute("href", "/docs/another-machine/")
})

test("keeps published section links after reorganizing the guide", async ({ page }) => {
  const legacy = [
    ["/docs/getting-started/", "getting-started", "Getting started"],
    ["/docs/getting-started/", "installation", "Installation"],
    ["/docs/manifest/", "upgrade-from-v010", "Upgrade from v0.1.0"],
    ["/docs/commands-generated/", "generated-files", "Generated files"],
    ["/docs/commands-generated/", "repository-template-files", "Repository template files"],
    ["/docs/safety/", "recovery-and-blocked-writes", "Recovery and blocked writes"],
    ["/docs/commands/", "interactive-interface", "Interactive interface"],
  ]
  for (const [path, id, name] of legacy) {
    await page.goto(`${path}#${id}`)
    await expect(page).toHaveURL(`${path}#${id}`)
    const heading = page.getByRole("main").getByRole("heading", { name, exact: true })
    await expect(heading).toHaveAttribute("id", id)
    await expect(heading).toBeInViewport()
  }
  await page.goto("/docs/")
  await page.getByRole("main").getByRole("link", { name: "upgrading from v0.1.0", exact: true }).click()
  await expect(page).toHaveURL("/docs/manifest/#upgrade-from-v010")
})

test("serves each guide route and returns real 404s for private sources", async ({ request }) => {
  for (const path of guidePaths) {
    const response = await request.get(path)
    expect(response.status(), path).toBe(200)
    expect(response.headers()["content-type"]).toContain("text/html")
    expect(await response.text(), path).not.toMatch(/\/Users\/|\/private\/var\//)
  }
  for (const path of ["/docs/no-such-guide/", "/docs/user/README.md", "/docs/user/first-dotfile.md", "/AGENTS.md", "/scripts/guide.tsx"]) {
    expect((await request.get(path)).status(), path).toBe(404)
  }
})
