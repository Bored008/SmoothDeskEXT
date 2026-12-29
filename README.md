# SmoothDeskEXT

Lightweight Windows 11 glass bar, Start, File Explorer, Task Manager, and productivity shell.

## Features
- **RAM / Threads:** `Loader` `4 → 2` threads, `notify` `4s`, `audio` `3s` (~43 MB Private Commit)
- **Default Bar Order:** `["pill", "apps", "status", "show-desktop", "wallpaper"]`
- **Music / Pill Controls:** `Pill` hide toggle + `Hide pill when idle` (shows only when playing/active)
- **Wallhaven Catalogue:** `Local` | `Wallhaven` tabs, `Toplist / New / Hot`, `relevance` search, desktop landscape ratios (`16x9, 16x10, 21x9`), 24/page, infinite `Load more`
- **Live Synced Lyrics:** On-demand `lrclib.net` & `clashgram.org` synced lyrics in the Home media card (`0` idle RAM)
- **Music Bridge (`yt-dlp` + `mpv`):** Stream audio (`Alt+Space` → `m <song>`) directly into the Music Pill & Home card with taskbar visualizer sync
- **Screen OCR (`Copy text`):** Quick Settings tile using Windows OCR on clipboard screenshots
- **Disk Temp Cleaner (`Clean Temp`):** One-click `%TEMP%` cleanup in the Disk island
- **Multi-Monitor Window Toss:** Right-click any window preview card to move it to the next screen
- **In-App OTA Updates:** Checks [GitHub Releases](https://github.com/Not-RK/SmoothDeskEXT/releases) with SHA-256 verification

## Download
- [Latest Release (`v1.0.1`)](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)

## Credits & License
Licensed under **GNU GPLv3** ([LICENSE](LICENSE)). Built upon & inspired by:
- [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop) — base Windows 11 desktop shell
- [fursonek/smooth](https://github.com/fursonek/smooth) — original Smooth glass bar & compositor design
- [HuhDept/WinRust](https://github.com/HuhDept/WinRust) — Explorer, Task Manager & feature inspirations
- [Wallhaven](https://wallhaven.cc), [LRCLIB](https://lrclib.net), & [Lastwave Lyrics](https://clashgram.org) ([Clash-Projects/LastWaveLyricsAPI](https://github.com/Clash-Projects/LastWaveLyricsAPI)) — wallpaper & synced lyrics APIs