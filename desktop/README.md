# Lyrics Island desktop

A small native app for Windows, macOS and Linux that shows time-synced lyrics for whatever is playing in a floating window:

- **Island:** a pill showing the current line, configurable in maximum width and font size. Click it to expand: album art, title, artist, the previous, current and next lines, a progress bar, previous/play/next buttons, and the lyrics source. Click the source to list every source that has lyrics for the song, each marked word-timed ("words") or line-timed ("lines"), and pick one: the island shows it now and on every later play of the song. **Best match** goes back to the automatic choice. The card grows away from the nearest screen edge: to the right when the pill is in the left third of the screen, to the left in the right third, and both ways in the middle (upward near the bottom). Click or drag the progress bar to seek, or click the previous or next lyric line to jump to it. While expanded, `Tab` moves focus, `Enter` or `Space` activates the focused control, `Left` and `Right` seek backward or forward, and `Escape` collapses the card. Clicking elsewhere also collapses it.
- **Hover buttons:** point at the pill for previous, play/pause and next bubbles in the pill's glass, below it (above it when the pill sits low on the screen) and on the pill's side like its text: flush left, centred or flush right. Between lyrics the pill shows the song title with the artist in a smaller gray row under it.
- **Right-click menu:** right-click the pill for Hide lyrics, Lock position, Click-through, Karaoke highlight, Reset placement, Settings… and Quit. Show the island again from the tray menu, Settings or the hotkey.
- **Liquid glass look:** the island, its menu and the Settings window are frosted-glass panels in blues and whites, tinted by the album art, in light, dark or system-following themes (`system`, `dark`, `light`).
- **Karaoke highlight:** words light up as they are sung when the lyrics have word timings.
- **Lyrics:** a local `.lrc` file if there is one, otherwise all of Limusic, Unison, LyricsPlus, lrc.red, Better Lyrics, Boidu, LRCLIB, Netease, QQ Music, KuGou, and as fallbacks LastWave and lrc mux, asked at once. The first valid answer is shown right away and a better one replaces it when it arrives; a word-timed result wins over a line-timed one, and between equals the source earlier in this list wins. Only synced lyrics are used, only when they match the song's length within 3 seconds, and, when LRCLIB has the song, only when their text is the same song as LRCLIB's. Line-timed lyrics are replaced if Better Lyrics or Boidu have word-timed ones a few seconds later. Online results are cached in the user cache folder under `lyrics-island/desktop/`: a source you picked and word-timed lyrics for good, line-timed ones for a day, misses for an hour.

The island can be dragged; its position is saved. Drag its bottom edge down (its top edge up when it sits near the bottom of the screen) to show two lyric lines: the current line, then the next. The number of lines is saved; between lyric lines the song title shows alone, centered, and the island shows one line while a song has no lyrics. A long line wraps onto a second row. **Lock position** (right-click menu or tray) stops it from being dragged. In click-through mode the island ignores the mouse, so use the tray menu, a hotkey, or the app's dock entry to turn it off again: on Linux, **Settings** in the app icon's right-click menu (dock or app grid); on Windows, the **Settings** task in the jump list (right-click the app pinned to the taskbar or Start); on macOS, a Dock icon appears while the island is hidden or click-through is on, and its menu has **Settings…**.

## Install

Download the build for your system from the [latest GitHub release](https://github.com/yoelngl/lyrics-island/releases/latest) (or the `Desktop app` workflow artifacts for unreleased commits):

| System | File |
|---|---|
| Debian, Ubuntu, Mint | `lyrics-island_<version>_amd64.deb` (`sudo apt install ./lyrics-island_*.deb`) |
| Fedora, openSUSE, RHEL | `lyrics-island-<version>-1.x86_64.rpm` (`sudo dnf install ./lyrics-island-*.rpm`) |
| Arch, Manjaro, EndeavourOS | `lyrics-island-<version>-1-x86_64.pkg.tar.zst` (`sudo pacman -U lyrics-island-*.pkg.tar.zst`) |
| Any other Linux | `Lyrics_Island-<version>-x86_64.AppImage` (`chmod +x` and run), `lyrics-island-linux-x86_64.tar.gz` or the standalone `lyrics-island` binary |
| Windows | `lyrics-island-<version>-windows-x86_64-setup.exe`: per-user installer with a Start menu entry and an uninstaller in Settings → Apps. |
| macOS (Apple silicon) | `Lyrics-Island-<version>-macos-arm64.dmg`: open it and drag **Lyrics Island** to Applications. The app is not notarized: right-click it and choose **Open** the first time. |

Linux packages need OpenSSL 3 and glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).

To cut a release, bump `version` in `app/Cargo.toml`, add a `## [x.y.z]` section to `../CHANGELOG.md`, then push a matching tag (`git tag v0.4.2 && git push origin v0.4.2`); the workflow attaches every package above to the GitHub release and uses that changelog section as its notes.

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

At start and then once a day the app asks the GitHub API for the latest release (`api.github.com/repos/yoelngl/lyrics-island/releases/latest`; no other data is sent). When it's newer than the running version, an **Update available** popup opens: at every start of the app, whenever you open the app again while it runs (Start menu or taskbar search, app menu, Spotlight, the Dock), and again for each newer release. The tray's **Update available: \<version\>…** reopens it.

Along with the popup, a system notification says the version is ready, so it's seen when the popup is behind other windows. Clicking it opens the popup on Linux and Windows. On Windows it needs the Start menu shortcut that Setup creates; the portable `.exe` shows only the popup.

