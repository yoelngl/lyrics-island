# Lyrics Island

GNOME Shell extension: a Dynamic Island-style pill in the top bar that shows time-synced lyrics for whatever is playing.

- Shows lyrics for the apps and websites switched on in its Players list: YouTube Music ([Pear Desktop](https://github.com/pear-devs/pear-desktop) and the website), SoundCloud, Spotify, Limusic, BitChord and Apple Music, plus any app you add. Higher in the list wins when several play.
- Lyrics are looked up in Limusic's order: Limusic, Unison, LyricsPlus, `lrc.red`, Better Lyrics, LRCLIB, Netease Cloud Music, QQ Music, KuGou. The first result with word timing wins; otherwise the first line-synced one is used. QQ Music and KuGou are asked only while nothing is found. Plain, untimed lyrics are ignored.
- Word-timed lyrics get a karaoke highlight: the sung part of the current line is drawn in full colour, the rest dimmed.
- When a track has no synced lyrics, the island shows its title and artist instead.
- Play/pause, next and previous controls on the island.
- Light, dark or system-following colour theme.

Tested on GNOME Shell 46 (X11). `metadata.json` also declares 45 and 47.

## Install

1. Clone into the extensions folder. The folder name must be the extension's uuid:

   ```sh
   git clone git@github.com:yoelngl/lyrics-island.git \
     ~/.local/share/gnome-shell/extensions/lyrics-island@b-log
   ```

2. Restart GNOME Shell so it finds the new extension.
   - X11: press `Alt+F2`, type `r`, press Enter.
   - Wayland: log out and back in.

3. Enable it:

   ```sh
   gnome-extensions enable lyrics-island@b-log
   ```

Once enabled it starts with every login.

## Using it

Start playback in a media player. The island appears in the top bar and follows the current line of the song.

## Settings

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

Apps are matched by MPRIS bus name or app name, ignoring case, spaces, `-` and `_`. A custom entry matches an app containing its name, or a browser window whose title contains it as typed.

Browsers (Chrome, Chromium, Firefox, Brave, Edge, Vivaldi, Opera, Zen, LibreWolf, Epiphany) don't tell MPRIS which site is playing, so the extension reads the titles of that browser's windows every 2 seconds. Once a window title has shown the site, the match holds until the track changes, so switching tabs keeps the lyrics. A new track playing in a background tab is followed once its tab has been in front.

Built-in entries can be switched off but not removed. In the preferences window, add your own app by name; players that are open but not in the list are offered with a Follow button.

## Troubleshooting

- **No island:** check that the player exposes MPRIS (`busctl --user list | grep org.mpris.MediaPlayer2`) and that it is in the players list.
- **Lyrics early or late:** adjust the lyric offset.
- **Only title and artist:** no source has synced lyrics for that track.
- **Errors:** `journalctl --user -b -o cat | grep lyrics-island`

## Desktop app

[`desktop/`](desktop/README.md) holds a standalone port for Windows, macOS and Linux that runs without GNOME Shell. It includes the floating island (with light, dark and system themes, configurable compact width and font size, and interactive seeking via the progress bar, lyric lines or keyboard), a large desktop-lyrics overlay, word-by-word karaoke highlight, local `.lrc` folders, an in-app settings window with live `config.json` reload, player switching, launch at login, tray controls and global hotkeys. On Linux it uses event-driven MPRIS, supports Wayland (XWayland by default, native `wl_shm` fallback via `LYRICS_ISLAND_BACKEND=wayland`, and `org.freedesktop.portal.GlobalShortcuts`), and ships with `./install.sh` plus `.deb` and `.tar.gz` packages from the `Desktop app` GitHub workflow alongside the Windows `.exe` and macOS `.app.zip` builds.

## Development

`tools/fake-player.js` is a fake MPRIS player for testing without a real app:

```sh
gjs -m tools/fake-player.js
```

After changing the settings schema, recompile it:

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
