# AI Usage Ball

A source-available macOS and Windows desktop app that shows how much of your AI coding-tool
quota — Claude, Codex / ChatGPT, and Antigravity — you have left, as animated
liquid gauges. Session limits, weekly limits, and reset countdowns, at a
glance.

![AI Usage Ball — three liquid orbs showing Claude, Codex, and Antigravity usage remaining](docs/screenshot.png)

<video src="docs/demo.mp4" autoplay loop muted playsinline width="720" title="Demo: orbs for Claude, Codex, Antigravity and Grok Bot drain and reset, then pop out as a desktop widget">
</video>

<sub>Demo uses sample data and a time-lapse; the window-to-desktop fly-out is a demo effect.</sub>

**Try the latest release:** [Download for macOS (Apple Silicon, macOS 12+)](https://aiusageball.com/download?ref=readme) ·
[Download for Windows (x64, Windows 10/11)](https://aiusageball.com/download?os=win&ref=readme) ·
[see the website](https://aiusageball.com/?ref=readme) for details. On macOS, you can also install with Homebrew:

```bash
brew tap aiusageball/aiusageball
brew trust aiusageball/aiusageball
brew install --cask ai-usage-ball
```

Every download includes a 30-day trial with no card required. Early users get a free lifetime license: the first 100 people who try the app and [open a GitHub issue](https://github.com/aiusageball/ai-usage-ball/issues/new?template=feedback-license.yml) with genuine feedback (a bug, a missing feature, what confused you, what you'd change) get a lifetime personal license. Just mention in the issue that you'd like one. Stars are appreciated but never required.

This repository is the full source, published so anyone can audit exactly what
the app reads from your machine and how. It is source-available for
auditability and noncommercial self-builds — see [License](#license) for what
you can and can't do with it.

## What's in here

| Path | What it is |
|---|---|
| `dashboard/` | The desktop app — Tauri v2 (Rust) + React frontend. Main window, desktop widgets, the liquid-orb visualization. |
| `server/` | Python (FastAPI) backend the app talks to on `127.0.0.1:8000`. Reads local usage data (Claude via browser session cookie / CLI credentials, Codex via `~/.codex/auth.json`, Antigravity via local process detection) and streams it to the frontend over SSE. |
| `AiPulseWatch/` | watchOS companion (SwiftUI), work in progress. |
| `landing/` | Source for the [aiusageball.com](https://aiusageball.com/?ref=readme) marketing site (static HTML, no build step). |

## Why developers use it

- Keep AI coding-tool limits visible before a session unexpectedly runs out.
- See reset countdowns and weekly/session windows without opening each provider.
- Audit the local readers that collect usage state from your own Mac.
- Run the desktop UI as a Tauri app backed by a local FastAPI service.

## How it reads your usage

Everything is read **locally**, from sessions/credentials already on your
machine — nothing is proxied through a server we run. The backend's polling
logic lives in `server/server.py`; that file is the ground truth for exactly
what's read and from where.

## Running it locally

**Backend:**
```bash
cd server
python3 -m venv venv && source venv/bin/activate
pip install -r requirements.txt
python server.py   # serves http://127.0.0.1:8000
```

**Desktop app:**
```bash
cd dashboard
npm install
npm run tauri:dev
```

**Building a distributable `.app`/`.dmg`:** the release build bundles the
backend into the app as a self-contained sidecar (so end users don't need
Python). Build it first, then run the Tauri build:

```bash
# 1. Freeze the backend into a single binary (PyInstaller)
cd server && source venv/bin/activate && pip install pyinstaller
pyinstaller --onefile --name aipulse-server \
  --collect-all uvicorn --collect-all fastapi --collect-all zeroconf \
  --collect-all browser_cookie3 --collect-all anyio \
  --add-data "../dashboard/public/liquid-loop.mp4:." server.py

# 2. Place it where Tauri expects the sidecar (name includes the target triple)
cp dist/aipulse-server \
  ../dashboard/src-tauri/binaries/aipulse-server-aarch64-apple-darwin

# 3. Build the app
cd ../dashboard && npm run tauri:build
```

Signing/notarizing requires your own Apple Developer identity (see
`dashboard/src-tauri/tauri.conf.json` → `bundle.macOS.signingIdentity`;
`entitlements.plist` carries `disable-library-validation`, which the
PyInstaller sidecar needs to load its embedded Python under a hardened
runtime). Unsigned local builds work fine for development.

**Building on Windows (x64 NSIS installer):**
```powershell
.\scripts\build_windows.ps1
```

## License

Licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE): you're
free to read, audit, modify, and build the source for personal / noncommercial
use. Commercial use (selling it, bundling it, offering it as a paid service,
etc.) isn't permitted under this license — get in touch if you want that.

The official signed, notarized build at [aiusageball.com](https://aiusageball.com/?ref=readme)
supports continued development.
