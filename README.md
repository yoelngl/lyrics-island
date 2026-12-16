<h1 align="center">
  <img src="desktop/packaging/lyrics-island.png" alt="Lyrics Island" width="64" valign="middle" /> Lyrics Island
</h1>

<p align="center">
  <a href="https://github.com/yoelngl/lyrics-island/releases/latest"><img src="https://img.shields.io/github/v/release/yoelngl/lyrics-island?style=flat&amp;color=7c4dff" alt="Latest release" /></a>
  <a href="https://github.com/yoelngl/lyrics-island/releases"><img src="https://img.shields.io/github/downloads/yoelngl/lyrics-island/total?style=flat&amp;color=7c4dff" alt="Total downloads" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-7c4dff?style=flat" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows%20%7C%20macOS-4493F8?style=flat" alt="Linux, Windows and macOS" />
</p>

<h3 align="center">Synced lyrics in a little glass island on your screen.</h3>

<p align="center">
  It follows whatever you're playing and lights up every word as it's sung. Free for Linux, Windows and macOS.
</p>

<p align="center">
  <a href="https://lyrics.yoelngl.com"><b>Website</b></a> &nbsp;·&nbsp;
  <a href="https://lyrics.yoelngl.com/#download"><b>Download</b></a> &nbsp;·&nbsp;
  <a href="https://github.com/yoelngl/lyrics-island/releases"><b>Releases</b></a>
</p>

<p align="center">
  <img src="docs/media/tour.gif" alt="The tour: play a song, the lyrics show up word by word, pause and play from the hover buttons, drag the island left, centre and right, open the card, skip songs, drag the progress bar to jump ahead, switch between one and two lines, and change the theme" width="720" />
  <br /><sub><a href="docs/media/tour.mp4">Watch the full-quality video</a> (51 s)</sub>
</p>

## Highlights

- **Word-by-word lyrics** from eleven free lyrics libraries, or your own `.lrc` files, in any language: Chinese songs listed under an English name included.
- **Works with your player**: Spotify, YouTube Music, Apple Music, SoundCloud, and nearly any app or browser on Windows and Linux (Spotify and Apple Music on a Mac).
- **Drag it anywhere**: it lines up left, centre or right, and always stays clear of the taskbar, panels and the Dock.
- **Click to open** a card with album art, the lines around the current one, a seek bar and playback buttons.
- **Light or dark**, or following your system. **Updates itself**, and its update window tells you what's new in plain words.

## Install

Download from **[the website](https://lyrics.yoelngl.com/#download)**, which picks the right file for your computer, or from **[the latest release](https://github.com/yoelngl/lyrics-island/releases/latest)**.

| System | File | Notes |
|---|---|---|
| Windows 10 / 11 | `…-windows-x86_64-setup.exe` | Not signed: on *Windows protected your PC*, click **More info → Run anyway** |
| macOS 11+ (Apple silicon) | `…-macos-arm64.dmg` | Drag it to Applications. The first time, right-click the app and choose **Open** |
| Debian, Ubuntu, Mint | `…_amd64.deb` | `sudo apt install ./lyrics-island_<version>_amd64.deb` |
| Fedora, openSUSE | `…x86_64.rpm` | `sudo dnf install ./lyrics-island-<version>-1.x86_64.rpm` |
| Arch, Manjaro | `…x86_64.pkg.tar.zst` | `sudo pacman -U lyrics-island-<version>-1-x86_64.pkg.tar.zst` |
| Any other Linux | `…x86_64.AppImage` | `chmod +x` it and run it |

It starts at login from then on. On GNOME, the [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/) shows its tray icon.

## Use

Point at the island for playback buttons, click it to open the card, drag it to move it, and pull its bottom edge for a second line. Right-click it for Hide lyrics, Lock position, Click-through, Karaoke highlight, Reset placement, Settings and Quit.

| Shortcut | Action |
|---|---|
| `Ctrl+Alt+L` | Show or hide the island |
| `Ctrl+Alt+P` | Play or pause |
| `Ctrl+Alt+T` | Click-through |
| `Ctrl+Alt+Left` / `Right` / `0` | Lyrics 250 ms earlier / later / back to normal |
| `Ctrl+Alt+R` | Reset the island's placement |

On macOS `Alt` is `Option`. Settings, the config file, local lyrics and updates are described in [`desktop/README.md`](desktop/README.md).

## Build from source

Needs [Rust](https://rustup.rs) (stable). On Linux also `pkg-config`, OpenSSL, libX11 and libxcb development packages.

```sh
git clone https://github.com/yoelngl/lyrics-island.git
cd lyrics-island/desktop
cargo build --release   # target/release/lyrics-island
```

The repo also holds a GNOME Shell extension (the root folder; `gnome-extensions enable lyrics-island@b-log` after cloning it into `~/.local/share/gnome-shell/extensions/lyrics-island@b-log`) and the website in [`site/`](site/).

To publish a release, bump `version` in `desktop/app/Cargo.toml`, add a `## [x.y.z]` section to `CHANGELOG.md`, and push a matching `vX.Y.Z` tag; the `Desktop app` workflow builds every package and attaches it to the GitHub release.

## License

[MIT](LICENSE)
