import { devices, expect, test } from "@playwright/test"

const installMethods = [
  { name: "Install script", command: "curl -fsSL https://raw.githubusercontent.com/katesongsy/dort/main/install.sh | bash" },
  { name: "Homebrew", command: "brew install katesongsy/tap/dort" },
  { name: "Cargo", command: "cargo install dort --locked" },
] as const

test("shows Dort and links to its documentation", async ({ page }, info) => {
  await page.setViewportSize({ width: 1440, height: 1000 })
  const response = await page.goto("/")
  expect(response?.status()).toBe(200)
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/Your dotfiles,\s*in the terminal\./)
  const capture = page.getByRole("img", { name: /Files view lists/ })
  await expect(capture).toBeInViewport()
  await expect(capture).toHaveJSProperty("currentSrc", new URL("/tui-files-wide.svg", page.url()).href)
  await expect.poll(() => capture.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0)
  expect((await capture.boundingBox())?.width).toBeGreaterThan(600)
  await expect(page.locator("figcaption")).toContainText("Files view, showing managed dotfiles.")
  await expect(page.locator("link[rel=canonical]")).toHaveAttribute("href", "https://dort.sh/")
  await expect(page.getByRole("link", { name: "Quick start" })).toHaveAttribute("href", "/docs/getting-started/")
  await expect(page.getByRole("navigation", { name: "Main navigation" }).getByRole("link", { name: "Guide" }))
    .toHaveAttribute("href", "/docs/")
  await expect(page.getByRole("link", { name: "Browse release archives" })).toHaveAttribute("href",
    "https://github.com/katesongsy/dort/releases",
  )
  expect((await page.request.get("/dort.svg")).status()).toBe(200)
  expect((await page.request.get("/missing")).status()).toBe(404)
  await page.evaluate(() => document.fonts.ready)
  await page.screenshot({ path: info.outputPath("desktop.png"), fullPage: true })

  await page.keyboard.press("Tab")
  await expect(page.getByRole("link", { name: "Skip to content" })).toBeFocused()
  await page.keyboard.press("Enter")
  await expect(page.getByRole("main")).toBeFocused()
  await page.getByRole("link", { name: "Interactive interface" }).click()
  await expect(page).toHaveURL("/docs/commands/#interactive-interface")
  await expect(page.getByRole("heading", { name: "Interactive interface" })).toBeInViewport()
})

test("copies each published install command using keyboard controls", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"])
  await page.goto("/")
  await page.getByRole("link", { name: "Install Dort" }).click()
  await expect(page).toHaveURL(/#install$/)
  const install = page.getByRole("region", { name: "Install Dort" })
  await expect(install).toBeFocused()
  await page.keyboard.press("Tab")

  for (const [index, { name, command }] of installMethods.entries()) {
    if (index > 0) await page.keyboard.press("ArrowRight")
    const tab = install.getByRole("tab", { name, selected: true })
    await expect(tab).toBeFocused()
    const panel = install.getByRole("tabpanel")
    await expect(panel.locator("code")).toHaveText(command)
    await expect(panel.getByRole("status")).toBeEmpty()
    const copy = panel.getByRole("button", { name: "Copy" })
    await copy.focus()
    await page.keyboard.press("Enter")
    await expect(panel.getByRole("status")).toHaveText("Copied to clipboard.")
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(command)
    await tab.focus()
  }
})

test("offers a manual copy option on a narrow touch screen", async ({ browser }, info) => {
  const context = await browser.newContext({
    ...devices["iPhone SE"],
    viewport: { width: 320, height: 680 },
    baseURL: info.project.use.baseURL,
    reducedMotion: "reduce",
  })
  try {
    await context.addInitScript(() => {
      Object.defineProperty(navigator, "clipboard", {
        value: { writeText: () => Promise.reject(new Error("Clipboard blocked")) },
      })
    })
    const page = await context.newPage()
    await page.goto("/")
    const capture = page.getByRole("img", { name: /Files view lists/ })
    await expect(capture).toBeVisible()
    await expect(capture).toHaveJSProperty("currentSrc", new URL("/tui-files-compact.svg", page.url()).href)
    await expect.poll(() => capture.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0)
    expect((await capture.boundingBox())?.width).toBeGreaterThan(270)
    await expect(page.getByRole("link", { name: "Open full-size capture" })).toBeVisible()
    await page.evaluate(() => document.fonts.ready)
    await page.screenshot({ path: info.outputPath("mobile-hero.png") })
    await page.screenshot({ path: info.outputPath("mobile.png"), fullPage: true })
    await page.getByRole("link", { name: "Install Dort" }).tap()
    await page.getByRole("button", { name: "Copy" }).tap()
    await expect(page.getByRole("status")).toHaveText("Clipboard unavailable. Select the command and copy it manually.")
    await page.getByRole("tab", { name: "Homebrew" }).tap()
    await expect(page.getByRole("tabpanel").locator("code")).toHaveText(installMethods[1].command)
    await expect(page.getByRole("status")).toBeEmpty()
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320)
  } finally {
    await context.close()
  }
})
