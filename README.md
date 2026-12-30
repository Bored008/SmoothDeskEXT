<p align="center">
  <img src="docs/images/banner.webp" alt="SmoothDeskEXT" width="100%" />
</p>

<h1 align="center">SmoothDeskEXT</h1>

<p align="center">
  Lightweight Windows 11 glass taskbar, Start launcher, Home &amp; Notifications, Quick Settings, File Explorer, and Task Manager built in Rust.
</p>

<p align="center">
  <a href="https://github.com/Not-RK/SmoothDeskEXT/releases/latest">
    <img src="https://img.shields.io/github/v/release/Not-RK/SmoothDeskEXT?label=latest%20release&color=5b8def" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/platform-Windows%2011-0078D4" alt="Windows 11" />
  <img src="https://img.shields.io/badge/built%20with-Rust-dea584" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="GPL-3.0 License" />
</p>

---

## Screenshots

| Dark | Light |
| :---: | :---: |
| ![Dark theme](docs/images/dark.webp) | ![Light theme](docs/images/light.webp) |

| Launcher | Quick Settings &amp; Clipboard |
| :---: | :---: |
| ![Search launcher](docs/images/search.webp) | ![Clipboard](docs/images/clipboard.webp) |

| File Explorer | Task Manager |
| :---: | :---: |
| ![File Explorer](docs/images/files.webp) | ![Task Manager](docs/images/tasks.webp) |

---

## Features

- **Glass Taskbar &amp; Islands:** Floating DirectComposition + Direct2D taskbar with customizable island order (`pill`, `apps`, `status`, `wallpaper`), a Windows 11-style `Show desktop` strip integrated at the end of the `Status` pill (toggleable under **Settings → Bar → Islands**), auto-hide, and `Hide pill when idle`.
- **Split Home &amp; Music Popups:**
  - **Right-side Date &amp; Time (`Status` pill):** Opens **Home** (notifications, timer, stash, to-do, calendar) anchored on the right above the Status pill, alongside Quick Settings.
  - **Left-side Music pill (`Pill`):** **Hover** shows a compact music mini-popup with quick controls (Play/Pause, Previous, Next, Seek, Shuffle when supported by the player, Lyrics, and Stop for Music Bridge). **Click** pins it open. Auto-closes when playback stops.
- **Taskbar Music Visualizer:** Four GPU-composited styles (`Glow`, `Bars`, `Wave`, `Border`) under **Settings → Bar**, hidden when idle (`0%` idle CPU).
- **Music Bridge (`yt-dlp` + `mpv`):** Stream audio headless via `Alt+Space` → `m <song>` directly into the Music pill with visualizer sync and one-click setup check in **Settings → Home**.
- **Live Synced Lyrics:** On-demand waterfall lookup (`lrclib.net` → `clashgram.org`) inside the Music popup with zero idle RAM cost.
- **Ad-Free Launcher &amp; Commands:**
  - `Alt+Space` opens Quick Search (native `RegisterHotKey` with hook fallback).
  - Drive and folder shortcuts (`d:`, `e:`, `downloads`, `desktop`, `documents`, `pictures`, `videos`, `music`).
  - `>` commands (`>lock`, `>sleep`, `>clean`, `>ocr`, `>pause`, `>stop`, `>wp`).
  - `? <query>` for explicit web search (local results stay uncluttered).
  - Optional voidtools **Everything** IPC integration for instant NTFS search.
- **Quick Settings &amp; System Tools:**
  - Wi-Fi (with **spinning Refresh animation** while scanning and saved-profile fallback when Location permission is off), Bluetooth, Sound mixer, Power, Brightness, Night light, **Copy text** (Screen OCR), **Clean Temp**, and **Window Toss**.
- **Alt+Tab Window Switcher:** Live window preview grid with an always-visible compact search filter supporting multi-word matching.
- **Wallhaven Wallpaper Catalogue:** `Local` and `Wallhaven` tabs (`Toplist` / `New` / `Hot`), landscape ratios (`16x9`, `16x10`, `21x9`), infinite `Load more`, and global `Win+Shift+W` toggle.
- **Companion Style Sync:** Built-in **File Explorer** (`--files`) and **Task Manager** (`--tasks`) sync theme, accent, and backdrop styles (`Auto` / `Glass` / `Sakura` / `Lagoon` / `Ruby`).
- **Low Overhead &amp; Safe Updates:** Tuned background threads, SHA-256 verified OTA updater via GitHub Releases with live `%`/`MB` progress and rollback, and single-folder install under `%LOCALAPPDATA%\Programs\SmoothDeskEXT\`.

---

## Architecture

SmoothDeskEXT is a Cargo workspace with strict separation between pure domain logic, Win32/WinRT platform bridges, GPU compositing, and UI views:

```text
SmoothDeskEXT/
├── Cargo.toml                  # Workspace root (current version: 1.0.10)
├── .github/workflows/
│   ├── ci.yml                  # PR / manual test workflow
│   └── release.yml             # v* tag build + SHA256SUMS + GitHub Release
└── crates/
    ├── core/                   # Pure Rust domain logic (no Win32 UI)
    │   └── config, i18n, release, search, calc, quickadd, color, feeds
    ├── shapes/                 # Colors, palettes, rectangles, geometry
    ├── motion/                 # Interruptible springs and motion curves
    ├── compose/                # DirectComposition + Direct2D rendering
    │   └── gfx, glass, painter (incl. icon_rotated), parts (BarViz, Wave)
    ├── platform/               # Win32 / WinRT OS bridges (one module per feature)
    │   └── media (SMTC + Shuffle), net (Wi-Fi/BT), audio, files, keys, wins, tray
    ├── common/                 # Shared style & backdrop engine (winrust-common)
    ├── files/                  # Companion File Explorer (rust-explorer)
    ├── tasks/                  # Companion Task Manager (rtaskmgr-win32)
    ├── picker/                 # Shared Win32 picker helper
    └── shell/                  # SmoothDeskEXT.exe binary (event loop & views)
        ├── app.rs, acts.rs, input.rs, state.rs, overlay.rs, layout.rs
        ├── jobs.rs, search.rs, install.rs, update.rs, win.rs, parts.rs
        └── views/              # bar, home, quick, start, find, settings, switcher, widgets
