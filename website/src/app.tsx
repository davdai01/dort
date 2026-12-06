import { ArrowDown, ArrowUpRight, Check, FileCode, GitBranch, Minus, Terminal } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Install } from "./install"

const links = {
  github: "https://github.com/katesongsy/dort",
  guide: "https://github.com/katesongsy/dort/blob/main/docs/user/getting-started.md",
  releases: "https://github.com/katesongsy/dort/releases",
} as const satisfies Record<"github" | "guide" | "releases", `https://${string}`>

function TerminalExample() {
  return (
    <figure className="terminal-figure">
      <div className="frame-label eyebrow" aria-hidden="true">
        <span>Fig. 01</span><span>Manifest check</span>
      </div>
      <div className="terminal-window">
        <div className="terminal-bar">
          <Terminal aria-hidden="true" size={16} />
          <span>~/dotfiles</span>
        </div>
        <div className="terminal-session">
          <p className="terminal-command"><span aria-hidden="true">$</span><code>dort manifest check</code></p>
          <pre className="terminal-output"><code>
            <span><strong>Valid manifest:</strong> …/dotfiles/dort.toml</span>
            <span>Profiles: base</span>
            <span>Selected: 0 tools, 0 files</span>
          </code></pre>
        </div>
      </div>
      <figcaption className="terminal-caption">Abridged output from an empty repository.</figcaption>
    </figure>
  )
}

function Workflow() {
  return (
    <section className="workflow" aria-labelledby="workflow-heading">
      <p className="eyebrow">The workflow</p>
      <h2 id="workflow-heading">How Dort works</h2>
      <div className="workflow-grid">
        <article>
          <p className="step-label eyebrow"><span>01</span> Dotfiles</p>
          <div className="step-diagram tree-diagram" aria-hidden="true">
            <div className="tree-root"><GitBranch size={15} /> dotfiles/</div>
            <div className="tree-entries"><span><FileCode size={14} /> dort.toml</span><span>files/</span></div>
          </div>
          <h3>Keep dotfiles in Git</h3>
          <p>Adopt existing dotfiles and link them into your home directory. Review each change before you apply it.</p>
        </article>
        <article>
          <p className="step-label eyebrow"><span>02</span> Profiles</p>
          <div className="step-diagram profile-diagram" aria-hidden="true">
            <span className="profile-chip profile-base">base</span>
            <div className="profile-branches">
              <span className="profile-chip">work</span>
              <span className="profile-chip">personal</span>
            </div>
          </div>
          <h3>Share a base setup</h3>
          <p>The base profile stays active everywhere. Use other profiles to choose which files and tools each machine needs.</p>
        </article>
        <article>
          <p className="step-label eyebrow"><span>03</span> Tools</p>
          <div className="step-diagram tools-diagram" aria-hidden="true">
            <div><span>ripgrep</span><span className="tool-state"><Check size={14} /> Installed</span></div>
            <div><span>prettier</span><span className="tool-state tool-missing"><Minus size={14} /> Missing</span></div>
          </div>
          <h3>Check the tools you expect</h3>
          <p>Check whether declared Homebrew and npm packages are installed. Review what is missing before you install it.</p>
        </article>
      </div>
    </section>
  )
}

export function App() {
  return (
    <>
      <a className="skip-link" href="#main">Skip to content</a>
      <header className="site-header">
        <div className="container header-content">
          <a className="brand" href="/">
            <img src="/dort.svg" width="32" height="32" alt="" />
            Dort
          </a>
          <nav className="nav-links" aria-label="Main navigation">
            <a href={links.guide}>Guide</a>
            <a href={links.github}>GitHub <ArrowUpRight aria-hidden="true" size={15} /></a>
          </nav>
        </div>
      </header>
      <main id="main" className="container" tabIndex={-1}>
        <section className="hero" aria-labelledby="hero-heading">
          <div className="hero-copy">
            <p className="eyebrow hero-label"><span className="status-square" aria-hidden="true" /> Open-source CLI</p>
            <h1 id="hero-heading">Your dev setup,<br /> <span>in Git.</span></h1>
            <p className="hero-lead">Keep your dotfiles, machine profiles, and tool list in one Git repository. Link the right files and check for missing tools on each machine.</p>
            <div className="hero-actions">
              <Button asChild size="lg" className="hero-button">
                <a href="#install">Install Dort <ArrowDown aria-hidden="true" /></a>
              </Button>
              <Button asChild size="lg" variant="outline" className="hero-button">
                <a href={links.guide}>Read the guide <ArrowUpRight aria-hidden="true" /></a>
              </Button>
            </div>
          </div>
          <TerminalExample />
        </section>
        <Install releasesUrl={links.releases} />
        <Workflow />
      </main>
      <footer className="site-footer">
        <div className="container footer-content">
          <div className="footer-brand">
            <a className="brand" href="/">
              <img src="/dort.svg" width="26" height="26" alt="" />
              Dort
            </a>
            <p>Open source under the MIT License.</p>
          </div>
          <nav className="nav-links" aria-label="Footer navigation">
            <a href={links.github}>GitHub</a>
            <a href={links.releases}>Releases</a>
          </nav>
        </div>
      </footer>
    </>
  )
}
