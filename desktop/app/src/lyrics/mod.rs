//! Synced lyrics: local .lrc files, then a disk cache, then online sources in Limusic's order, word-timed first.

mod parse;
mod text;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Line, Lyrics, LyricsSet, Track};
use parse::{
    parse_kpoe, parse_limusic, parse_lrc, parse_ms_lines, parse_ttml, parse_unison, parse_yrc, ttml_duration,
    DUR_TOLERANCE_S,
};
use text::{
    clean_artist, clean_title, enc, first_artist, has_han, is_chinese, same_song, title_matches, without_feat,
};

const LIMUSIC: &str = "https://lyrics.limusic.app";
const UNISON: &str = "https://unison.betterlyrics.org/lyrics";
const LYRICSPLUS: &str = "https://lyricsplus.binimum.org/v2/lyrics/get";
const BETTER_API: &str = "https://api.betterlyrics.org";
const BOIDU: &str = "https://lyrics-api.boidu.dev/getLyrics";
const LRC_RED: &str = "https://lrc.red";
const KUGOU: &str = "https://lyrics.kugou.com";
const LRCLIB: &str = "https://lrclib.net";
const NETEASE: &str = "https://music.163.com";
const QQ: &str = "https://c.y.qq.com";
const LASTWAVE: &str = "https://clashgram.org/v1/lyrics";
const LRCMUX: &str = "https://api.lrcmux.dev/get";
const BETTER_RETRY: Duration = Duration::from_secs(8);
const NEGATIVE_TTL_MS: u64 = 3600 * 1000;
/// Lyrics without word timing are looked up again after a day: a source may have added word-timed ones since.
const LINE_ONLY_TTL_MS: u64 = 24 * 3600 * 1000;
type Provider = fn(&Query) -> Found;

type Found = Option<(Vec<Line>, &'static str)>;

struct Query<'a> {
    title: &'a str,
    artist: &'a str,
    first: &'a str,
    album: &'a str,
    dur: u64,
    /// LRCLIB's search answer, shared by the LRCLIB source and `reference`.
    lrclib: OnceLock<Option<Value>>,
    reference: OnceLock<Option<String>>,
}

impl<'a> Query<'a> {
    fn new(title: &'a str, artist: &'a str, album: &'a str, dur: u64) -> Self {
        let first = first_artist(artist);
        Self { title, artist, first, album, dur, lrclib: OnceLock::new(), reference: OnceLock::new() }
    }

    fn lrclib_results(&self) -> Option<&Value> {
        self.lrclib
            .get_or_init(|| {
                let title = enc(without_feat(self.title));
                json(&format!("{LRCLIB}/api/search?track_name={title}&artist_name={}", enc(self.first)), &[])
            })
            .as_ref()
    }

    /// LRCLIB's text for this song (title, first artist and length checked), synced or plain: what every other
    /// source's text is checked against.
    fn reference(&self) -> Option<&str> {
        self.reference
            .get_or_init(|| {
                let hits = picks(
                    self,
                    self.lrclib_results()?,
                    |x| str_of(&x["trackName"]),
                    |x| str_of(&x["artistName"]).to_string(),
                    |x| x["duration"].as_f64().unwrap_or(f64::NAN),
                );
                hits.into_iter()
                    .map(|x| [str_of(&x["plainLyrics"]), str_of(&x["syncedLyrics"])].into_iter().find(|t| !t.is_empty()))
                    .find_map(|t| t.map(str::to_string))
            })
            .as_deref()
    }
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    lyrics: Option<LyricsSet>,
    fetched_at_unix_ms: u64,
}

fn word_timed(lines: &[Line]) -> bool {
    lines.iter().any(|l| !l.words.is_empty())
}

/// Longest time between two line starts. Some uploads time only the first line of a long repeated part: one LRCLIB
/// "Go Tell It on the Mountain" holds a line from 2:25 to 4:05, which looks stuck; a fuller upload's longest is 13 s.
fn longest_gap(lines: &[Line]) -> u64 {
    lines.windows(2).map(|w| w[1].start_ms.saturating_sub(w[0].start_ms)).max().unwrap_or(0)
}

impl CacheEntry {
    /// A user's pick and word-timed lyrics keep forever, line-only ones a day, misses an hour.
    fn fresh(&self, now_ms: u64) -> bool {
        let ttl = match &self.lyrics {
            Some(set) if set.pinned || word_timed(&set.current().lines) => return true,
            Some(_) => LINE_ONLY_TTL_MS,
            None => NEGATIVE_TTL_MS,
        };
        now_ms.saturating_sub(self.fetched_at_unix_ms) < ttl
    }
}

