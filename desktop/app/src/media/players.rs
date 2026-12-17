//! The Players list: which apps and websites lyrics follow, and how a running player is matched to an entry.

#[cfg(any(target_os = "linux", windows, test))]
use std::collections::HashMap;

use crate::model::PlayerEntry;

pub struct Builtin {
    pub name: &'static str,
    /// Matched as substrings of the normalized bus name / app id or player identity.
    app: &'static [&'static str],
    /// Matched case-insensitively inside a browser player's window titles.
    site: &'static [&'static str],
}

impl Builtin {
    pub fn has_site(&self) -> bool {
        !self.site.is_empty()
    }
}

/// Default entries; this order is the default priority.
pub const BUILTINS: [Builtin; 6] = [
    Builtin { name: "YouTube Music", app: &["youtubemusic", "pear", "ytmdesktop", "ytmusic"], site: &["YouTube Music"] },
    Builtin { name: "SoundCloud", app: &["soundcloud"], site: &["SoundCloud"] },
    Builtin { name: "Spotify", app: &["spotify"], site: &["Spotify"] },
    Builtin { name: "Limusic", app: &["limusic"], site: &[] },
    Builtin { name: "BitChord", app: &["bitchord"], site: &[] },
    Builtin { name: "Apple Music", app: &["cider", "applemusic"], site: &["Apple Music"] },
];

const BROWSERS: [&str; 10] =
    ["chromium", "chrome", "firefox", "brave", "edge", "vivaldi", "opera", "zen", "librewolf", "epiphany"];

pub fn default_entries() -> Vec<PlayerEntry> {
    BUILTINS.iter().map(|b| PlayerEntry { name: b.name.into(), enabled: true }).collect()
}

pub fn builtin(name: &str) -> Option<&'static Builtin> {
    let n = normalize(name);
    BUILTINS.iter().find(|b| normalize(b.name) == n)
}

/// Lowercase without spaces, `_` and `-`.
pub fn normalize(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, ' ' | '_' | '-')).flat_map(char::to_lowercase).collect()
}

/// Bus name / app id without the MPRIS prefix and per-instance suffix, normalized.
fn normalize_id(id: &str) -> String {
    let s = id.strip_prefix("org.mpris.MediaPlayer2.").unwrap_or(id);
    normalize(s.find(".instance").map_or(s, |i| &s[..i]))
}

/// The browser token (e.g. "chrome") when the player is a web browser.
pub fn browser_token(id: &str, name: &str) -> Option<&'static str> {
    let hay = [normalize_id(id), normalize(name)];
    BROWSERS.into_iter().find(|b| hay.iter().any(|h| h.contains(b)))
}

/// A running player as the platform reports it. `titles` are its browser window titles, if known.
pub struct Seen<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub titles: &'a [String],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// The bus name / app id or identity contains this app token.
    App(String),
    /// A browser window title contains this site token.
    Site(String),
}

pub fn entry_match(entry: &PlayerEntry, p: &Seen) -> Option<Why> {
    let b = builtin(&entry.name);
    let custom = [normalize(&entry.name)];
    let app: Vec<&str> = match b {
        Some(b) => b.app.to_vec(),
        None => custom.iter().map(String::as_str).filter(|t| !t.is_empty()).collect(),
    };
    let hay = [normalize_id(p.id), normalize(p.name)];
    if let Some(t) = app.iter().find(|t| hay.iter().any(|h| h.contains(*t))) {
        return Some(Why::App((*t).to_owned()));
    }
    browser_token(p.id, p.name)?;
    let typed = [entry.name.trim()];
    let site: &[&str] = match b {
        Some(b) => b.site,
        None => &typed,
    };
    let titles: Vec<String> = p.titles.iter().map(|t| t.to_lowercase()).collect();
    site.iter()
        .filter(|s| !s.is_empty())
        .find(|s| titles.iter().any(|t| t.contains(&s.to_lowercase())))
        .map(|s| Why::Site((*s).to_owned()))
}

/// Remembers which entry a browser player matched, until another listed site is seen or it leaves the bus. The
/// site is only visible while its tab is the active one, so a playlist in a background tab keeps its match from
/// song to song. No reset on Stopped: browsers report it for an instant between songs. Titles are the browser's
/// window titles (Linux: EWMH, Windows: its top-level windows); macOS has none.
#[cfg(any(target_os = "linux", windows, test))]
#[derive(Default)]
pub struct StickySites {
    /// Player id -> normalized entry name.
    seen: HashMap<String, String>,
}

