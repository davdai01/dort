import { lstatSync, mkdirSync, readFileSync, readdirSync, unlinkSync, writeFileSync } from "node:fs"
import { join } from "node:path"
import GithubSlugger from "github-slugger"
import MarkdownIt, { type Token } from "markdown-it"
import { renderToStaticMarkup } from "react-dom/server"
import { SiteFooter, SiteHeader } from "../src/site-chrome.tsx"

const markdown = new MarkdownIt({ html: false })
const origin = "https://dort.sh"
const sourcePrefix = "/docs/user/"
const slugPattern = /^[a-z0-9]+(?:-[a-z0-9]+)*$/
const generator = "Dort guide generator"
const marker = `<meta name="generator" content="${generator}"/>`

interface GuidePage {
  file: string
  path: `/docs/${string}`
  title: string
  headingIds: Set<string>
  tokens: Token[]
}

function readPage(file: string, sourceDir: string): GuidePage {
  const slug = file.slice(0, -3)
  if (file !== "README.md" && !slugPattern.test(slug)) throw new Error(`Invalid guide filename: ${file}`)
  const tokens = markdown.parse(readFileSync(join(sourceDir, file), "utf8"), {})
  const slugger = new GithubSlugger()
  const headingIds = new Set<string>()
  let title = ""

  for (const [index, heading] of tokens.entries()) {
    if (heading.type !== "heading_open") continue
    const text = (tokens[index + 1].children ?? [])
      .filter((child) => child.type === "text" || child.type === "code_inline" || child.type === "image")
      .map((child) => child.content)
      .join("")
    const id = slugger.slug(text)
    heading.attrSet("id", id)
    headingIds.add(id)
    if (heading.tag === "h1") {
      if (title) throw new Error(`Multiple titles in ${file}`)
      title = text
    }
  }

  if (!title) throw new Error(`Missing title in ${file}`)
  return { file, path: file === "README.md" ? "/docs/" : `/docs/${slug}/`, title, headingIds, tokens }
}

function rewriteLinks(page: GuidePage, pages: ReadonlyMap<string, GuidePage>) {
  for (const token of page.tokens) {
    for (const child of token.children ?? []) {
      if (child.type !== "link_open") continue
      const href = String(child.attrGet("href") ?? "")
      const url = new URL(href, `${origin}${sourcePrefix}${page.file}`)
      if (url.origin !== origin) continue
      if (url.pathname === "/" && !url.hash) {
        child.attrSet("href", `/${url.search}`)
        continue
      }

      const path = decodeURIComponent(url.pathname)
      const target = path.startsWith(sourcePrefix)
        ? pages.get(path.slice(sourcePrefix.length))
        : [...pages.values()].find((entry) => entry.path === path)
      if (!target || (url.hash && !target.headingIds.has(decodeURIComponent(url.hash.slice(1))))) {
        throw new Error(`Broken guide link in ${page.file}: ${href}`)
      }
      child.attrSet("href", href.startsWith("#") ? href : `${target.path}${url.search}${url.hash}`)
    }
  }
}

function guideHtml(page: GuidePage, pages: GuidePage[]) {
  const nav = (
    <nav className="guide-nav" aria-label="User guide">
      <ul>
        {pages.map(({ path, title }) => (
          <li key={path}><a href={path} aria-current={path === page.path ? "page" : undefined}>{title}</a></li>
        ))}
      </ul>
    </nav>
  )

  return "<!doctype html>\n" + renderToStaticMarkup(
    <html lang="en">
      <head>
        <meta charSet="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <meta name="theme-color" content="#f6f4ed" />
        <meta name="generator" content={generator} />
        <title>{`${page.title} | Dort`}</title>
        <meta name="description" content={`Dort user guide: ${page.title}.`} />
        <link rel="canonical" href={`${origin}${page.path}`} />
        <link rel="icon" href="/dort.svg" type="image/svg+xml" />
        <link rel="stylesheet" href="/src/site.css" />
      </head>
      <body>
        <a className="skip-link" href="#main">Skip to content</a>
        <SiteHeader />
        <div className="container guide-layout">
          <div className="guide-sidebar">
            <p className="eyebrow">Documentation</p>
            {nav}
          </div>
          <details className="guide-menu">
            <summary>Browse the user guide</summary>
            {nav}
          </details>
          <main id="main" tabIndex={-1}>
            <article className="guide-article" dangerouslySetInnerHTML={{ __html: markdown.renderer.render(page.tokens, markdown.options, {}) }} />
          </main>
        </div>
        <SiteFooter />
      </body>
    </html>,
  ) + "\n"
}

function ensureDir(path: string) {
  if (!lstatSync(path, { throwIfNoEntry: false })) mkdirSync(path)
  if (!lstatSync(path).isDirectory()) throw new Error(`Not a generated guide directory: ${path}`)
}

export function generateGuide(siteDir: string) {
  const sourceDir = join(siteDir, "../docs/user")
  const outputDir = join(siteDir, "docs")
  const firstFiles = ["README.md", "getting-started.md", "manifest.md", "commands.md", "safety.md"]
  const files = readdirSync(sourceDir, { withFileTypes: true })
    .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
    .map(({ name }) => name)
    .sort()
  if (!files.includes("README.md")) throw new Error("Missing docs/user/README.md")
  const pages = [...firstFiles.filter((file) => files.includes(file)), ...files.filter((file) => !firstFiles.includes(file))]
    .map((file) => readPage(file, sourceDir))
  const index = new Map(pages.map((page) => [page.file, page]))
  for (const page of pages) rewriteLinks(page, index)

  ensureDir(outputDir)
  const entries = pages.map((page) => {
    const dir = join(outputDir, page.path.slice("/docs/".length))
    ensureDir(dir)
    const entry = join(dir, "index.html")
    const stat = lstatSync(entry, { throwIfNoEntry: false })
    if (stat && !stat.isFile()) throw new Error(`Not a generated guide file: ${entry}`)
    const previous = stat ? readFileSync(entry, "utf8") : ""
    if (stat && !previous.includes(marker)) throw new Error(`Refusing to overwrite ${entry}`)
    const html = guideHtml(page, pages)
    if (previous !== html) writeFileSync(entry, html)
    return entry
  })

  for (const dir of readdirSync(outputDir, { withFileTypes: true })) {
    if (!dir.isDirectory() || !slugPattern.test(dir.name)) continue
    const entry = join(outputDir, dir.name, "index.html")
    if (entries.includes(entry) || !lstatSync(entry, { throwIfNoEntry: false })?.isFile()) continue
    if (readFileSync(entry, "utf8").includes(marker)) unlinkSync(entry)
  }

  return entries
}