/// Where a track's online lyrics are cached. Album is part of the key: Better Lyrics matches on it, so a
/// late-arriving album is a different query.
fn cache_path(track: &Track) -> Option<PathBuf> {
    let (title, artist) = (clean_title(&track.title), clean_artist(&track.artist));
    let dur = (track.length_ms + 500) / 1000;
    // v13: every source's lyrics and the user's pick. Before: one source's, and older entries may hold another
    // song's lyrics (text unchecked), a translation under each line, or video captions.
    let key = format!("v13\n{artist}\n{title}\n{dur}\n{}", track.album);
    let name = format!("{:016x}.json", fnv1a(key.as_bytes()));
    dirs::cache_dir().map(|d| d.join("lyrics-island").join("desktop").join(name))
}

/// Saves the user's pick from the source list (or its reset to the best match) so later plays of the song show it.
pub fn remember(track: &Track, set: &LyricsSet) {
    if set.current().source != LOCAL_FILE {
        store(cache_path(track).as_deref(), &Some(set.clone()));
    }
}

const LOCAL_FILE: &str = "Local file";

/// Blocking lookup. `deliver` gets every source's lyrics found so far (None: nothing synced) each time one more
/// arrives, the one to show first, then, when the shown ones have no word timing, possibly once more with
/// word-timed ones found by a retry. Delivers nothing once `cancel` gets set.
pub fn fetch(track: &Track, lrc_dirs: &[PathBuf], cancel: &AtomicBool, mut deliver: impl FnMut(Option<LyricsSet>)) {
    let title = clean_title(&track.title);
    let artist = clean_artist(&track.artist);
    if let Some(lines) = local(track, &title, &artist, lrc_dirs) {
        return deliver(Some(LyricsSet::one(Lyrics { lines, source: LOCAL_FILE.into() })));
    }
    let dur = (track.length_ms + 500) / 1000;
    let cancelled = || cancel.load(Ordering::Relaxed);
    if cancelled() {
        return;
    }
    if dur == 0 {
        return deliver(None);
    }

    let cache = cache_path(track);
    let cached = cache.as_deref().and_then(read_cache);
    if let Some(e) = cached.as_ref().filter(|e| e.fresh(now_ms())) {
        return deliver(e.lyrics.clone());
    }

    let q = Query::new(&title, &artist, &track.album, dur);
    // Listed by preference: it breaks ties between equally good answers.
    let providers: [Provider; 12] = [
        limusic,
        unison,
        lyricsplus,
        lrc_red,
        better,
        boidu,
        lrclib,
        netease,
        qq,
        kugou,
        // Free community fallbacks, last: no uptime promise.
        lastwave,
        lrcmux,
    ];
    // All sources are asked at once; each answer joins the list as it arrives, the first valid one is shown right
    // away and a better one replaces it on arrival.
    let mut last: Option<LyricsSet> = None;
    let Some(ranked) = walk(&providers, &q, cancelled, |set| {
        last = Some(set.clone());
        deliver(last.clone());
    }) else {
        return;
    };
    // Cached with the best one to show next time. A retry of line-only lyrics that finds nothing (offline, sources
    // down) keeps them for another day.
    let best = (!ranked.is_empty()).then_some(LyricsSet { all: ranked, shown: 0, pinned: false });
    let kept = best.or(cached.and_then(|e| e.lyrics));
    store(cache.as_deref(), &kept);
    if last.is_none() {
        last = kept;
        deliver(last.clone());
    }
    let had_words = last.as_ref().is_some_and(|s| word_timed(&s.current().lines));
    if had_words {
        return;
    }

    // Better Lyrics and Boidu fill their caches moments after a miss (the Better Lyrics browser extension, their
    // backend), so ask them once more: word-timed lyrics replace line-only ones, anything replaces none.
    for _ in 0..BETTER_RETRY.as_millis() / 100 {
        if cancelled() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let retry: [fn(&Query) -> Found; 2] = [better, boidu];
    let had_any = last.is_some();
    let upgrade = retry.iter().filter_map(|p| p(&q).and_then(|hit| vet(&q, hit))).find(|h| !had_any || word_timed(&h.0));
    if let Some((lines, source)) = upgrade.filter(|_| !cancelled()) {
        // First in the list: word timing (or anything, where there was nothing) ranks above every line-only answer.
        let mut all = vec![Arc::new(Lyrics { lines, source: source.into() })];
        all.extend(last.map(|s| s.all).unwrap_or_default().into_iter().filter(|l| l.source != source));
        let set = Some(LyricsSet { all, shown: 0, pinned: false });
        store(cache.as_deref(), &set);
        deliver(set);
    }
}

fn store(path: Option<&Path>, lyrics: &Option<LyricsSet>) {
    let Some(path) = path else { return };
    let entry = CacheEntry { lyrics: lyrics.clone(), fetched_at_unix_ms: now_ms() };
    if let (Some(dir), Ok(json)) = (path.parent(), serde_json::to_vec(&entry)) {
        let _ = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(path, json));
    }
}