**What's new** in the popup opens the list of changes in that release (the bullet points of its `CHANGELOG.md` section, so write them in plain words); click it again to close the list.

In Settings → About, **Download update** downloads and installs right there, without the popup: the row shows the status and a progress bar, and the button becomes **Cancel** while it downloads.

**Update now** downloads the release file for your install straight from GitHub, with a live progress bar, into the cache folder (`~/.cache/lyrics-island/update/`, `%LOCALAPPDATA%\lyrics-island\update\`, `~/Library/Caches/lyrics-island/update/`), then installs it:

| Installed as | Install step |
|---|---|
| `.deb` / `.rpm` / Arch package | `dpkg -i` / `rpm -U` / `pacman -U` through `pkexec`, which asks for your password; then the app restarts |
| AppImage, or `install.sh` / the tarball in your home folder | the file is swapped in place; then the app restarts |
| Windows Setup | Setup runs silently, closes the app and starts the new version |
| macOS | the `.dmg` opens; drag Lyrics Island into Applications |

Any other install (a portable Windows `.exe`, a tarball unpacked under `/usr`, an Intel Mac) gets **Open download page** instead.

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
| `ui.click_through` | `false` | The island ignores the mouse |
| `ui.theme` | `"system"` | Colour theme for the island and settings window: `"system"`, `"dark"` or `"light"` |
| `ui.island_max_width` | `850` | Maximum width of the collapsed island in logical pixels (200 to 1400) |
| `ui.island_font_pt` | `11` | Font size of the collapsed island lyric line in points (8 to 18) |
| `ui.island_rows` | `1` | Lyric lines the collapsed island shows (1 or 2): the current line, then the next. One line while the song has no lyrics |
| `ui.offset_ms` | `0` | Added to the playback position in ms (−30000 to 30000). Positive values show lines earlier |
| `ui.karaoke` | `true` | Word-by-word highlight |
| `ui.island_pos` | `null` | Island position as `[x, y]` in physical pixels; `null` = top centre. The island always stays inside the screen's work area, clear of the taskbar, panels, the menu bar and the Dock |
| `preferred_player` | `null` | Pinned player ID (MPRIS bus name, GSMTC app ID or macOS bundle ID); `null` picks automatically |
| `lrc_dirs` | `[]` | Folders searched for `.lrc` files (see below) |
| `hotkeys.*` | see below | Key combinations; an empty string disables one |

## Local lyrics

For a local audio file the app first looks for an `.lrc` file with the same name next to it. Then it looks in each `lrc_dirs` folder (not subfolders) for `Artist - Title.lrc`, then `Title.lrc`. Case is ignored and suffixes such as `(Official Video)` are stripped from the title first. Enhanced LRC word tags (`<01:02.34>`) enable the karaoke highlight.

## Hotkeys

| Key | Default | Action |
|---|---|---|
| `toggle_island` | `Ctrl+Alt+L` | Show or hide the island |
| `toggle_click_through` | `Ctrl+Alt+T` | Toggle click-through |
| `play_pause` | `Ctrl+Alt+P` | Play or pause |
| `offset_earlier` | `Ctrl+Alt+Left` | Show lines 250 ms earlier (offset +250 ms) |
| `offset_later` | `Ctrl+Alt+Right` | Show lines 250 ms later (offset −250 ms) |
| `offset_reset` | `Ctrl+Alt+0` | Offset back to 0 |
| `reset_placement` | `Ctrl+Alt+R` | Move the island back to the top centre of the main screen |

Shortcuts can be recorded interactively in **Settings...** or edited in `config.json`, and changes apply immediately without restarting. Modifiers are `Ctrl`, `Alt` (`Option`), `Shift` and `Super` (`Cmd`); keys are names such as `A`, `0`, `F5`, `Space`, `Left`. Non-function keys require at least one modifier. A combination that doesn't parse or is already taken by another app is skipped.

## Tray

The tray (menu bar on macOS) icon menu has: Settings..., Show island, Click-through, Karaoke highlight, Theme (System, Dark, Light), Player (automatic selection or a specific active player), Lyrics offset (earlier, later, Reset, and the current value), Reset window positions, Launch at login, Open config file and Quit.

Right-click the island for Hide lyrics, Lock position, Click-through, Karaoke highlight, Reset placement, Settings… and Quit.

## Platform notes

- **Linux:** media comes from event-driven MPRIS (`PropertiesChanged` and `Seeked` D-Bus signals). On Wayland sessions the app runs through XWayland by default so overlay windows can be placed anywhere on screen, and falls back to native Wayland (`wl_shm`) when X11 is absent or `LYRICS_ISLAND_BACKEND=wayland` is set. On Wayland sessions, global shortcuts also register with `org.freedesktop.portal.GlobalShortcuts` so hotkeys work while native Wayland windows have focus. The tray icon needs a StatusNotifier host: KDE and most panels have one; on GNOME install the AppIndicator extension.
- **macOS:** media comes from MediaRemote through a small helper library loaded into the system `perl` (macOS 15.4 and later only let Apple-signed processes read it). If that fails, Spotify and Music are read through AppleScript, and macOS asks for permission the first time. The app has no Dock icon.
- **Windows:** media comes from the system media controls (GSMTC), so any app that shows up in the volume flyout works.

Errors go to stderr: start the app from a terminal on Linux or macOS to see them. The Windows build has no console.
