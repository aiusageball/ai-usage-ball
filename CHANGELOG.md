# Changelog

All notable changes to AI Usage Ball are documented here.

## [0.3.15] — 2026-12-22

### Added
- **Windows PC support (Windows 10/11 + WSL2).** AI Usage Ball now runs natively on Windows (64-bit NSIS installer) with transparent floating desktop orbs, a Windows system tray menu, local Windows browser cookie discovery (Chrome / Edge / Brave), and automatic WSL2 detection for Claude, Codex, and Antigravity credentials and daemon endpoints.
- **Pin-on-top toggle for desktop widgets.** Right-click any floating desktop orb to switch between **Pin on top** (always above app windows) and **Stick to desktop** (behind regular windows), remembered per orb.

### Fixed
- **Antigravity 2.42+ quota display.** Restored Gemini and Claude 5-hour and weekly readings on Antigravity 2.42+, where the local hub daemon moved from `httpsPort` to `httpPort` (`httpsPort: 0`). AI Usage Ball now supports both `httpsPort` and `httpPort` seamlessly for automatic local polling and manual port configuration.

## [0.3.14] — 2026-12-12

### Fixed
- **Repeated Google sign-in tabs.** Background Antigravity checks no longer launch the `agy` CLI. Closing Antigravity no longer triggers Google sign-in tabs in Chrome.
- **Antigravity 2.34+ quota display.** Restored Gemini and Claude 5-hour and weekly readings through Antigravity’s local service. AI Usage Ball displays Offline when a poll detects that Antigravity has closed and resumes reading quotas after it reopens.

### Known issue
- **Standalone Claude orb.** On some Macs, the Claude CLI can stall during credential refresh, leaving this orb without a live reading. Claude readings inside the Antigravity orb use a separate data source.

## [0.3.13] — 2026-12-09

### Changed
- **Adaptive usage refresh.** Claude, Codex, Antigravity, and Grok now adjust their refresh intervals independently based on changes in reported usage.
- **Faster while you work.** When use rises by at least one percentage point between checks, the app checks more often. Claude and Codex start at 60 seconds and can step down to 30, 10, and then 5 seconds. Antigravity checks at most once every 30 seconds when it uses its CLI fallback.
- **Fewer checks while idle.** Two consecutive checks with little or no change lengthen the interval one step at a time, up to 2 minutes and 30 seconds. When the app detects renewed activity after a long idle period, it returns to a 30-second interval.
- **Rate limits and quota resets.** A quota reset does not count as increased usage. If Claude or Codex returns a rate-limit response (HTTP 429), it pauses checks and respects the server’s retry time.

## [0.3.12] — 2026-12-05