/// HTTPS agent with the app's TLS and user agent; `timeout` bounds a whole request.
pub fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).build())
        .user_agent("lyrics-island-desktop/0.1")
        .timeout_global(Some(timeout))
        .build()
        .into()
}

/// Blocking GET through the shared agent; the body only for status 200.
pub fn http_get(url: &str, headers: &[(&str, &str)]) -> Option<Vec<u8>> {
    static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| agent(Duration::from_secs(15)));
    let mut req = AGENT.get(url);
    for &(k, v) in headers {
        req = req.header(k, v);
    }
    let mut resp = req.call().ok()?;
    if resp.status().as_u16() != 200 {
        return None;
    }
    resp.body_mut().read_to_vec().ok()
}

fn json(url: &str, headers: &[(&str, &str)]) -> Option<Value> {
    serde_json::from_slice(&http_get(url, headers)?).ok()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The cache entry at `path`, fresh or not; corrupt files count as absent.
fn read_cache(path: &Path) -> Option<CacheEntry> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Sibling .lrc of the playing file, then "<artist> - <title>.lrc" / "<title>.lrc" in the configured dirs.
fn local(track: &Track, title: &str, artist: &str, dirs: &[PathBuf]) -> Option<Vec<Line>> {
    let read = |p: &Path| {
        let bytes = std::fs::read(p).ok()?;
        parse_lrc(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}'))
    };
    if let Some(lines) = track.file_url.as_deref().and_then(file_url_path).and_then(|p| read(&p.with_extension("lrc"))) {
        return Some(lines);
    }
    if title.is_empty() {
        return None;
    }
    let mut names = vec![format!("{title}.lrc").to_lowercase()];
    if !artist.is_empty() {
        names.insert(0, format!("{artist} - {title}.lrc").to_lowercase());
    }
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        for name in &names {
            let hit = files.iter().find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase() == *name));
            if let Some(lines) = hit.and_then(|p| read(p)) {
                return Some(lines);
            }
        }
    }
    None
}

fn file_url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let (b, mut bytes, mut i) = (rest.as_bytes(), Vec::with_capacity(rest.len()), 0);
    while i < b.len() {
        let hex = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex.filter(|_| b[i] == b'%') {
            Some(v) => {
                bytes.push(v);
                i += 3;
            }
            None => {
                bytes.push(b[i]);
                i += 1;
            }
        }
    }
    let path = String::from_utf8(bytes).ok()?;
    // file:///C:/x -> C:/x; file://server/share -> //server/share (UNC).
    #[cfg(windows)]
    let path = match path.strip_prefix('/') {
        Some(p) if p.as_bytes().get(1) == Some(&b':') => p.to_string(),
        Some(_) => path,
        None => format!("//{path}"),
    };
    Some(PathBuf::from(path))
}

fn str_of(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// JSON value as a query parameter (ids come as strings or numbers).
fn param(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_owned)
}

fn names(v: &Value) -> String {
    v.as_array().into_iter().flatten().filter_map(|a| a["name"].as_str()).collect::<Vec<_>>().join(" ")
}

fn b64_text(s: &str) -> Option<String> {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    BASE64_STANDARD.decode(clean).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Entries within DUR_TOLERANCE_S that pass `ok`, closest length first.
fn ranked(list: &Value, dur: u64, secs: impl Fn(&Value) -> f64, ok: impl Fn(&Value) -> bool) -> Vec<&Value> {
    let diff = |x: &Value| (secs(x) - dur as f64).abs();
    let mut v: Vec<&Value> =
        list.as_array().into_iter().flatten().filter(|x| diff(x) <= DUR_TOLERANCE_S && ok(x)).collect();
    v.sort_by(|a, b| diff(a).total_cmp(&diff(b)));
    v
}

/// Candidates matching title, first artist and length.
fn picks<'a>(
    q: &Query,
    list: &'a Value,
    name: impl Fn(&Value) -> &str,
    singers: impl Fn(&Value) -> String,
    secs: impl Fn(&Value) -> f64,
) -> Vec<&'a Value> {
    ranked(list, q.dur, secs, |x| title_matches(name(x), q.title) && title_matches(&singers(x), q.first))
}

/// Lower is better: word timing, then (line-only) the most fully timed, then the more preferred source.
fn rank(lines: &[Line], source_index: usize) -> (bool, u64, usize) {
    let words = word_timed(lines);
    (!words, if words { 0 } else { longest_gap(lines) }, source_index)
}

/// A better answer worth swapping in on screen: word timing where there was none, or fuller line timing where the
/// shown lyrics have a stretch of 30 s or more with no line change (a stuck-looking line).
fn worth_swapping(shown: &[Line], better: &[Line]) -> bool {
    if word_timed(shown) {
        return false;
    }
    word_timed(better) || (longest_gap(shown) >= 30_000 && longest_gap(better) < longest_gap(shown))
}

