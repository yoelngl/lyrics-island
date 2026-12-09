//! The Players list: which apps and websites lyrics follow, and how a running player is matched to an entry.
//! Must stay in step with the GNOME extension's copy in mpris.js.

#[cfg(any(target_os = "linux", test))]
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

/// Remembers which entry a browser player matched, for as long as it plays the same track. The site is only
/// visible while its tab is the active one, so a song keeps its match after the user switches tabs. Only Linux
/// sees browser titles.
#[cfg(any(target_os = "linux", test))]
#[derive(Default)]
pub struct StickySites {
    /// Player id -> (track title, artist, normalized entry name).
    seen: HashMap<String, (String, String, String)>,
}

#[cfg(any(target_os = "linux", test))]
impl StickySites {
    /// `rank`, but a browser player whose site can't be seen keeps the entry it matched for its current track.
    pub fn rank(&mut self, entries: &[PlayerEntry], p: &Seen, title: &str, artist: &str) -> Option<usize> {
        let fresh = rank(entries, p);
        if browser_token(p.id, p.name).is_none() {
            return fresh;
        }
        if let Some(i) = fresh {
            self.seen.insert(p.id.to_owned(), (title.to_owned(), artist.to_owned(), normalize(&entries[i].name)));
            return Some(i);
        }
        match self.seen.get(p.id) {
            Some((t, a, e)) if t == title && a == artist => {
                entries.iter().position(|x| x.enabled && normalize(&x.name) == *e)
            }
            _ => {
                self.seen.remove(p.id);
                None
            }
        }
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
    fn site_match_sticks_while_the_track_stays() {
        let list = default_entries();
        let chrome = "org.mpris.MediaPlayer2.chromium.instance7";
        let yt = ["Song A - YouTube Music - Google Chrome".to_owned()];
        let mail = ["Inbox - Gmail - Google Chrome".to_owned()];
        let mut sticky = StickySites::default();
        let mut r = |titles: &[String], title| sticky.rank(&list, &seen(chrome, "Google Chrome", titles), title, "Artist");
        assert_eq!(r(&yt, "Song A"), Some(0), "matched by title");
        assert_eq!(r(&mail, "Song A"), Some(0), "tab switched away, same track: still matched");
        assert_eq!(r(&[], "Song A"), Some(0));
        assert_eq!(r(&mail, "Song B"), None, "new track without the site in view: unmatched");
        assert_eq!(r(&mail, "Song A"), None, "forgotten once the track changed");

        let mut sticky = StickySites::default();
        sticky.rank(&list, &seen(chrome, "Google Chrome", &yt), "Song A", "Artist");
        sticky.retain(|_| false);
        assert_eq!(sticky.rank(&list, &seen(chrome, "Google Chrome", &[]), "Song A", "Artist"), None, "player left");
    }
}
