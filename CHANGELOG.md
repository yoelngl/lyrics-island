# Changelog

Changes to the Lyrics Island desktop app. Each release on GitHub uses its section below as the release notes; releases up to 0.2.1 are described on the [releases page](https://github.com/yoelngl/lyrics-island/releases).

## [0.4.6] - 2026-12-20

- Pick the lyrics you trust: click **Lyrics · *source*** at the bottom of the expanded island to see every library that has lyrics for the song, each marked word-by-word ("words") or line-by-line ("lines"). Your pick shows right away and on every later play of the song; **Best match** goes back to the automatic choice.
- A line stays up through long held notes instead of briefly flashing the song title.
- Lyrics that carry a translation under every line are cleaned up whichever library they come from.
- Video captions uploaded as lyrics (with tags like "[music]") are skipped.
- The right-click menu's rounded corners now line up with the rows inside it.
- Saved lyrics are looked up once more after updating.

## [0.4.5] - 2026-12-18

- When an update is found, you also get a system notification, so you see it even if the update window is behind other windows. Click it to open the update window.
- Lyrics appear faster: all lyrics libraries are asked at the same time, and the first good answer shows right away.
- If word-by-word lyrics turn up a few seconds later, they take over from line-by-line lyrics.
- Fewer wrong lyrics: lyrics from a different song with the same name and length (like a Metallica song showing up for a worship song) are now caught and skipped.
- Lyrics where every line also carries its translation on the same timing are skipped or cleaned up, so you no longer see doubled lines.
- Songs with "(feat. …)" in the title find their lyrics again, and lyrics no longer get stuck on one line for a long time.

## [0.4.4] - 2026-12-17

- More songs get word-by-word lyrics: a new free lyrics library, Boidu (the one behind Better Lyrics), is now asked too.

## [0.4.3] - 2026-12-17

- Fewer wrong lyrics: lyrics are only shown when they match the length of the song that is playing, so a remix or live version no longer shows up for the original.
- Lyrics saved under the old, looser check are looked up again.

## [0.4.2] - 2026-12-16

- On Mac, play, pause, next and previous work again, and so does jumping to another part of the song.
- On Mac, you can click things right next to the lyrics; the lyrics no longer get in the way.
- The playback buttons under the lyrics go away as soon as you move the mouse off them.
- Chinese songs listed under an English name (like Eric Chou's "Unbreakable Love") show their lyrics again, also when the lyrics come with a translation.
- The update window now has "What's new": click it to see what changed, like this list.

Thanks to [@felixcary](https://github.com/felixcary) for these fixes ([#1](https://github.com/yoelngl/lyrics-island/pull/1)).

## [0.4.1] - 2026-12-16

### Placement
- The island stays clear of the taskbar on Windows and of the menu bar and Dock on macOS, like it already did of panels on Linux. An island saved under one of them moves up into view.
- **Reset placement** puts the island back at the top centre of the main screen: from the right-click menu or the new `Ctrl+Alt+R` shortcut (change it in Settings).

### Updates
- The **Update available** popup now opens each time you start the app, and when you open it again while it runs (Start menu or taskbar search, app menu, Spotlight, the Dock), not only once per version.
- **Download update** in Settings → About downloads and installs right there, without the popup: the row shows the progress and a progress bar, and the button cancels while it downloads.

### Right-click menu
- Rows light up under the pointer, and have softly rounded corners instead of pill ends.

## [0.4.0] - 2026-12-15

### Updates
- A new release opens an **Update available** popup (once per version; reopen it from the tray or Settings → About). **Update now** downloads the right file from GitHub with a live progress bar and installs it: Linux packages through a password prompt, the AppImage or a home-folder install in place, then the app restarts; Windows runs Setup; macOS opens the disk image.
- Windows no longer updates silently in the background; it uses the same popup.
- A failed update check (offline at login, GitHub busy) tries again after 15 minutes instead of a day.

### Lyrics pill
- Pointing at the pill shows previous, play/pause and next bubbles below it (above it when the pill sits low on the screen), lined up with the pill's side. They wear the pill's glass and hide while the card is open.
- Between lyrics, and for songs without lyrics, the pill shows the song title with the artist in a smaller gray row under it, also on a one-row pill.

### App
- New app icon: a glass tile with an island, a sunset and a music note, in the app menu, tray, Dock, Start menu and installers.
- Fixed: launch at login could stay on but start nothing after the app moved (for example switching from `install.sh` to the `.deb`); the login entry now follows the app.

## [0.3.0] - 2026-12-14

### Lyrics pill
- Drag the pill's bottom edge to switch between 1 row (current line) and 2 rows (current and next line).
- Long lines wrap onto a second row instead of being cut off.
- The pill grows away from the screen edge it sits near: to the right in the left third, to the left in the right third, both ways in the middle. Text follows the same side; the song title is always centred.
- With 2 rows, the title or the last line of a song sits in the vertical middle.
- Keeps 10px from screen edges, also after **Reset positions**, and stays clear of panels and docks. On multi-monitor setups it picks the screen it is closest to.

### Expanded card
- Stays open while a screenshot is taken or the GNOME overview is open (Linux).
- A pointing-hand cursor over clickable controls replaces the hover highlights.
- Fixed: clicking or dragging the progress bar, or clicking a lyric line, could briefly jump back to the old position (Linux).

### Lyrics
- New fallback sources: LastWave and lrc mux.
- QQ Music's Chinese "no lyrics" placeholder is no longer shown for songs that aren't Chinese; the next source is tried instead.

### App
- Follows the system light/dark theme, switching live (Linux).
- Settings has an **About** section with the version and credits, and a **Download update** button when a newer release exists.

### Windows
- Fixed a crash at startup.
- Music playing in browsers is followed by the window title.
- Releases ship only the Setup installer (`…-windows-x86_64-setup.exe`); the portable `.exe` is no longer published.