/// Asks every provider at once. Each valid answer joins a list ranked best first (`rank`) and `on_update` gets the
/// list right away, showing the first answer and each later one worth swapping in (`worth_swapping`). Returns the
/// full ranked list once all have answered. None when cancelled.
fn walk(
    providers: &[Provider],
    q: &Query,
    cancelled: impl Fn() -> bool + Sync,
    mut on_update: impl FnMut(&LyricsSet),
) -> Option<Vec<Arc<Lyrics>>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for (i, &provider) in providers.iter().enumerate() {
            let (tx, cancelled) = (tx.clone(), &cancelled);
            scope.spawn(move || {
                if !cancelled() {
                    let _ = tx.send((i, provider(q).and_then(|hit| vet(q, hit))));
                }
            });
        }
        drop(tx);
        // (provider index, lyrics), best first; the provider index breaks ties.
        let mut ranked: Vec<(usize, Arc<Lyrics>)> = Vec::new();
        let mut shown: Option<Arc<Lyrics>> = None;
        for (i, hit) in rx {
            if cancelled() {
                return None;
            }
            let Some((lines, source)) = hit else { continue };
            let key = rank(&lines, i);
            let at = ranked.partition_point(|(j, l)| rank(&l.lines, *j) <= key);
            let hit = Arc::new(Lyrics { lines, source: source.into() });
            if shown.as_ref().is_none_or(|s| at == 0 && worth_swapping(&s.lines, &hit.lines)) {
                shown = Some(hit.clone());
            }
            ranked.insert(at, (i, hit));
            let all: Vec<_> = ranked.iter().map(|(_, l)| l.clone()).collect();
            let shown = all.iter().position(|l| shown.as_ref().is_some_and(|s| Arc::ptr_eq(l, s))).unwrap_or(0);
            on_update(&LyricsSet { all, shown, pinned: false });
        }
        // Sources that saw the cancel flag first sent nothing.
        (!cancelled()).then(|| ranked.into_iter().map(|(_, l)| l).collect())
    })
}

