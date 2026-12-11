# Lyrics Island desktop

A small native app for Windows, macOS and Linux that shows time-synced lyrics for whatever is playing. It ports the GNOME Shell extension in the repository root to a floating window:

- **Island:** a pill showing the current line, configurable in maximum width and font size. Click it to expand: album art, title, artist, the previous, current and next lines, a progress bar, previous/play/next buttons, a gear that opens Settings, and the lyrics source. The card grows away from the nearest screen edge: to the right when the pill is in the left third of the screen, to the left in the right third, and both ways in the middle (upward near the bottom). Click or drag the progress bar to seek, or click the previous or next lyric line to jump to it. While expanded, `Tab` moves focus, `Enter` or `Space` activates the focused control, `Left` and `Right` seek backward or forward, and `Escape` collapses the card. Clicking elsewhere also collapses it.
- **Right-click menu:** right-click the pill for Hide lyrics, Lock position, Desktop lyrics, Click-through, Karaoke highlight, Settings… and Quit. Show the island again from the tray menu, Settings or the hotkey.
- **Desktop lyrics:** a large transparent overlay with the current line, off by default.
- **Themes:** light, dark or system-following (`system`, `dark`, `light`) for the island and settings window.
- **Karaoke highlight:** words light up as they are sung when the lyrics have word timings.
- **Lyrics:** a local `.lrc` file if there is one, otherwise lrc.red, Better Lyrics, LRCLIB, KuGou, Netease and QQ Music, in that order. Only synced lyrics are used. Online results are cached in the user cache folder under `lyrics-island/desktop/`.

Both overlay windows can be dragged; their positions are saved. **Lock position** (right-click menu or tray) stops the island from being dragged. In click-through mode the overlays ignore the mouse, so use the tray menu, a hotkey, or the app's dock entry to turn it off again: on Linux, **Settings** in the app icon's right-click menu (dock or app grid); on Windows, the **Settings** task in the jump list (right-click the app pinned to the taskbar or Start); on macOS, a Dock icon appears while the island is hidden or click-through is on, and its menu has **Settings…**.

## Install

Download the build for your system from the [latest GitHub release](https://github.com/yoelngl/lyrics-island/releases/latest) (or the `Desktop app` workflow artifacts for unreleased commits):

| System | File |
|---|---|
| Debian, Ubuntu, Mint | `lyrics-island_<version>_amd64.deb` (`sudo apt install ./lyrics-island_*.deb`) |
| Fedora, openSUSE, RHEL | `lyrics-island-<version>-1.x86_64.rpm` (`sudo dnf install ./lyrics-island-*.rpm`) |
| Arch, Manjaro, EndeavourOS | `lyrics-island-<version>-1-x86_64.pkg.tar.zst` (`sudo pacman -U lyrics-island-*.pkg.tar.zst`) |
| Any other Linux | `Lyrics_Island-<version>-x86_64.AppImage` (`chmod +x` and run), `lyrics-island-linux-x86_64.tar.gz` or the standalone `lyrics-island` binary |
| Windows | `lyrics-island-<version>-windows-x86_64-setup.exe`: per-user installer with a Start menu entry and an uninstaller in Settings → Apps. Or the portable `lyrics-island-<version>-windows-x86_64.exe`. |
| macOS (Apple silicon) | `Lyrics-Island-<version>-macos-arm64.dmg`: open it and drag **Lyrics Island** to Applications. The app is not notarized: right-click it and choose **Open** the first time. |

Linux packages need OpenSSL 3 and glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).

To cut a release, bump `version` in `app/Cargo.toml`, then push a matching tag (`git tag v0.1.0 && git push origin v0.1.0`); the workflow attaches every package above to the GitHub release.

From the unpacked Linux tarball or from `desktop/` in a source checkout, `install.sh` installs the binary to `${PREFIX:-$HOME/.local}/bin/lyrics-island` together with the desktop entry and icon under `${XDG_DATA_HOME:-$HOME/.local/share}`:

```sh
./install.sh
# Remove the installed files:
./install.sh --uninstall
```

