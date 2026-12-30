# SmoothDeskEXT

Lightweight Windows 11 glass bar, Start, File Explorer, Task Manager, and productivity shell.

## Features
- **RAM / Threads:** `Loader` `4 → 2` threads, `notify` `4s`, `audio` `3s`
- **Taskbar Music Visualizer:** 4 GPU-composited styles (`Glow`, `Bars`, `Wave`, `Border`) in **Settings → Bar**, auto-hidden when idle (`0%` CPU)
- **Clean Ad-Free Launcher:** Native `Alt+Space` (`RegisterHotKey`), drive/folder shortcuts (`d:`, `downloads`), `>` commands (`>lock`, `>clean`, `>ocr`, `>pause`, `>stop`), `wp` / `Win+Shift+W` Wallpaper toggle, optional voidtools `Everything` IPC search
- **`Alt+Tab` Search & Saved Wi-Fi:** Compact visible filter bar + multi-word token matching; saved Wi-Fi fallback without Windows Location permission
- **Companion Style Sync:** Sync theme, accent, & blur (`Auto` / `Glass` / `Sakura` / `Lagoon` / `Ruby`) to built-in File Explorer & Task Manager
- **Wallhaven Catalogue:** `Local` | `Wallhaven` tabs, `Toplist / New / Hot`, landscape ratios (`16x9, 16x10, 21x9`), infinite `Load more`
- **Music Bridge (`yt-dlp` + `mpv`):** Stream audio (`Alt+Space` → `m <song>`) directly into the Music Pill & Home card with taskbar visualizer sync & 1-click setup check
- **Live Synced Lyrics:** On-demand `lrclib.net` & `clashgram.org` synced lyrics waterfall in the Home media card (`0` idle RAM)
- **Screen OCR, Temp Clean & Window Toss:** Quick Settings OCR tile, Disk `Clean Temp`, right-click window preview to move across monitors
- **Clean Single-Folder Install & Live OTA Updates:** Live `%`/`MB` progress, toast alerts, and SHA-256 verification via [GitHub Releases](https://github.com/Not-RK/SmoothDeskEXT/releases)

## Download
- [Latest Release](https://github.com/Not-RK/SmoothDeskEXT/releases/latest)

## Credits & License
Licensed under **GNU GPLv3** ([LICENSE](LICENSE)). Built upon & inspired by:
- [laroping/smooth-desktop](https://github.com/laroping/smooth-desktop) — base Windows 11 desktop shell
- [fursonek/smooth](https://github.com/fursonek/smooth) — original Smooth glass bar & compositor design
- [HuhDept/WinRust](https://github.com/HuhDept/WinRust) — Explorer, Task Manager & feature inspirations
- [Wallhaven](https://wallhaven.cc), [LRCLIB](https://lrclib.net), & [Lastwave Lyrics](https://clashgram.org) ([Clash-Projects/LastWaveLyricsAPI](https://github.com/Clash-Projects/LastWaveLyricsAPI)) — wallpaper & synced lyrics APIs