```

---

## Installation

### Option 1: Prebuilt Release (Recommended)
1. Download `SmoothDeskEXT.exe` from the [Latest Release](https://github.com/Not-RK/SmoothDeskEXT/releases/latest).
2. Run it directly, or run `SmoothDeskEXT.exe --install` to install into:
   - Binary: `%LOCALAPPDATA%\Programs\SmoothDeskEXT\SmoothDeskEXT.exe`
   - Start Menu shortcut: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\SmoothDeskEXT.lnk`
   - User data &amp; config: `%LOCALAPPDATA%\SmoothDeskEXT\`

> **Note on Forks:** GitHub does not copy Releases when you fork a repository. Releases on this repo are built automatically by `.github/workflows/release.yml` when a `v*` tag is pushed (with GitHub Actions enabled).

### Option 2: Build from Source

**Prerequisites:** Windows 11, [Rust](https://rustup.rs) (1.90+), and Visual Studio C++ Build Tools.

```powershell
git clone https://github.com/Not-RK/SmoothDeskEXT.git
cd SmoothDeskEXT

# Fast dev build (compiles in seconds, runs like release)
cargo build -p smooth-shell --profile fast

# Run safely beside the Windows taskbar without stealing hotkeys
.\target\fast\SmoothDeskEXT.exe --try
```

If you want to run the CI test set (matches `.github/workflows/ci.yml`):

```powershell
cargo test -p smooth-core -p smooth-motion -p smooth-shapes -p smooth-platform -p winrust-common -p smooth-shell
```

Or run the full workspace suite:

```powershell
cargo test --workspace
```

---

## Usage &amp; Shortcuts

| Action / Shortcut | What it does |
| :--- | :--- |
| `Alt+Space` | Open Quick Search launcher |
| `Win+Shift+W` | Toggle Wallpaper catalogue (Local &amp; Wallhaven) |
| `Alt+Tab` | Open live window switcher with instant search filter |
| Hover left **Music pill** | Peek compact Music mini-popup (Play/Pause, Prev, Next, Seek, Shuffle, Lyrics) |
| Click left **Music pill** | Pin the Music popup open |
| Click right **Date/Time** | Open Home (Notifications, Timer, Stash, To-do, Calendar) above the Status pill |
| Click right **Wi-Fi / Sound / Battery** | Open Quick Settings above the Status pill |
| Drag **Settings** top edge | Move the Settings window anywhere on screen |
| `m <song>` in launcher | Stream audio via Music Bridge (`yt-dlp` + `mpv`) |
| `>lock`, `>sleep`, `>clean`, `>ocr`, `>wp` | Run launcher commands |
| `d:`, `downloads`, `documents`, etc. | Jump straight to drives and user folders |
| `? <query>` in launcher | Explicit web search |

### Useful CLI Flags

```powershell
SmoothDeskEXT.exe --try        # Run beside Windows taskbar (no hotkey grab)
SmoothDeskEXT.exe --restore    # Restore the Windows taskbar if hidden
SmoothDeskEXT.exe --files      # Open built-in File Explorer
SmoothDeskEXT.exe --tasks      # Open built-in Task Manager
SmoothDeskEXT.exe --install    # Install to %LOCALAPPDATA%\Programs\SmoothDeskEXT
SmoothDeskEXT.exe --quit       # Exit the running shell
SmoothDeskEXT.exe --version    # Print version
```

---

## Contributing

1. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/DESIGN.md](docs/DESIGN.md).
2. Create a feature branch and keep changes focused.
3. Run the CI test suite before opening a PR.
4. Keep user-facing strings registered in `crates/core/src/i18n.rs` when using `tr("...")`.
5. Never commit personal paths, usernames, local SSIDs, tokens, or secrets.

---

## Credits &amp; License

Licensed under **GNU GPLv3** ([LICENSE](LICENSE)). Crates `motion`, `shapes`, `compose`, `common`, `files`, `tasks`, and `picker` retain their MIT / Apache-2.0 licenses (see `licenses/`).

- [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop) — base Windows 11 desktop shell
- [fursonek/smooth](https://github.com/fursonek/smooth) — original Smooth glass bar &amp; motion design
- [HuhDept/WinRust](https://github.com/HuhDept/WinRust) — Explorer, Task Manager, picker, and style engine
- [Wallhaven](https://wallhaven.cc), [LRCLIB](https://lrclib.net), and [Lastwave Lyrics](https://clashgram.org) ([Clash-Projects/LastWaveLyricsAPI](https://github.com/Clash-Projects/LastWaveLyricsAPI)) — wallpaper and synced lyrics APIs
- Optional external tools (never bundled): `yt-dlp`, `mpv`, and voidtools `Everything`
