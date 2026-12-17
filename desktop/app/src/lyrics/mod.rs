//! Synced lyrics: local .lrc files, then a disk cache, then online sources in Limusic's order, word-timed first.

mod parse;
mod text;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Line, Lyrics, Track};
use parse::{
    parse_kpoe, parse_limusic, parse_lrc, parse_ms_lines, parse_ttml, parse_unison, parse_yrc, ttml_duration,
    DUR_TOLERANCE_S,
};
use text::{clean_artist, clean_title, enc, first_artist, has_han, is_chinese, title_matches};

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
/// A source and whether it can ever return word timing.
type Provider = (fn(&Query) -> Found, bool);

type Found = Option<(Vec<Line>, &'static str)>;

struct Query<'a> {
    title: &'a str,
    artist: &'a str,
    first: &'a str,
    album: &'a str,
    dur: u64,
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    lyrics: Option<Lyrics>,
    fetched_at_unix_ms: u64,
}

/// Blocking lookup; None when nothing synced is found or `cancel` gets set.
pub fn fetch(track: &Track, lrc_dirs: &[PathBuf], cancel: &AtomicBool) -> Option<Lyrics> {
    let title = clean_title(&track.title);
    let artist = clean_artist(&track.artist);
    if let Some(lines) = local(track, &title, &artist, lrc_dirs) {
        return Some(Lyrics { lines, source: "Local file".into() });
    }
    let dur = (track.length_ms + 500) / 1000;
    let cancelled = || cancel.load(Ordering::Relaxed);
    if dur == 0 || cancelled() {
        return None;
    }

    // Album is part of the key: Better Lyrics matches on it, so a late-arriving album is a different query.
    let cache = dirs::cache_dir().map(|d| {
        // v7: older entries may hold lyrics for another recording, from before every source had to match the length.
        let key = format!("v7\n{artist}\n{title}\n{dur}\n{}", track.album);
        d.join("lyrics-island").join("desktop").join(format!("{:016x}.json", fnv1a(key.as_bytes())))
    });
    if let Some(hit) = cache.as_deref().and_then(read_cache) {
        return hit;
    }

    let q = Query { title: &title, artist: &artist, first: first_artist(&artist), album: &track.album, dur };
    // Line-only sources (false) are skipped once a line-synced fallback is in hand.
    let providers: [Provider; 12] = [
        (limusic, true),
        (unison, true),
        (lyricsplus, true),
        (lrc_red, true),
        (better, true),
        (boidu, true),
        (lrclib, true),
        (netease, true),
        (qq, false),
        (kugou, false),
        // Free community fallbacks, last: no uptime promise.
        (lastwave, true),
        (lrcmux, true),
    ];
    let mut found = walk(&providers, &q, cancelled)?;
    // The Better Lyrics browser extension fills the API cache when the song starts; give it time, then retry once.
    // Only when nothing at all was found: a line-synced fallback shows now rather than 8 s later.
    if found.is_none() {
        for _ in 0..BETTER_RETRY.as_millis() / 100 {
            if cancelled() {
                return None;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        found = better(&q).and_then(|hit| vet(&q, hit));
    }
    if cancelled() {
        return None;
    }

    let lyrics = found.map(|(lines, source)| Lyrics { lines, source: source.into() });
    if let Some(path) = cache {
        let entry = CacheEntry { lyrics, fetched_at_unix_ms: now_ms() };
        if let (Some(dir), Ok(json)) = (path.parent(), serde_json::to_vec(&entry)) {
            let _ = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&path, json));
        }
        return entry.lyrics;
    }
    lyrics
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

/// Some(lyrics) for a usable entry: positive ones forever, misses for an hour. Corrupt files count as absent.
fn read_cache(path: &Path) -> Option<Option<Lyrics>> {
    let e: CacheEntry = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    (e.lyrics.is_some() || now_ms().saturating_sub(e.fetched_at_unix_ms) < NEGATIVE_TTL_MS).then_some(e.lyrics)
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

/// First hit with word timing; else the first line-synced one. None when cancelled.
fn walk(providers: &[Provider], q: &Query, cancelled: impl Fn() -> bool) -> Option<Found> {
    let mut fallback = None;
    for &(provider, may_have_words) in providers {
        if cancelled() {
            return None;
        }
        if fallback.is_some() && !may_have_words {
            continue;
        }
        match provider(q).and_then(|hit| vet(q, hit)) {
            Some(hit) if hit.0.iter().any(|l| !l.words.is_empty()) => return Some(Some(hit)),
            hit => fallback = fallback.or(hit),
        }
    }
    Some(fallback)
}

/// Checks every source's answer the same way: Chinese credits dropped (`without_hanzi`), then it must fit the length.
fn vet(q: &Query, (lines, source): (Vec<Line>, &'static str)) -> Found {
    Some((fits(q.dur, without_hanzi(q, lines)?)?, source))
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
    let res = json(&format!("{LRCLIB}/api/search?track_name={}&artist_name={}", enc(q.title), enc(q.first)), &[])?;
    let synced: Value = res.as_array()?.iter().filter(|x| !str_of(&x["syncedLyrics"]).is_empty()).cloned().collect();
    let hits = picks(
        q,
        &synced,
        |x| str_of(&x["trackName"]),
        |x| str_of(&x["artistName"]).to_string(),
        |x| x["duration"].as_f64().unwrap_or(f64::NAN),
    );
    Some((parse_lrc(str_of(&hits.first()?["syncedLyrics"]))?, "LRCLIB"))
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
    fn word(_: &Query) -> Found {
        Some((lines(true), "w"))
    }
    fn unreachable(_: &Query) -> Found {
        panic!("line-only source asked although a fallback exists")
    }

    #[test]
    fn walk_prefers_words_then_first_lines() {
        let q = Query { title: "t", artist: "a", first: "a", album: "", dur: 1 };
        let source = |p: &[Provider]| walk(p, &q, || false).map(|f| f.map(|f| f.1));
        assert_eq!(source(&[(miss, true), (line_a, true), (line_b, true), (word, true), (unreachable, false)]), Some(Some("w")));
        assert_eq!(source(&[(line_a, true), (miss, true), (line_b, true), (unreachable, false)]), Some(Some("a")));
        assert_eq!(source(&[(miss, true), (line_b, false)]), Some(Some("b")));
        assert_eq!(source(&[(miss, true)]), Some(None));
        assert!(walk(&[(word, true)], &q, || true).is_none());
    }

    #[test]
    fn strict_length() {
        let q = Query { title: "t", artist: "a", first: "a", album: "", dur: 199 };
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
        let west = Query { title: "Time", artist: "Hans Zimmer", first: "Hans Zimmer", album: "", dur: 275 };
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
        let cn = Query { title: "晴天", artist: "周杰倫", first: "周杰倫", album: "", dur: 269 };
        assert_eq!(without_hanzi(&cn, vec![l("故事的小黄花")]).unwrap().len(), 1);
        // ...also under an English name: Chinese lines are then the song itself, not added credits.
        let en = Query { title: "Unbreakable Love", artist: "Eric Chou", first: "Eric Chou", album: "", dur: 260 };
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
    fn negative_cache_expires() {
        let dir = std::env::temp_dir().join(format!("lyrics-island-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("c.json");
        let write = |at: u64| {
            std::fs::write(&path, serde_json::to_vec(&CacheEntry { lyrics: None, fetched_at_unix_ms: at }).unwrap())
                .unwrap()
        };
        write(now_ms());
        assert_eq!(read_cache(&path), Some(None));
        write(now_ms() - NEGATIVE_TTL_MS - 1);
        assert_eq!(read_cache(&path), None);
        std::fs::write(&path, b"{not json").unwrap();
        assert_eq!(read_cache(&path), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