#[cfg(any(target_os = "linux", windows, test))]
impl StickySites {
    /// `rank`, but a browser player whose site can't be seen keeps the entry it last matched. Never seen (its tab
    /// stayed in the background): a track with an album is music from a site, so it gets the first enabled music
    /// site; plain videos (no album) stay unmatched.
    pub fn rank(&mut self, entries: &[PlayerEntry], p: &Seen, album: &str) -> Option<usize> {
        let fresh = rank(entries, p);
        if browser_token(p.id, p.name).is_none() {
            return fresh;
        }
        if let Some(i) = fresh {
            self.seen.insert(p.id.to_owned(), normalize(&entries[i].name));
            return Some(i);
        }
        if let Some(e) = self.seen.get(p.id) {
            return entries.iter().position(|x| x.enabled && normalize(&x.name) == *e);
        }
        if album.trim().is_empty() {
            return None;
        }
        entries.iter().position(|x| x.enabled && builtin(&x.name).is_some_and(|b| !b.site.is_empty()))
    }

    /// Forgets players that left the bus.
    pub fn retain(&mut self, live: impl Fn(&str) -> bool) {
        self.seen.retain(|id, _| live(id));
    }
}

/// Index of the first enabled entry matching `p`; lower wins. None = not followed (also when all are off).
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn rank(entries: &[PlayerEntry], p: &Seen) -> Option<usize> {
    entries.iter().position(|e| e.enabled && entry_match(e, p).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen<'a>(id: &'a str, name: &'a str, titles: &'a [String]) -> Seen<'a> {
        Seen { id, name, titles }
    }

    #[test]
    fn apps_match_by_alias_in_list_order() {
        let list = default_entries();
        let r = |id, name| rank(&list, &seen(id, name, &[]));
        assert_eq!(r("org.mpris.MediaPlayer2.youtube_music", "YouTube Music"), Some(0));
        assert_eq!(r("org.mpris.MediaPlayer2.pear_desktop", "Pear Desktop"), Some(0));
        assert_eq!(r("org.mpris.MediaPlayer2.soundcloud", "SoundCloud"), Some(1));
        assert_eq!(r("org.mpris.MediaPlayer2.spotify", "Spotify"), Some(2));
        assert_eq!(r("Spotify.exe", "Spotify"), Some(2));
        assert_eq!(r("org.mpris.MediaPlayer2.limusic", "Limusic"), Some(3));
        assert_eq!(r("org.mpris.MediaPlayer2.bitchord.instance42", "BitChord"), Some(4));
        assert_eq!(r("org.mpris.MediaPlayer2.cider", "Cider"), Some(5));
        assert_eq!(r("org.mpris.MediaPlayer2.vlc", "VLC media player"), None);

        let mut list = list;
        list[2].enabled = false;
        assert_eq!(rank(&list, &seen("org.mpris.MediaPlayer2.spotify", "Spotify", &[])), None, "switched off");
        list.iter_mut().for_each(|e| e.enabled = false);
        assert_eq!(rank(&list, &seen("org.mpris.MediaPlayer2.limusic", "Limusic", &[])), None, "all off follows nothing");
        assert_eq!(rank(&[], &seen("org.mpris.MediaPlayer2.limusic", "Limusic", &[])), None, "empty follows nothing");
    }

    #[test]
    fn browsers_match_by_window_title() {
        let list = default_entries();
        let chrome = "org.mpris.MediaPlayer2.chromium.instance12345";
        let yt = ["Never Gonna Give You Up - YouTube Music - Google Chrome".to_owned()];
        assert_eq!(entry_match(&list[0], &seen(chrome, "Google Chrome", &yt)), Some(Why::Site("YouTube Music".into())));
        assert_eq!(rank(&list, &seen(chrome, "Google Chrome", &yt)), Some(0));
        let sc = ["Discover on SoundCloud".to_owned(), "Inbox - Mozilla Firefox".to_owned()];
        assert_eq!(rank(&list, &seen("org.mpris.MediaPlayer2.firefox.instance_1_99", "Mozilla Firefox", &sc)), Some(1));
        let other = ["Some video - YouTube - Google Chrome".to_owned()];
        assert_eq!(rank(&list, &seen(chrome, "Google Chrome", &other)), None, "plain YouTube isn't YouTube Music");
        assert_eq!(rank(&list, &seen(chrome, "Google Chrome", &[])), None, "unknown site");
        // Titles only count for browsers.
        assert_eq!(rank(&list, &seen("org.mpris.MediaPlayer2.vlc", "VLC", &yt)), None);

        // Custom entries match apps by normalized name and sites by the name as typed.
        let custom = vec![PlayerEntry { name: "Deezer".into(), enabled: true }];
        let dz = ["Flowers - Deezer".to_owned()];
        assert_eq!(rank(&custom, &seen(chrome, "Chromium", &dz)), Some(0));
        assert_eq!(entry_match(&custom[0], &seen("org.mpris.MediaPlayer2.deezer", "Deezer", &[])), Some(Why::App("deezer".into())));
    }

    #[test]
    fn windows_browser_sessions_follow_sites() {
        // GSMTC app ids, with the browser's window titles; Chromium may not report the album.
        let list = default_entries();
        assert_eq!(rank(&list, &seen("Chrome", "Chrome", &[])), None, "a bare rank can't see the site");
        let edge = ["Shape of You | YouTube Music - Personal - Microsoft\u{200b} Edge".to_owned()];
        assert_eq!(StickySites::default().rank(&list, &seen("MSEdge", "MSEdge", &edge), ""), Some(0), "Edge window title");
        let sc = ["Discover on SoundCloud - Google Chrome".to_owned()];
        assert_eq!(StickySites::default().rank(&list, &seen("Chrome", "Chrome", &sc), ""), Some(1), "Chrome window title");
        let mut sticky = StickySites::default();
        assert_eq!(sticky.rank(&list, &seen("Chrome", "Chrome", &[]), "Divide"), Some(0), "Chrome playing music");
        assert_eq!(sticky.rank(&list, &seen("MSEdge", "MSEdge", &[]), "Divide"), Some(0), "Edge playing music");
        let mut fresh = StickySites::default();
        assert_eq!(fresh.rank(&list, &seen("Chrome", "Chrome", &[]), ""), None, "a video with no album stays unfollowed");
        assert_eq!(rank(&list, &seen("Spotify.exe", "Spotify", &[])), Some(2), "apps still match by id");
        assert_eq!(rank(&list, &seen("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "SpotifyAB.SpotifyMusic_zpdnekdrzrea0", &[])), Some(2));
        assert_eq!(rank(&list, &seen("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App", "AppleInc.AppleMusicWin_nzyj5cx40ttqa", &[])), Some(5));
    }

    #[test]
    fn site_match_sticks_until_the_player_leaves() {
        let list = default_entries();
        let chrome = "org.mpris.MediaPlayer2.chromium.instance7";
        let yt = ["Song A - YouTube Music - Google Chrome".to_owned()];
        let mail = ["Inbox - Gmail - Google Chrome".to_owned()];
        let mut sticky = StickySites::default();
        let mut r = |titles: &[String]| sticky.rank(&list, &seen(chrome, "Google Chrome", titles), "");
        assert_eq!(r(&[]), None, "never seen: unmatched");
        assert_eq!(r(&yt), Some(0), "matched by title");
        assert_eq!(r(&mail), Some(0), "tab switched away: still matched");
        assert_eq!(r(&[]), Some(0), "next song in a background tab: still matched");
        assert_eq!(r(&["Song B - SoundCloud - Google Chrome".to_owned()]), Some(1), "another site in view wins");

        let mut sticky = StickySites::default();
        sticky.rank(&list, &seen(chrome, "Google Chrome", &yt), "");
        sticky.retain(|_| false);
        assert_eq!(sticky.rank(&list, &seen(chrome, "Google Chrome", &[]), ""), None, "player left");

        // Tab never in front: music (has an album) goes to the first enabled site; a video (no album) doesn't.
        let mut sticky = StickySites::default();
        assert_eq!(sticky.rank(&list, &seen(chrome, "Google Chrome", &mail), "After Hours"), Some(0));
        assert_eq!(sticky.rank(&list, &seen(chrome, "Google Chrome", &mail), ""), None);
        let mut off = default_entries();
        off[0].enabled = false;
        assert_eq!(sticky.rank(&off, &seen(chrome, "Google Chrome", &mail), "After Hours"), Some(1), "next site");
    }
}