### Added
- **Antigravity Satellite Orb (Gemini + Claude 5h & Weekly)**: Redesigned the Antigravity orb so the main dual-ring crystal orb shows **Gemini 5-hour and weekly** quotas & reset countdowns (matching Claude and Codex), while a dedicated mini satellite crystal orb at the bottom-right shows **Claude 5-hour and weekly** quotas & compact countdowns across both the main window and floating desktop widgets (with automatic fallback on legacy local RPC builds).
- **Christmas Snow Globe Easter Egg**: Click any floating desktop orb to toggle gentle top-to-bottom snowfall inside the crystal sphere (and Antigravity's Claude satellite orb). Falling snowflakes slowly accumulate a flat snowbank along the bottom while gently melting in equilibrium below the bottom third; click again to turn off snowfall and melt back to zero idle CPU.

### Fixed
- **Antigravity 5-Hour vs. Weekly Reset Display**: Split `agy -p /usage` buckets into separate 5-hour and weekly slots so the main countdown always shows the 5-hour reset timer (switching to `WAIT RESET` only when weekly quota is exhausted) instead of showing the multi-day weekly timer while 5-hour quota is still available. Normalized epoch-0 (`1970-01-01`) timestamps on unused buckets to display `READY`.

Wishing everyone a Merry Christmas and a Happy New Year! 🎄❄️✨

## [0.3.11] — 2026-11-28

### Changed
- **Antigravity Dual-Ring Orb (Gemini + Claude)**: Removed the separate Gemini 4 inner gauge ring and third countdown timer now that Antigravity has consolidated all Gemini models back under the shared Gemini quota alongside Claude.

## [0.3.10] — 2026-11-25

### Fixed
- **Desktop Orb Position**: Fixed a jump when clicking the Codex orb. Desktop orbs now start moving only after you hold the button and move the pointer at least six screen points. Double-clicking still opens the corresponding app.

## [0.3.9] — 2026-11-23

### Added
- **Antigravity 2.34+ Support (`agy` CLI Fallback)**: Automatically falls back to the official `agy -p /usage --output-format json` CLI when newer Antigravity builds no longer expose `--csrf_token` in process arguments, restoring live Gemini, Claude, and Gemini 4 quota rings and reset countdowns.
- **Data Source Modes, Custom Labels & Bilingual UI**: Added Demo Mode and Manual Credentials configuration in Settings → Data Source, custom orb titles in Settings → Appearance, and English / Simplified Chinese (`简体中文`) language switching.

### Changed
- **Lower Idle CPU & Power Usage**: Replaced the main dashboard's continuous `requestAnimationFrame` video-seeking loop with native playback and demand-driven easing timers across both the dashboard and floating desktop widgets, so idle orbs consume near-zero JS CPU.
- **Lightweight Change-Only SSE Stream**: Stripped internal diagnostic logs from `/api/stream` and switched to push-on-change updates with 15-second keepalive heartbeats.
- **Smarter Background Polling**: Suspended desktop hover-dwell cursor polling when no widgets are open, and switched Team View peer checks to concurrent requests with stale-peer cleanup.

### Fixed
- **Antigravity Offline State & Team View**: Hidden stale purple Gemini 4 timers and leftover video dots when Antigravity is offline, added expired-window clamping for Antigravity, and stopped broadcasting a false `100%` to Team View peers while offline.
- **Retina Widget Hover Detection**: Converted physical window bounds to logical points using `scale_factor` so 2-second hover dwell aligns accurately on Retina displays.
- **Manual Credentials Settings**: Fixed HTTP 422 errors when saving numeric port/percentage fields, restored `(Configured)` status badges, and allowed clearing saved values.
- **Local Network Security**: Restricted Team View control endpoints to localhost and ensured diagnostic logs are redacted on LAN responses.
- **Apple Watch Companion**: Fixed missing liquid frame animations after orb label updates and added offline display handling for Antigravity.
- **Updater & Reliability**: Rebuilt and signed the auto-updater `.app.tar.gz` from the notarized `.app`, fixed stale backend cleanup on launch, declared `_aipulseteam._tcp` in `Info.plist`, fixed HTTP suffix/out-of-range video requests, and fixed easter-egg window reset width (`1000px`) and mid-drag `Esc` exit.

## [0.3.8] — 2026-11-09

### Added
- **Grok Bot Orb**: A fourth crystal ball that reads your weekly Grok Bot usage from the local Grok Bot app cache, with remaining percentage, plan name, and reset countdown. It can also be popped out as a desktop widget, and double-clicking it opens Grok Bot.

### Fixed
- **Offline Labels**: Offline orbs no longer say `OPEN ANTIGRAVITY` for every provider; each one names its own app (for example `OFFLINE · OPEN GROK BOT`).
- **Offline Widgets**: Desktop widgets for any orb whose source is unavailable (including Grok) now show an offline state with empty rings and liquid, instead of the last live percentage.
- **Plan Label on Single-Ring Orbs**: Orbs with a single gauge now show their plan under the percentage (for example `SUPER PLAN`).
- **Stale Grok Usage**: A missing, unreadable, expired, or previous-window Grok usage cache now shows as offline instead of a full 100% quota, and no longer flickers between the old value and 100% after the weekly reset.
- **Widget Placement on Smaller Displays**: Popped-out widgets now stay inside the visible screen area; on shorter displays the fourth widget wraps into a second column instead of opening off-screen.
- **Dock Icon Reopens the Dashboard**: Clicking the Dock or app icon now restores the main window after it was closed.
- **Orb Subtitles**: Subtitle lines now follow the same order as the rings and timers, with matching colored indicator dots.

## [0.3.7] — 2026-11-04

### Added
- **Antigravity Gemini 4 Gauge**: Dedicated third concentric inner gauge ring, live remaining percentage, and independent reset countdown for Gemini 4 inside the Antigravity orb.

### Fixed
- **Weekly Quota Gating & Display**: When weekly quota is exhausted (for Codex and Claude), the primary five-hour window is now properly treated as depleted. Fixed an issue where the orb would show `READY TO GO` / 100% full even though the weekly ceiling was at 0%. It now displays `WAIT RESET`, drains the liquid, and highlights the weekly reset countdown so users are never misled into thinking quota is available.

## [0.3.5] — 2026-10-16

### Added
- Gemini 4 in Antigravity now gets its own usage gauge: a third ring on the Antigravity orb with its own remaining percentage and reset countdown.

## [0.3.4] — 2026-08-27

### Fixed
- Codex now shows `READY TO GO` until the current five-hour allowance is actually used, instead of looping at an almost-five-hour countdown before the window starts.

## [0.3.3] — 2026-08-26

### Added
- Codex now shows both five-hour and weekly remaining usage as dual liquid rings, matching the Claude orb.
- Codex now shows separate five-hour and weekly reset countdowns, plus the number of reset credits left below the orb.

### Fixed
- Codex usage polling now reads the weekly `secondary_window` from the ChatGPT usage endpoint and clears it correctly after its weekly reset.

## [0.3.2] — 2026-08-17

### Fixed
- The liquid in desktop widgets would stop animating after a while — sometimes on one orb, sometimes all of them — and clicking or hovering wouldn't bring it back. The animation was being driven frame-by-frame from JavaScript, which macOS is free to throttle or suspend for windows that sit behind everything else, so the countdown kept ticking while the liquid sat frozen. It now plays natively, which nothing can stall, and uses a fraction of the CPU.
- A widget whose liquid video dropped out (for example after the app's background service restarted) would stay frozen permanently. It now recovers on its own.

## [0.3.1] — 2026-08-11

### Fixed
- Desktop widgets could overlap each other by a sliver (window height was taller than the spacing between them), so the middle one could silently steal clicks meant for its neighbors. Widgets are now spaced far enough apart that this can't happen.

## [0.3.0] — 2026-07-28

### Added
- **Team View**: see 2-3 teammates' remaining usage alongside your own during a pairing session. Opt-in and local-network only — turn on sharing in Settings → General (or right from the "Share" button under your orbs), then pin teammates who show up automatically, or add one by local IP if your WiFi isolates devices. Nothing ever leaves your Mac except a name and three percentages, and only when you've explicitly turned it on. Built for [uri_yap on Product Hunt](https://www.producthunt.com/products/ai-usage-ball), who asked for exactly this.
- The app now re-checks for updates every 3 days while it's running, not just at launch — and a downloaded update ready to install shows a small badge right on your desktop widgets (click it to restart), since most people don't reopen the main window often once a widget is pinned.

## [0.2.3] — 2026-07-28

### Fixed
- Popped-out desktop widgets: the liquid still didn't react to hovering, only to clicking. macOS's WebKit deliberately withholds hover events from windows sitting behind other apps, so widgets now watch the cursor natively and start the flow after it rests over the orb for a couple of seconds.

## [0.2.2] — 2026-07-27

### Fixed
- Popped-out desktop widgets: hovering or clicking the liquid could silently do nothing, since widgets sit behind other app windows and macOS doesn't pass mouse input through to an inactive window by default. Widgets now accept that first click/hover directly.

## [0.2.1] — 2026-07-12

### Added
- The Claude orb now shows a clickable **"SIGN IN"** prompt when it can't read your usage because you're signed out of claude.ai — click it to open claude.ai and log back in, instead of the orb sitting empty. (Staying logged in to claude.ai in your browser is what keeps Claude usage flowing reliably.)

## [0.2.0] — 2026-07-05

### Added
- **Hidden easter egg**: drag any crystal ball to discover a physics-based mini game — a color-matching arena, a falling-ball catch level, and a hell-difficulty lane-racing finale. Purely for fun; doesn't affect usage tracking.
- **Auto-update**: the app can now check for and install updates on its own (Settings → General → Updates, on by default — can be turned off in favor of manual checks).
- Terms and Privacy pages on the website.

### Changed
- Self-contained installer — the app no longer depends on a separately-installed Python environment on the user's machine.
- Much faster startup: cold launch dropped from ~26s to ~5s, and warm relaunch from ~13s to ~3s.
- Smoother opening animation: the usage rings now fill in from empty instead of popping in with placeholder values.
- Main window background is translucent, matching the desktop-widget look.

### Fixed
- Antigravity usage sometimes took ~20 seconds to show real data after launch.
- Claude usage occasionally took over a minute to appear, or failed to load at all.
- Window size no longer stays stretched after playing the hidden game — it resets to the default size on exit.

## [0.1.0] — 2026-07-02

Initial public release: live usage tracking for Claude, Codex, and Antigravity, with desktop widgets and a free 30-day trial.