To build from source you need Rust (stable). On Linux also install `pkg-config`, `libssl-dev`, `libx11-dev` and `libxcb1-dev` (or your distribution's equivalents). `./install.sh` runs `cargo build --release` automatically when `target/release/lyrics-island` is missing, or you can build directly:

```sh
cd desktop
cargo build --release
# target/release/lyrics-island (.exe on Windows)
```

On macOS, `target/release/libmr_helper.dylib` must sit in `Lyrics Island.app/Contents/Frameworks/`; see `.github/workflows/desktop.yml` for the full bundle layout.

The Windows installer is built from `packaging/lyrics-island.iss` with [Inno Setup](https://jrsoftware.org/isinfo.php) 6: `ISCC /DAppVersion=<version> packaging\lyrics-island.iss` after `cargo build --release`.

## Updates

At start and then once a day the app asks the GitHub API for the latest release (`api.github.com/repos/yoelngl/lyrics-island/releases/latest`; no other data is sent). When it's newer than the running version:

- **Windows, installed with Setup:** the new Setup is downloaded to `%LOCALAPPDATA%\lyrics-island\update\` and run silently the next time the app starts. Setup closes the app, replaces it and starts the new version.
- **Everywhere else** (portable `.exe`, Linux packages, AppImage, macOS): the tray menu gets **Update available: \<version\>…**, which opens the release page.

## Settings and config

Choose **Settings...** in the tray menu (or run `lyrics-island --settings`) to configure appearance, lyric timing, media source, launch at login, local `.lrc` folders and global shortcuts (including an interactive shortcut recorder). Only one instance of `lyrics-island` can run at a time: launching it again (from the app menu or a terminal) shows the island if it was hidden, then exits; `lyrics-island --settings` opens Settings in the running copy.

Settings are stored as `config.json` in:

| System | Folder |
|---|---|
| Linux | `~/.config/lyrics-island/` |
| macOS | `~/Library/Application Support/lyrics-island/` |
| Windows | `%APPDATA%\lyrics-island\` |

The file is created with defaults on first start, and **Open config file** in the tray menu opens it in your text editor. External edits to `config.json` are reloaded automatically while the app is running. At startup, a file that isn't valid JSON is renamed to `config.json.bak` and replaced with defaults.

**Launch at login** is switched on at that first start (no `config.json` yet). It isn't stored in `config.json` but in the system's own place (Linux `~/.config/autostart/`, macOS `~/Library/LaunchAgents/`, Windows the `HKCU\…\Run` registry key), so turning it off sticks across restarts and updates.

| Key | Default | Meaning |
|---|---|---|
| `ui.island_visible` | `true` | Show the island |
| `ui.island_locked` | `false` | The island can't be dragged |
| `ui.desktop_visible` | `false` | Show the desktop lyrics overlay |
| `ui.click_through` | `false` | Both overlays ignore the mouse |
| `ui.theme` | `"system"` | Colour theme for the island and settings window: `"system"`, `"dark"` or `"light"` |
| `ui.island_max_width` | `850` | Maximum width of the collapsed island in logical pixels (200 to 1400) |
| `ui.island_font_pt` | `11` | Font size of the collapsed island lyric line in points (8 to 18) |
| `ui.desktop_font_px` | `34` | Font size of the desktop lyrics in pixels (16 to 96) |
| `ui.offset_ms` | `0` | Added to the playback position in ms (−30000 to 30000). Positive values show lines earlier |
| `ui.karaoke` | `true` | Word-by-word highlight |
| `ui.island_pos`, `ui.desktop_pos` | `null` | Window position as `[x, y]` in physical pixels; `null` = island top centre, desktop lyrics bottom centre |
| `preferred_player` | `null` | Pinned player ID (MPRIS bus name, GSMTC app ID or macOS bundle ID); `null` picks automatically |
| `lrc_dirs` | `[]` | Folders searched for `.lrc` files (see below) |
| `hotkeys.*` | see below | Key combinations; an empty string disables one |

## Local lyrics

For a local audio file the app first looks for an `.lrc` file with the same name next to it. Then it looks in each `lrc_dirs` folder (not subfolders) for `Artist - Title.lrc`, then `Title.lrc`. Case is ignored and suffixes such as `(Official Video)` are stripped from the title first. Enhanced LRC word tags (`<01:02.34>`) enable the karaoke highlight.

## Hotkeys

| Key | Default | Action |
|---|---|---|
| `toggle_island` | `Ctrl+Alt+L` | Show or hide the island |
| `toggle_desktop` | `Ctrl+Alt+D` | Show or hide desktop lyrics |
| `toggle_click_through` | `Ctrl+Alt+T` | Toggle click-through |
| `play_pause` | `Ctrl+Alt+P` | Play or pause |
| `offset_earlier` | `Ctrl+Alt+Left` | Show lines 250 ms earlier (offset +250 ms) |
| `offset_later` | `Ctrl+Alt+Right` | Show lines 250 ms later (offset −250 ms) |
| `offset_reset` | `Ctrl+Alt+0` | Offset back to 0 |

Shortcuts can be recorded interactively in **Settings...** or edited in `config.json`, and changes apply immediately without restarting. Modifiers are `Ctrl`, `Alt` (`Option`), `Shift` and `Super` (`Cmd`); keys are names such as `A`, `0`, `F5`, `Space`, `Left`. Non-function keys require at least one modifier. A combination that doesn't parse or is already taken by another app is skipped.

## Tray

The tray (menu bar on macOS) icon menu has: Settings..., Show island, Desktop lyrics, Click-through, Karaoke highlight, Theme (System, Dark, Light), Player (automatic selection or a specific active player), Lyrics offset (earlier, later, Reset, and the current value), Reset window positions, Launch at login, Open config file and Quit.

## Platform notes

- **Linux:** media comes from event-driven MPRIS (`PropertiesChanged` and `Seeked` D-Bus signals). On Wayland sessions the app runs through XWayland by default so overlay windows can be placed anywhere on screen, and falls back to native Wayland (`wl_shm`) when X11 is absent or `LYRICS_ISLAND_BACKEND=wayland` is set. On Wayland sessions, global shortcuts also register with `org.freedesktop.portal.GlobalShortcuts` so hotkeys work while native Wayland windows have focus. The tray icon needs a StatusNotifier host: KDE and most panels have one; on GNOME install the AppIndicator extension.
- **macOS:** media comes from MediaRemote through a small helper library loaded into the system `perl` (macOS 15.4 and later only let Apple-signed processes read it). If that fails, Spotify and Music are read through AppleScript, and macOS asks for permission the first time. The app has no Dock icon.
- **Windows:** media comes from the system media controls (GSMTC), so any app that shows up in the volume flyout works.

Errors go to stderr: start the app from a terminal on Linux or macOS to see them. The Windows build has no console.
