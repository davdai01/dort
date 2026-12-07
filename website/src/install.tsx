import { useState } from "react"
import { Check, Copy } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"

const installMethods = [
  {
    id: "shell",
    label: "Install script",
    command: "curl -fsSL https://raw.githubusercontent.com/katesongsy/dort/main/install.sh | bash",
    description: "Downloads the release for your machine and verifies its SHA-256 checksum.",
  },
  {
    id: "brew",
    label: "Homebrew",
    command: "brew install katesongsy/tap/dort",
    description: "Installs from the Dort tap. Requires macOS 15+ or Ubuntu 24.04+.",
  },
  {
    id: "cargo",
    label: "Cargo",
    command: "cargo install dort --locked",
    description: "Builds Dort from source. Requires Rust 1.99.1.",
  },
] as const

type CopyStatus = "idle" | "copied" | "failed"

const copyFeedback: Record<CopyStatus, string> = {
  idle: "",
  copied: "Copied to clipboard.",
  failed: "Clipboard unavailable. Select the command and copy it manually.",
}

function CopyCommand({ command }: { command: string }) {
  const [status, setStatus] = useState<CopyStatus>("idle")

  async function copy() {
    try {
      await navigator.clipboard.writeText(command)
      setStatus("copied")
    } catch {
      setStatus("failed")
    }
  }

  return (
    <div className="copy-command">
      <div className="command-field">
        <span className="command-prompt" aria-hidden="true">$</span>
        <code>{command}</code>
        <Button type="button" variant="outline" className="copy-button" onClick={copy}>
          {status === "copied" ? <Check aria-hidden="true" /> : <Copy aria-hidden="true" />}
          Copy
        </Button>
      </div>
      <p className="copy-feedback" role="status" aria-live="polite">
        {copyFeedback[status]}
      </p>
    </div>
  )
}

export function Install({ releasesUrl }: { releasesUrl: `https://${string}` }) {
  return (
    <section id="install" className="install" aria-labelledby="install-heading" tabIndex={-1}>
      <div className="install-intro">
        <p className="eyebrow">Quick start</p>
        <h2 id="install-heading">Install Dort</h2>
        <p className="platforms">macOS, Linux, and WSL</p>
        <Badge variant="outline" className="release-status">
          <span className="status-square" aria-hidden="true" />
          Experimental · pre-1.0
        </Badge>
      </div>
      <div className="install-body">
        <Tabs defaultValue={installMethods[0].id}>
          <TabsList variant="line" aria-label="Installation method" className="install-tabs">
            {installMethods.map(({ id, label }) => (
              <TabsTrigger key={id} value={id} className="install-tab">{label}</TabsTrigger>
            ))}
          </TabsList>
          {installMethods.map(({ id, command, description }) => (
            <TabsContent key={id} value={id} className="install-panel">
              <CopyCommand command={command} />
              <p className="install-description">{description}</p>
            </TabsContent>
          ))}
        </Tabs>
        <a className="archive-link" href={releasesUrl}>Browse release archives</a>
      </div>
    </section>
  )
}
