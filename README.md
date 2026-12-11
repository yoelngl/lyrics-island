<h1 align="center">
  <img src="desktop/packaging/lyrics-island.svg" alt="Lyrics Island" width="64" valign="middle" /> Lyrics Island
</h1>

<p align="center">
  <a href="https://github.com/yoelngl/lyrics-island"><img src="https://img.shields.io/github/stars/yoelngl/lyrics-island?style=flat&amp;label=%E2%98%85&amp;color=7c4dff" alt="GitHub stars" /></a>
  <a href="https://github.com/yoelngl/lyrics-island/releases/latest"><img src="https://img.shields.io/github/v/release/yoelngl/lyrics-island?style=flat&amp;color=7c4dff" alt="Latest release" /></a>
  <a href="https://github.com/yoelngl/lyrics-island/releases"><img src="https://img.shields.io/github/downloads/yoelngl/lyrics-island/total?style=flat&amp;color=7c4dff" alt="Total downloads" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-7c4dff?style=flat" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/GNOME%20Shell-45%20%7C%2046%20%7C%2047-4A86CF?style=flat&amp;logo=gnome&amp;logoColor=white" alt="GNOME Shell 45, 46 and 47" />
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows%20%7C%20macOS-4493F8?style=flat-square" alt="Supported platforms: Linux, Windows and macOS" />
</p>

<h2 align="center">Synced lyrics in a Dynamic Island.</h2>

<p align="center">
  A pill that follows whatever you're playing and lights up every word as it's sung. Live in the GNOME top bar, or float it anywhere on Linux, Windows and macOS.
</p>

<h3 align="center"><a href="https://github.com/yoelngl/lyrics-island/releases/latest">Download the desktop app</a> &nbsp;·&nbsp; <a href="#linux-gnome-shell-extension">Install the GNOME extension →</a></h3>

<p align="center">
  <img src="docs/media/desktop-app-demo.gif" alt="Desktop app: expanding the island, seeking, skipping a track, switching theme in Settings, turning on desktop lyrics and dragging the island" width="760" />
  <br /><sub><a href="docs/media/desktop-app-demo.mp4">Full-quality video</a></sub>
</p>

## Features

<table>
<tr>
<td width="50%" valign="middle">

### Word-by-word karaoke

Lyrics with word timing light up as they're sung; line-synced lyrics follow line by line. Untimed lyrics are skipped, so what you see is always in time.