/// Checks every source's answer the same way: Chinese credits and translation lines dropped (LastWave relays
/// LRCLIB's translated uploads), it must fit the length, and
/// its text must be LRCLIB's song when LRCLIB has the song: mislabeled entries pass every metadata check (LastWave
/// served Metallica's "Welcome Home (Sanitarium)" as Elevation Rhythm's "WELCOME HOME", same title, same length).
fn vet(q: &Query, (lines, source): (Vec<Line>, &'static str)) -> Found {
    let lines = fits(q.dur, without_hanzi(q, lines)?)?;
    if captioned(&lines) {
        return None;
    }
    let lines = if translated(&lines) { untranslated(lines) } else { lines };
    if source != "LRCLIB" {
        if let Some(reference) = q.reference() {
            let text = lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n");
            if same_song(reference, &text) == Some(false) {
                return None;
            }
        }
    }
    Some((lines, source))
}

/// None when a source's reported length (if it reports one) is more than DUR_TOLERANCE_S off the track's.
fn same_length(q: &Query, theirs_ms: Option<u64>) -> Option<()> {
    match theirs_ms {
        Some(ms) if (ms as f64 / 1000.0 - q.dur as f64).abs() > DUR_TOLERANCE_S => None,
        _ => Some(()),
    }
}

/// None when any line or word is timed past the track's end plus DUR_TOLERANCE_S: a longer recording's lyrics.
/// Applies to every source, also the ones that report no length.
fn fits(dur: u64, lines: Vec<Line>) -> Option<Vec<Line>> {
    let limit = ((dur as f64 + DUR_TOLERANCE_S) * 1000.0) as u64;
    let past = |l: &Line| {
        l.start_ms > limit || l.end_ms.is_some_and(|e| e > limit) || l.words.iter().any(|w| w.end_ms > limit)
    };
    (!lines.iter().any(past)).then_some(lines)
}

/// For a song whose title, artist and album have no hanzi, drops Chinese lines: QQ / Netease / KuGou add the
/// artist's Chinese name and answer songs they lack with "此歌曲为没有填词的纯音乐，请您欣赏". Lyrics that are at least
/// a third Chinese stay whole: any Chinese song under an English or pinyin name, bilingual lyrics with a translation
/// line under each Chinese one included; added credits are only a few lines. None when nothing is left.
fn without_hanzi(q: &Query, lines: Vec<Line>) -> Option<Vec<Line>> {
    if [q.title, q.artist, q.album].iter().any(|s| has_han(s)) {
        return Some(lines);
    }
    let placeholder = |t: &str| t.contains("纯音乐") || t.contains("純音樂");
    let lines: Vec<Line> = lines.into_iter().filter(|l| !placeholder(&l.text)).collect();
    let sung = lines.iter().filter(|l| !l.text.trim().is_empty());
    let (chinese, total) = sung.fold((0, 0), |(c, t), l| (c + is_chinese(&l.text) as usize, t + 1));
    let kept: Vec<Line> =
        if chinese * 3 >= total { lines } else { lines.into_iter().filter(|l| !is_chinese(&l.text)).collect() };
    kept.iter().any(|l| !l.text.is_empty()).then_some(kept)
}

// shortcut: players expose no YouTube video id, so a placeholder id makes Limusic answer by name; pass the real id if one ever shows up.
fn limusic(q: &Query) -> Found {
    let url = format!(
        "{LIMUSIC}/v1/lyrics/00000000000?title={}&artist={}&duration={}",
        enc(q.title),
        enc(q.artist),
        q.dur
    );
    Some((parse_limusic(&json(&url, &[])?)?, "Limusic"))
}

fn unison(q: &Query) -> Found {
    let url = format!("{UNISON}?song={}&artist={}&duration={}", enc(q.title), enc(q.artist), q.dur);
    let data = &json(&url, &[])?["data"];
    if data["format"] == "ttml" {
        same_length(q, ttml_duration(str_of(&data["lyrics"])))?;
    }
    Some((parse_unison(data)?, "Unison"))
}

fn lyricsplus(q: &Query) -> Found {
    let mut url = format!("{LYRICSPLUS}?title={}&artist={}&duration={}", enc(q.title), enc(q.artist), q.dur);
    if !q.album.is_empty() {
        url += &format!("&album={}", enc(q.album));
    }
    Some((parse_kpoe(&json(&url, &[])?, q.dur)?, "LyricsPlus"))
}

fn lrc_red(q: &Query) -> Found {
    let res = json(&format!("{LRC_RED}/api/v1?track={}&artist={}", enc(q.title), enc(q.first)), &[])?;
    let prefix = format!("{LRC_RED}/");
    let hits = ranked(&res["results"], q.dur, |x| x["duration"].as_f64().unwrap_or(0.0), |x| {
        title_matches(str_of(&x["track_name"]), q.title) && str_of(&x["lyricsUrl"]).starts_with(&prefix)
    });
    let ttml = http_get(str_of(&hits.first()?["lyricsUrl"]), &[])?;
    let ttml = String::from_utf8_lossy(&ttml);
    same_length(q, ttml_duration(&ttml))?;
    Some((parse_ttml(&ttml)?, "lrc.red"))
}

/// Better Lyrics serves cached songs keyless; a miss is 401 -> None.
fn better(q: &Query) -> Found {
    let url = format!(
        "{BETTER_API}/getLyrics?s={}&a={}&al={}&d={}",
        enc(q.title),
        enc(q.artist),
        enc(q.album),
        q.dur
    );
    let res = json(&url, &[])?;
    let ttml = res["ttml"].as_str()?;
    same_length(q, ttml_duration(ttml))?;
    Some((parse_ttml(ttml)?, "Better Lyrics"))
}

/// Better Lyrics' backend (Limusic credits it as "boidu"), TTML: keyless for the queries it has cached, a miss is
/// 401 -> None. Its cache matches on the exact query; first artist without album hits most often.
fn boidu(q: &Query) -> Found {
    let res = json(&format!("{BOIDU}?s={}&a={}&d={}", enc(q.title), enc(q.first), q.dur), &[])?;
    let ttml = res["ttml"].as_str()?;
    same_length(q, ttml_duration(ttml))?;
    Some((parse_ttml(ttml)?, "Boidu"))
}

fn lrclib(q: &Query) -> Found {
    let res = q.lrclib_results()?;
    let synced: Value = res.as_array()?.iter().filter(|x| !str_of(&x["syncedLyrics"]).is_empty()).cloned().collect();
    let hits = picks(
        q,
        &synced,
        |x| str_of(&x["trackName"]),
        |x| str_of(&x["artistName"]).to_string(),
        |x| x["duration"].as_f64().unwrap_or(f64::NAN),
    );
    // Uploads without a translation first, of those the most fully timed (closer length on a tie); with only
    // translated ones, the first with its translation lines dropped.
    let parsed: Vec<Vec<Line>> =
        hits.iter().filter_map(|x| parse_lrc(str_of(&x["syncedLyrics"]))).filter(|l| !captioned(l)).collect();
    let best = parsed.iter().filter(|l| !translated(l)).min_by_key(|l| longest_gap(l)).cloned();
    let lines = best.or_else(|| parsed.into_iter().next().map(untranslated))?;
    Some((lines, "LRCLIB"))
}

/// Uploads with a translation under every line put both on one time stamp (several of LRCLIB's "AMAZING!" by
/// ELEVATION RHYTHM have Portuguese under each English line); the island would then alternate languages.
fn translated(lines: &[Line]) -> bool {
    lines.windows(2).filter(|w| w[0].start_ms == w[1].start_ms).count() * 4 >= lines.len()
}

/// Video captions uploaded as lyrics tag sounds in brackets, often mid-line: LRCLIB has "Ketika [bernyanyi]",
/// "hatiku [musik] sesat". Such answers are skipped.
fn captioned(lines: &[Line]) -> bool {
    let tag = |s: &str| s.find(']').is_some_and(|e| e > 0 && s[..e].chars().all(|c| c.is_alphabetic() || c == ' '));
    lines.iter().any(|l| l.text.split('[').skip(1).any(tag))
}

/// The first line of each time stamp: the sung one, the translation under it dropped.
fn untranslated(mut lines: Vec<Line>) -> Vec<Line> {
    lines.dedup_by_key(|l| l.start_ms);
    lines
}

fn lastwave(q: &Query) -> Found {
    let url = format!("{LASTWAVE}?title={}&artist={}&duration={}", enc(q.title), enc(q.first), q.dur);
    let res = json(&url, &[])?;
    same_length(q, res["durationMs"].as_u64())?;
    Some((parse_ms_lines(&res)?, "LastWave"))
}

/// lrc mux asks every public provider and returns its best match; line-level answers have no `words`.
fn lrcmux(q: &Query) -> Found {
    let url = format!("{LRCMUX}?title={}&artist={}&duration={}", enc(q.title), enc(q.first), q.dur);
    let res = json(&url, &[])?;
    same_length(q, res["track"]["duration"].as_f64().map(|s| (s * 1000.0).round() as u64))?;
    Some((parse_ms_lines(&res)?, "lrc mux"))
}

fn kugou(q: &Query) -> Found {
    let keyword = format!("{} - {}", q.first, q.title);
    let res = json(
        &format!("{KUGOU}/search?ver=1&man=yes&client=pc&keyword={}&duration={}", enc(&keyword), q.dur * 1000),
        &[],
    )?;
    let hits = ranked(&res["candidates"], q.dur, |x| x["duration"].as_f64().unwrap_or(0.0) / 1000.0, |x| {
        title_matches(str_of(&x["song"]), q.title)
    });
    let hit = hits.first()?;
    let url = format!(
        "{KUGOU}/download?ver=1&client=pc&fmt=lrc&charset=utf8&id={}&accesskey={}",
        enc(&param(&hit["id"])),
        enc(&param(&hit["accesskey"]))
    );
    Some((parse_lrc(&b64_text(json(&url, &[])?["content"].as_str()?)?)?, "KuGou"))
}

fn netease(q: &Query) -> Found {
    let s = format!("{} {}", q.first, q.title);
    let res = json(&format!("{NETEASE}/api/search/get?s={}&type=1&limit=10", enc(&s)), &[])?;
    let hits = picks(
        q,
        &res["result"]["songs"],
        |x| str_of(&x["name"]),
        |x| names(&x["artists"]),
        |x| x["duration"].as_f64().unwrap_or(f64::NAN) / 1000.0,
    );
    // Copyright-restricted entries come back with empty lyrics; try the next match.
    hits.iter().take(3).find_map(|hit| {
        let res = json(&format!("{NETEASE}/api/song/lyric/v1?id={}&lv=1&yv=1", param(&hit["id"])), &[])?;
        let lines = res["yrc"]["lyric"].as_str().and_then(parse_yrc).or_else(|| parse_lrc(res["lrc"]["lyric"].as_str()?))?;
        Some((lines, "Netease Cloud Music"))
    })
}

fn qq(q: &Query) -> Found {
    let headers = [("Referer", "https://y.qq.com/")];
    let w = format!("{} {}", q.first, q.title);
    let res = json(&format!("{QQ}/soso/fcgi-bin/client_search_cp?w={}&format=json&n=10&p=1&cr=1", enc(&w)), &headers)?;
    let hits = picks(
        q,
        &res["data"]["song"]["list"],
        |x| str_of(&x["songname"]),
        |x| names(&x["singer"]),
        |x| x["interval"].as_f64().unwrap_or(f64::NAN),
    );
    let url = format!(
        "{QQ}/lyric/fcgi-bin/fcg_query_lyric_new.fcg?songmid={}&format=json&nobase64=0",
        param(&hits.first()?["songmid"])
    );
    Some((parse_lrc(&b64_text(json(&url, &headers)?["lyric"].as_str()?)?)?, "QQ Music"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(words: bool) -> Vec<Line> {
        let words = if words { vec![crate::model::Word { start_ms: 0, end_ms: 1, text: "a".into() }] } else { Vec::new() };
        vec![Line { start_ms: 0, end_ms: None, text: "a".into(), words }]
    }
    fn miss(_: &Query) -> Found {
        None
    }
    fn line_a(_: &Query) -> Found {
        Some((lines(false), "a"))
    }
    fn line_b(_: &Query) -> Found {
        Some((lines(false), "b"))
    }
    fn sparse(_: &Query) -> Found {
        let at = |ms: u64| Line { start_ms: ms, end_ms: None, text: "a".into(), words: Vec::new() };
        Some((vec![at(0), at(1000)], "sparse"))
    }
    fn dense(_: &Query) -> Found {
        let at = |ms: u64| Line { start_ms: ms, end_ms: None, text: "a".into(), words: Vec::new() };
        Some(((0..=10).map(|i| at(i * 100)).collect(), "dense"))
    }
    fn word(_: &Query) -> Found {
        Some((lines(true), "w"))
    }
    fn slow_word(_: &Query) -> Found {
        std::thread::sleep(std::time::Duration::from_millis(300));
        Some((lines(true), "slow"))
    }

    #[test]
    fn walk_prefers_words_then_preferred_source() {
        let q = Query::new("t", "a", "", 1);
        q.lrclib.set(None).unwrap();
        let sources = |p: &[Provider]| {
            walk(p, &q, || false, |_| {}).map(|all| all.iter().map(|l| l.source.clone()).collect::<Vec<_>>())
        };
        assert_eq!(sources(&[miss, line_a, line_b, word]), Some(vec!["w".into(), "a".into(), "b".into()]));
        assert_eq!(sources(&[line_b, miss, line_a]), Some(vec!["b".into(), "a".into()]), "equals: earlier source first");
        // Line-only results: the most fully timed ranks over an earlier one with a long untimed stretch.
        assert_eq!(sources(&[sparse, dense]), Some(vec!["dense".into(), "sparse".into()]));
        assert_eq!(sources(&[dense, sparse]), Some(vec!["dense".into(), "sparse".into()]));
        assert_eq!(sources(&[miss]), Some(vec![]));
        assert!(walk(&[word], &q, || true, |_| {}).is_none());
    }

    #[test]
    fn walk_shows_the_first_answer_at_once_and_swaps_in_words() {
        let q = Query::new("t", "a", "", 1);
        q.lrclib.set(None).unwrap();
        // Every arrival updates the list; what is shown only changes for a better answer.
        let mut updates: Vec<(usize, String)> = Vec::new();
        let best = walk(&[slow_word, line_a, line_b], &q, || false, |s| {
            updates.push((s.all.len(), s.current().source.clone()))
        });
        assert_eq!(updates.len(), 3, "{updates:?}");
        let first = updates[0].1.clone();
        assert!(first == "a" || first == "b", "a quick line-only answer first: {updates:?}");
        assert_eq!(updates[1], (2, first), "an equal answer joins the list without replacing the shown one");
        assert_eq!(updates[2], (3, "slow".into()), "the word-timed one replaces it when it arrives");
        assert_eq!(best.unwrap()[0].source, "slow");
    }

    #[test]
    fn strict_length() {
        let q = Query::new("t", "a", "", 199);
        let at = |start_ms: u64, end_ms: Option<u64>| vec![Line { start_ms, end_ms, text: "a".into(), words: Vec::new() }];
        assert!(fits(199, at(201_000, Some(202_000))).is_some(), "within the tolerance");
        assert!(fits(199, at(203_000, None)).is_none(), "a line after the end belongs to a longer version");
        assert!(fits(199, at(190_000, Some(205_000))).is_none(), "a line end after the end");
        let word = vec![Line {
            start_ms: 190_000,
            end_ms: None,
            text: "a".into(),
            words: vec![crate::model::Word { start_ms: 190_000, end_ms: 206_721, text: "a".into() }],
        }];
        assert!(fits(199, word).is_none(), "a word end after the end");
        assert_eq!(same_length(&q, Some(201_573)), Some(()));
        assert_eq!(same_length(&q, Some(206_721)), None, "the 3:27 remix for a 3:19 track");
        assert_eq!(same_length(&q, None), Some(()), "no reported length: the timestamps decide");
    }

    #[test]
    fn drops_hanzi_only_for_songs_without_hanzi() {
        let l = |t: &str| Line { start_ms: 0, end_ms: None, text: t.into(), words: Vec::new() };
        let west = Query::new("Time", "Hans Zimmer", "", 275);
        // QQ's placeholder for songs it has no lyrics for: nothing left, so the next source / the title shows.
        assert!(without_hanzi(&west, vec![l("此歌曲为没有填词的纯音乐，请您欣赏")]).is_none());
        // The artist's Chinese name, added as a credit line to an English song, goes.
        let lines = ["Michael Bublé (麦可·布雷)", "It's beginning to look", "a lot like Christmas", "Everywhere you go", ""];
        let kept = without_hanzi(&west, lines.map(l).to_vec()).unwrap();
        assert_eq!(kept.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), &lines[1..]);
        // Japanese and Korean lines keep their kanji / hanja.
        assert_eq!(without_hanzi(&west, vec![l("夢ならばどれほどよかったでしょう")]).unwrap().len(), 1);
        assert_eq!(without_hanzi(&west, vec![l("사랑 愛")]).unwrap().len(), 1);
        // A Chinese song keeps everything.
        let cn = Query::new("晴天", "周杰倫", "", 269);
        assert_eq!(without_hanzi(&cn, vec![l("故事的小黄花")]).unwrap().len(), 1);
        // ...also under an English name: Chinese lines are then the song itself, not added credits.
        let en = Query::new("Unbreakable Love", "Eric Chou", "", 260);
        let song = vec![l("親愛的你躲在哪裡發呆"), l("有甚麼心事還無法釋懷"), l("Woo oh ah"), l("")];
        assert_eq!(without_hanzi(&en, song).unwrap().len(), 4);
        // Bilingual lyrics: a translation under each Chinese line.
        let both =
            vec![l("故事的小黄花"), l("The little yellow flower of the story"), l("从出生那年就飘着"), l("Drifting since birth")];
        assert_eq!(without_hanzi(&en, both).unwrap().len(), 4);
    }

    #[test]
    fn decodes_file_urls() {
        #[cfg(not(windows))]
        assert_eq!(file_url_path("file:///music/A%20B/%EC%95%84.flac"), Some(PathBuf::from("/music/A B/아.flac")));
        #[cfg(windows)]
        assert_eq!(file_url_path("file:///C:/Music/A%20B.flac"), Some(PathBuf::from("C:/Music/A B.flac")));
        assert_eq!(file_url_path("https://x/y"), None);
    }

    #[test]
    fn translation_lines_dropped() {
        // From LRCLIB 36931938 ("AMAZING!", ELEVATION RHYTHM): Portuguese under each English line, same stamp.
        let both = parse_lrc(
            "[00:07.04]I was headed for hell until He rescued me\n\
             [00:07.04]Eu estava indo para o inferno até que Ele me resgatou\n\
             [00:10.73]I was stuck in my shame, but now, I've been set free\n\
             [00:10.73]Eu estava preso na minha vergonha, mas agora fui libertado",
        )
        .unwrap();
        assert!(translated(&both));
        let (vetted, _) = vet(&Query::new("AMAZING!", "ELEVATION RHYTHM", "", 263), (both.clone(), "LRCLIB")).unwrap();
        assert_eq!(vetted.len(), 2, "every source's answer loses its translation lines");
        let sung: Vec<_> = untranslated(both).into_iter().map(|l| l.text).collect();
        assert_eq!(sung, ["I was headed for hell until He rescued me", "I was stuck in my shame, but now, I've been set free"]);
        // A repeated chorus on several stamps, and one shared stamp among many lines, are not translations.
        let chorus = parse_lrc("[00:01.00][00:09.00]Chorus\n[00:05.00]Verse\n[00:13.00]Bridge").unwrap();
        assert!(!translated(&chorus));
        let one_pair =
            parse_lrc("[00:01.00]a\n[00:01.00](b)\n[00:02.00]c\n[00:03.00]d\n[00:04.00]e\n[00:05.00]f\n[00:06.00]g").unwrap();
        assert!(!translated(&one_pair));
    }

    #[test]
    fn captions_skipped() {
        let caps = parse_lrc("[00:03.93][musik]\n[00:17.84]Ketika [bernyanyi]\n[00:19.64]hatiku [musik] sesat").unwrap();
        assert!(captioned(&caps));
        assert!(vet(&Query::new("x", "y", "", 60), (caps, "LRCLIB")).is_none());
        assert!(!captioned(&parse_lrc("[00:01.00]Arrays [0] and [1]\n[00:02.00]Plain line").unwrap()));
    }

    #[test]
    fn cache_freshness() {
        let now = now_ms();
        let entry = |words: Option<bool>, age: u64| CacheEntry {
            lyrics: words.map(|w| LyricsSet::one(Lyrics { lines: lines(w), source: "s".into() })),
            fetched_at_unix_ms: now - age,
        };
        assert!(entry(Some(true), 365 * LINE_ONLY_TTL_MS).fresh(now), "word-timed lyrics keep");
        let mut picked = entry(Some(false), 365 * LINE_ONLY_TTL_MS);
        picked.lyrics.as_mut().unwrap().pinned = true;
        assert!(picked.fresh(now), "a user's pick keeps, also line-only");
        assert!(entry(Some(false), LINE_ONLY_TTL_MS - 1).fresh(now));
        assert!(!entry(Some(false), LINE_ONLY_TTL_MS + 1).fresh(now), "line-only lyrics are retried after a day");
        assert!(entry(None, NEGATIVE_TTL_MS - 1).fresh(now));
        assert!(!entry(None, NEGATIVE_TTL_MS + 1).fresh(now), "misses are retried after an hour");

        let dir = std::env::temp_dir().join(format!("lyrics-island-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("c.json");
        std::fs::write(&path, serde_json::to_vec(&picked).unwrap()).unwrap();
        assert_eq!(read_cache(&path).unwrap().lyrics, picked.lyrics, "the pick survives a round trip");
        std::fs::write(&path, b"{not json").unwrap();
        assert!(read_cache(&path).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