[Lyrics sources ↓](#lyrics-sources)

</td>
<td width="50%">
  <img src="docs/media/app-compact.png" alt="Compact island with the sung words of the line highlighted" width="100%" />
  <img src="docs/media/ext-compact-light.png" alt="The same karaoke line in the light theme" width="100%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Drag It Anywhere

The island and the desktop-lyrics overlay go wherever you drop them, and remember the spot. Lock the position from the right-click menu once it's where you want it.

[Full-quality video](docs/media/drag-demo.mp4)

</td>
<td width="50%">
  <img src="docs/media/drag-demo.gif" alt="Dragging the island around the screen and moving the desktop lyrics overlay up and back down" width="100%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Lives in Your Top Bar

On GNOME, the extension replaces the clock with the island. Click it for the full card; skip, pause and resume without leaving what you're doing.

[Install the extension →](#linux-gnome-shell-extension) · [Full-quality video](docs/media/extension-demo.mp4)

</td>
<td width="50%">
  <img src="docs/media/extension-demo.gif" alt="GNOME extension: karaoke lyrics in the top bar, expanding the island, skipping and pausing" width="100%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Click to Expand

Album art, the previous, current and next lines, a progress bar you can click or drag to seek, and playback controls. Click a lyric line to jump to it. The card opens away from the nearest screen edge.

</td>
<td width="50%">
  <img src="docs/media/app-expanded.png" alt="Expanded island with album art, three lyric lines, seek bar, controls and the settings gear" width="100%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Desktop Lyrics

A large transparent overlay with the current and next line, for when the island is too small to read from across the room.

</td>
<td width="50%">
  <img src="docs/media/app-desktop-lyrics.png" alt="The island at the top and the large desktop-lyrics overlay at the bottom of the screen" width="100%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Settings That Apply Live

Theme (system, dark or light), sizes, lyric offset, player, local `.lrc` folders, launch at login and shortcuts. Changes apply immediately, and so do edits to `config.json`.

[All settings →](desktop/README.md#settings-and-config)

</td>
<td width="50%">
  <img src="docs/media/app-settings.png" alt="Settings window in the dark theme" width="49%" />
  <img src="docs/media/app-settings-light.png" alt="Settings window in the light theme" width="49%" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Tray and Right-Click Menus

Toggle the island, desktop lyrics, click-through and karaoke, pick a theme or player, and nudge the lyric offset from the tray or the island itself.

</td>
<td width="50%">
  <img src="docs/media/app-tray.png" alt="Tray menu" width="45%" valign="top" />
  <img src="docs/media/app-menu.png" alt="Island right-click menu" width="50%" valign="top" />
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### GNOME Preferences

The extension has its own preferences window: theme, karaoke, width, font size, lyric offset and which players and websites to follow, in priority order.

[Extension settings ↓](#extension-settings)

</td>
<td width="50%">
  <img src="docs/media/ext-prefs.png" alt="Extension preferences window" width="100%" />
</td>
</tr>
</table>

**Also in the box:**

- **[Global hotkeys](#desktop-app-usage)**: show or hide the island and desktop lyrics, play/pause, and shift the lyric timing without touching the mouse.
- **[Local `.lrc` files](desktop/README.md#local-lyrics)**: point it at your lyrics folders; Enhanced LRC word tags get karaoke too.
- **[Browser tabs](#players)**: YouTube Music, SoundCloud, Spotify and Apple Music in a browser are recognised by window title, even in a background tab.
- **Click-through**: overlays ignore the mouse so they never get in the way.
- **[Automatic updates](desktop/README.md#updates)**: the Windows installer keeps itself up to date; elsewhere the tray tells you when a new release is out.
- **Launch at login**, **single instance**, and a **lyrics cache** so repeat plays load instantly.

Captured on Ubuntu 24.04 (GNOME Shell 46, X11) with a demo player; lyrics come from the live sources.

---

## Supported Players

Works with **any media player** the system knows about: MPRIS on Linux, the media controls (volume flyout) on Windows, and Spotify/Music on macOS.

<p>
  <a href="https://music.youtube.com"><kbd><img src="https://www.google.com/s2/favicons?domain=music.youtube.com&sz=64" alt="" width="16" valign="middle" /> YouTube Music</kbd></a> &nbsp;
  <a href="https://github.com/pear-devs/pear-desktop"><kbd><img src="https://www.google.com/s2/favicons?domain=github.com&sz=64" alt="" width="16" valign="middle" /> Pear Desktop</kbd></a> &nbsp;
  <a href="https://open.spotify.com"><kbd><img src="https://www.google.com/s2/favicons?domain=spotify.com&sz=64" alt="" width="16" valign="middle" /> Spotify</kbd></a> &nbsp;
  <a href="https://soundcloud.com"><kbd><img src="https://www.google.com/s2/favicons?domain=soundcloud.com&sz=64" alt="" width="16" valign="middle" /> SoundCloud</kbd></a> &nbsp;
  <a href="https://music.apple.com"><kbd><img src="https://www.google.com/s2/favicons?domain=music.apple.com&sz=64" alt="" width="16" valign="middle" /> Apple Music</kbd></a> &nbsp;
  <a href="https://cider.sh"><kbd><img src="https://www.google.com/s2/favicons?domain=cider.sh&sz=64" alt="" width="16" valign="middle" /> Cider</kbd></a> &nbsp;
  <kbd>Limusic</kbd> &nbsp;
  <kbd>BitChord</kbd> &nbsp;
  <kbd>+ any MPRIS / system media player</kbd>
</p>

### Lyrics Sources

<p>
  <kbd>Limusic</kbd> &nbsp;
  <a href="https://unison.betterlyrics.org"><kbd>Unison</kbd></a> &nbsp;
  <a href="https://lyricsplus.binimum.org"><kbd>LyricsPlus</kbd></a> &nbsp;
  <a href="https://lrc.red"><kbd>lrc.red</kbd></a> &nbsp;
  <a href="https://api.betterlyrics.org"><kbd>Better Lyrics</kbd></a> &nbsp;
  <a href="https://lrclib.net"><kbd><img src="https://www.google.com/s2/favicons?domain=lrclib.net&sz=64" alt="" width="16" valign="middle" /> LRCLIB</kbd></a> &nbsp;
  <a href="https://music.163.com"><kbd><img src="https://www.google.com/s2/favicons?domain=music.163.com&sz=64" alt="" width="16" valign="middle" /> Netease Cloud Music</kbd></a> &nbsp;
  <a href="https://y.qq.com"><kbd><img src="https://www.google.com/s2/favicons?domain=y.qq.com&sz=64" alt="" width="16" valign="middle" /> QQ Music</kbd></a> &nbsp;
  <a href="https://www.kugou.com"><kbd><img src="https://www.google.com/s2/favicons?domain=kugou.com&sz=64" alt="" width="16" valign="middle" /> KuGou</kbd></a> &nbsp;
  <kbd>+ your own .lrc files</kbd>
</p>

Word-timed results win over line-timed ones; without synced lyrics the island shows title and artist.

---

## Install

### Desktop app — Linux, Windows, macOS

- **[Download from the latest release](https://github.com/yoelngl/lyrics-island/releases/latest)**
- Or grab a v0.1.0 build directly: [Windows (.exe)](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/lyrics-island-0.1.0-windows-x86_64.exe) · [macOS Apple Silicon (.dmg)](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/Lyrics-Island-0.1.0-macos-arm64.dmg) · [Debian/Ubuntu (.deb)](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/lyrics-island_0.1.0_amd64.deb) · [Fedora/openSUSE (.rpm)](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/lyrics-island-0.1.0-1.x86_64.rpm) · [Arch (.pkg.tar.zst)](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/lyrics-island-0.1.0-1-x86_64.pkg.tar.zst) · [AppImage](https://github.com/yoelngl/lyrics-island/releases/download/v0.1.0/Lyrics_Island-0.1.0-x86_64.AppImage) · [All builds](https://github.com/yoelngl/lyrics-island/releases/latest)

### GNOME Shell extension — GNOME 45, 46, 47

```sh
git clone https://github.com/yoelngl/lyrics-island.git ~/.local/share/gnome-shell/extensions/lyrics-island@b-log
# restart GNOME Shell (X11: Alt+F2, r, Enter · Wayland: log out and in), then:
gnome-extensions enable lyrics-island@b-log
```

On GNOME, pick one of the two; running both shows two islands.

### Step-by-step

- [Windows](#windows)
- [macOS](#macos)
- [Linux: desktop app](#linux-desktop-app)
- [Linux: GNOME Shell extension](#linux-gnome-shell-extension)
- [Build from source (any system)](#build-from-source)

### Windows

Windows 10 or 11, 64-bit. No administrator rights needed.

1. Download `lyrics-island-<version>-windows-x86_64-setup.exe` (the installer is in releases after v0.1.0; v0.1.0 has only the portable `.exe` below).
2. Run it. The build is not signed, so SmartScreen may say *Windows protected your PC*: click **More info**, then **Run anyway**.
3. Click through Setup. It installs to `%LOCALAPPDATA%\Programs\Lyrics Island\`, adds **Lyrics Island** to the Start menu (so you can find it by typing "Lyrics" in the taskbar search), and starts the app.
4. The island appears at the top centre of the screen, and an icon appears in the system tray (it may be hidden behind the `^` arrow).
5. **Launch at login** is on from the first start; turn it off in the tray menu if you don't want it. Right-click **Lyrics Island** in Start and choose **Pin to taskbar** for a taskbar button.

Any player that shows up in the Windows volume / media flyout works (Spotify, browsers, Apple Music, Pear Desktop and so on).

**Updates:** the installed app checks GitHub for a new release when it starts and once a day. When there is one, it downloads the new Setup in the background and installs it silently the next time the app starts, then reopens itself.

**Uninstall:** **Settings → Apps → Installed apps → Lyrics Island → Uninstall**. This also removes the Start menu entry and **Launch at login**. Settings (`%APPDATA%\lyrics-island\`) and the lyrics cache (`%LOCALAPPDATA%\lyrics-island\`) are kept; delete them by hand if you like.

**Portable instead:** `lyrics-island-<version>-windows-x86_64.exe` runs without installing. Move it to a permanent folder before the first start: **Launch at login** is switched on then and remembers its location. The portable copy doesn't update itself; the tray shows **Update available** with a link to the release instead.

### macOS

macOS 11 or later on Apple silicon (M1 and newer). There is no Intel build; Intel Macs can [build from source](#build-from-source).

1. Download `Lyrics-Island-<version>-macos-arm64.dmg` and open it.
2. Drag **Lyrics Island** onto **Applications**.
3. The app is not notarized. Open **Applications**, right-click **Lyrics Island**, choose **Open**, then **Open** again in the dialog. You only need to do this once.
   - If macOS 15 or later only offers **Move to Trash**: open **System Settings → Privacy & Security**, scroll down and click **Open Anyway**. Or run this in Terminal:

     ```sh
     xattr -dr com.apple.quarantine "/Applications/Lyrics Island.app"
     ```

4. The island appears at the top of the screen, and an icon appears in the menu bar. The app has no Dock icon while it runs normally.
5. The first time it reads Spotify or Music, macOS may ask to let Lyrics Island control them; click **OK**.
6. **Launch at login** is on from the first start; turn it off in the menu bar icon's menu if you don't want it.

**Uninstall:** turn off **Launch at login**, choose **Quit**, drag the app from Applications to the Trash, and optionally delete `~/Library/Application Support/lyrics-island/` (settings) and `~/Library/Caches/lyrics-island/` (lyrics cache).

### Linux: desktop app

Works on any desktop (GNOME, KDE Plasma, Xfce, Cinnamon, Sway, Hyprland…), X11 or Wayland. Needs a 64-bit x86 system with glibc 2.35 or newer and OpenSSL 3 (Ubuntu 22.04, Debian 12, Fedora 36 and later). Your player must support MPRIS, which nearly all Linux players and browsers do.

Pick the package for your distribution:

**Debian, Ubuntu, Linux Mint, Pop!_OS**

```sh
sudo apt install ./lyrics-island_<version>_amd64.deb
```

**Fedora, openSUSE, RHEL**

```sh
sudo dnf install ./lyrics-island-<version>-1.x86_64.rpm      # Fedora / RHEL
sudo zypper install ./lyrics-island-<version>-1.x86_64.rpm   # openSUSE
```

**Arch, Manjaro, EndeavourOS**

```sh
sudo pacman -U lyrics-island-<version>-1-x86_64.pkg.tar.zst
```

**Any other distribution: AppImage (no install)**

```sh
chmod +x Lyrics_Island-<version>-x86_64.AppImage
./Lyrics_Island-<version>-x86_64.AppImage
```

If it fails to start with a FUSE error, run it with `--appimage-extract-and-run`, or install `libfuse2` (`fuse2` on Arch, `fuse-libs` on Fedora).

**Any other distribution: tarball (installs into your home folder, no root)**

```sh
mkdir lyrics-island && tar -xzf lyrics-island-linux-x86_64.tar.gz -C lyrics-island
cd lyrics-island
./install.sh
```

This puts the binary in `~/.local/bin/lyrics-island` and adds a menu entry and icon. Set `PREFIX` to install elsewhere (`PREFIX=/opt/lyrics-island ./install.sh`).

**Start it** from your app menu (**Lyrics Island**) or by running `lyrics-island`. It starts with every login from then on (**Launch at login** in the tray menu turns that off).

**Tray icon on GNOME:** GNOME has no tray by default. Install the [AppIndicator and KStatusNotifierItem Support](https://extensions.gnome.org/extension/615/appindicator-support/) extension (Ubuntu ships it already) to get the tray menu. Without it, open Settings from the app icon's right-click menu or with `lyrics-island --settings`.

**Wayland:** the app runs through XWayland so the island can sit anywhere on screen. Global hotkeys use the desktop portal; your desktop may ask you to confirm them the first time.

**Uninstall:**

| Installed with | Remove with |
|---|---|
| `.deb` | `sudo apt remove lyrics-island` |
| `.rpm` | `sudo dnf remove lyrics-island` / `sudo zypper remove lyrics-island` |
| Arch package | `sudo pacman -R lyrics-island` |
| AppImage | delete the file |
| tarball | `./install.sh --uninstall` from the unpacked folder |

Turn off **Launch at login** first, or delete `~/.config/autostart/lyrics-island.desktop` afterwards. Settings live in `~/.config/lyrics-island/`, the lyrics cache in `~/.cache/lyrics-island/`.

### Linux: GNOME Shell extension

For GNOME Shell 45, 46 or 47 (tested on 46, X11). Check your version with `gnome-shell --version`.

1. Install Git if you don't have it (`sudo apt install git`, `sudo dnf install git` or `sudo pacman -S git`). The `gnome-extensions` command comes with GNOME Shell.

2. Clone into the extensions folder. The folder name must be the extension's uuid:

   ```sh
   git clone https://github.com/yoelngl/lyrics-island.git \
     ~/.local/share/gnome-shell/extensions/lyrics-island@b-log
   ```

3. Restart GNOME Shell so it finds the new extension:
   - X11: press `Alt+F2`, type `r`, press Enter.
   - Wayland: log out and back in.

4. Enable it:

   ```sh
   gnome-extensions enable lyrics-island@b-log
   ```

It now starts with every login. Start playback in a player and the island appears in the top bar.

**Update:**

```sh
git -C ~/.local/share/gnome-shell/extensions/lyrics-island@b-log pull
```

then restart GNOME Shell as in step 3.

**Uninstall:**

```sh
gnome-extensions uninstall lyrics-island@b-log
```

### Build from source

Needs [Rust](https://rustup.rs) (stable) and Git.

| System | Extra packages |
|---|---|
| Debian / Ubuntu | `sudo apt install build-essential pkg-config libssl-dev libx11-dev libxcb1-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config openssl-devel libX11-devel libxcb-devel` |
| Arch | `sudo pacman -S base-devel pkgconf openssl libx11 libxcb` |
| macOS | `xcode-select --install` |
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++** (rustup offers to install it) |

```sh
git clone https://github.com/yoelngl/lyrics-island.git
cd lyrics-island/desktop
cargo build --release
```

The app is `target/release/lyrics-island` (`lyrics-island.exe` on Windows).

- **Linux:** run `./install.sh` from `desktop/` to install it with a menu entry.
- **Windows:** copy the `.exe` to a permanent folder and continue from [Windows](#windows) step 3.
- **macOS:** the app must run from a bundle with `libmr_helper.dylib` in `Contents/Frameworks/`, or it can only read Spotify and Music. See the *Package macOS* step in [`.github/workflows/desktop.yml`](.github/workflows/desktop.yml) for the bundle layout.

---

## Desktop app usage

Click the island to expand it: album art, previous/current/next lines, a seekable progress bar and playback buttons. Right-click it for Hide lyrics, Lock position, Desktop lyrics, Click-through, Karaoke highlight, Settings and Quit. Default hotkeys:

| Hotkey | Action |
|---|---|
| `Ctrl+Alt+L` | Show or hide the island |
| `Ctrl+Alt+D` | Show or hide desktop lyrics |
| `Ctrl+Alt+T` | Toggle click-through |
| `Ctrl+Alt+P` | Play or pause |
| `Ctrl+Alt+Left` / `Right` | Lyrics 250 ms earlier / later |
| `Ctrl+Alt+0` | Reset the lyrics offset |

On macOS `Alt` is `Option`. Settings, config keys, local `.lrc` lyrics and platform details are in [`desktop/README.md`](desktop/README.md).

## Extension settings

Open the preferences window:

```sh
gnome-extensions prefs lyrics-island@b-log
```

| Setting | Range | Default | Meaning |
|---|---|---|---|
| Lyric offset (ms) | -5000 to 5000 | 0 | Added to the playback position. Positive values show lines earlier |
| Maximum compact width (px) | 200 to 1400 | 850 | Widest the collapsed island may grow |
| Compact lyric font size (pt) | 8 to 18 | 11 | Font size of the lyric line |
| Island colour theme | system / dark / light | system | `system` follows the desktop light/dark style |
| Karaoke highlight (`karaoke`) | on / off | on | Highlight the sung part of the line when the lyrics have word timing |
| Players (`players`) | (name, on) pairs | the six built-ins, all on | Apps and websites to show lyrics for, highest priority first. All off = no player |

The same keys are available from the command line:

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/lyrics-island@b-log/schemas \
  set org.gnome.shell.extensions.lyrics-island players "[('YouTube Music', true), ('Spotify', true), ('VLC media player', true)]"
```

### Players

| Entry | Matches the app | Matches the website (browser window title contains) |
|---|---|---|
| YouTube Music | `youtubemusic`, Pear Desktop, `ytmdesktop`, `ytmusic` | YouTube Music |
| SoundCloud | `soundcloud` | SoundCloud |
| Spotify | `spotify` | Spotify |
| Limusic | `limusic` | — |
| BitChord | `bitchord` | — |
| Apple Music | Cider, `applemusic` | Apple Music |

Apps are matched by MPRIS bus name or app name, ignoring case, spaces, `-` and `_`. A custom entry matches an app containing its name, or a browser window whose title contains it as typed. Higher in the list wins when several play.

Browsers (Chrome, Chromium, Firefox, Brave, Edge, Vivaldi, Opera, Zen, LibreWolf, Epiphany) don't tell MPRIS which site is playing, so the extension reads the titles of that browser's windows every 2 seconds. Once a window title has shown the site, the match holds until another listed site is seen or the browser closes, so a playlist keeps its lyrics from song to song in a background tab.

Built-in entries can be switched off but not removed. In the preferences window, add your own app by name; players that are open but not in the list are offered with a Follow button.

## Troubleshooting

- **No island (Linux):** check that the player exposes MPRIS (`busctl --user list | grep org.mpris.MediaPlayer2`). For the extension, also check that it is in the players list.
- **No island (Windows):** check that the player appears in the media flyout next to the volume control.
- **Lyrics early or late:** adjust the lyrics offset (extension preferences, or the desktop app's hotkeys / tray menu).
- **`Ctrl+Alt+D` hides all windows instead of toggling desktop lyrics (Ubuntu):** Ubuntu's GNOME binds it to *Hide all normal windows*. Record another shortcut in the desktop app's Settings, or remove that binding with `gsettings set org.gnome.desktop.wm.keybindings show-desktop "['<Super>d']"`.
- **Only title and artist:** no source has synced lyrics for that track.
- **Extension errors:** `journalctl --user -b -o cat | grep lyrics-island`
- **Desktop app errors:** start `lyrics-island` from a terminal (Linux, or `/Applications/Lyrics\ Island.app/Contents/MacOS/lyrics-island` on macOS); errors go to the terminal. The Windows build has no console.

## Development

`tools/fake-player.js` is a fake MPRIS player for testing without a real app:

```sh
gjs -m tools/fake-player.js
```

After changing the extension's settings schema, recompile it:

```sh
glib-compile-schemas schemas/
```

| File | Purpose |
|---|---|
| `extension.js` | Wires player, lyrics and island together; line and karaoke timing |
| `island.js` | The island widget |
| `lyrics.js` | Lyrics lookup and parsing, player-name matching; no GNOME Shell imports, so it loads under plain `gjs -m` |
| `mpris.js` | MPRIS player discovery, players list and state |
| `prefs.js` | Preferences window |
| `schemas/` | Settings schema |
| `desktop/` | Rust desktop app; see [`desktop/README.md`](desktop/README.md) |

To publish a desktop release, bump `version` in `desktop/app/Cargo.toml` and push a matching tag (`git tag v0.1.0 && git push origin v0.1.0`); the `Desktop app` workflow builds every package above and attaches it to the GitHub release.

## License

Lyrics Island is free and open source under the [MIT License](LICENSE).
