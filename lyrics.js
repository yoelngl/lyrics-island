import Gio from 'gi://Gio';
import GdkPixbuf from 'gi://GdkPixbuf';
import GLib from 'gi://GLib';
import Soup from 'gi://Soup?version=3.0';

const LIMUSIC = 'https://lyrics.limusic.app';
const UNISON = 'https://unison.betterlyrics.org/lyrics';
const LYRICSPLUS = 'https://lyricsplus.binimum.org/v2/lyrics/get';
const BETTER_API = 'https://api.betterlyrics.org';
const LRC_RED = 'https://lrc.red';
const KUGOU = 'https://lyrics.kugou.com';
const LRCLIB = 'https://lrclib.net';
const NETEASE = 'https://music.163.com';
const QQ = 'https://c.y.qq.com';
const BETTER_RETRY_S = 8;
/** Max seconds between the track and a source's recording; lyrics timed later than the track's end by more fail too. */
export const DUR_TOLERANCE_S = 3;
const NEGATIVE_TTL_MS = 3600 * 1000;
/** Lookup order (Limusic's): a word-timed result wins, otherwise the first line-synced one. */
export const SOURCES = ['Limusic', 'Unison', 'LyricsPlus', 'lrc.red', 'Better Lyrics', 'LRCLIB',
    'Netease Cloud Music', 'QQ Music', 'KuGou'];
// Credit lines that sources (KuGou, QQ, Netease) put in the timed lyrics, e.g. "Lyrics by：…", "作曲：…".
const CREDIT = /^[^:：]{0,30}(lyrics|lyricist|written|writer|compos|music|arrang|produc|mix|master|record|engineer|vocal|guitar|bass|drum|keyboard|piano|string|publish|label|词|曲|编|制作|监制|混音|母带|和声|合声|吉他|贝斯|鼓|录音|出品|发行|企划|演唱|原唱)[^:：]{0,30}[:：]/i;

const md5 = s => GLib.compute_checksum_for_string(GLib.ChecksumType.MD5, s, -1);
const enc = encodeURIComponent;
const utf8 = bytes => new TextDecoder().decode(bytes.get_data() ?? new Uint8Array());

const NOISE = /\s*[([][^)\]]*\b(official(\s+music)?\s+video|official\s+audio|lyrics?|audio|video|mv|m\/v|visuali[sz]er|hd|4k|remaster(ed)?|live(\s+version)?)\b[^)\]]*[)\]]/gi;

function cleanTitle(title) {
    let t = title.replace(NOISE, '').replace(/\s*\|.*$/, '').trim();
    // If title has "Artist - Song", extract Song
    if (t.includes(' - ')) {
        const parts = t.split(/\s+-\s+/);
        if (parts.length === 2 && parts[1].length > 0)
            t = parts[1].trim();
    }
    return t;
}

function cleanArtist(artist) {
    return artist.replace(/\s*-\s*Topic$/i, '').trim();
}

function titleMatches(candidate, target) {
    if (!candidate || !target)
        return false;
    const norm = s => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
    const c = norm(candidate);
    const t = norm(target);
    if (!c || !t)
        return false;
    if (c === t || c.includes(t) || t.includes(c))
        return true;
    const wordsC = new Set(c.split(/\s+/));
    const wordsT = new Set(t.split(/\s+/));
    let matchCount = 0;
    for (const w of wordsT) {
        if (wordsC.has(w))
            matchCount++;
    }
    return matchCount >= Math.min(wordsC.size, wordsT.size) * 0.5;
}

const ENTITIES = {amp: '&', lt: '<', gt: '>', quot: '"', apos: "'"};
const decodeXml = s => s.replace(/&(?:#x([\da-f]+)|#(\d+)|(\w+));/gi, (_, hex, dec, name) => {
    const cp = hex ? parseInt(hex, 16) : dec ? parseInt(dec) : -1;
    return cp >= 0 ? (cp <= 0x10ffff ? String.fromCodePoint(cp) : '') : ENTITIES[name] ?? '';
});
const collapse = s => s.replace(/\s+/g, ' ').trim();
const str = x => typeof x === 'string' ? x : '';
const uint = x => Number.isInteger(x) && x >= 0 ? x : null;
const stampMs = (min, sec) => parseInt(min) * 60000 + Math.round(parseFloat(sec.replace(':', '.')) * 1000);

/** TTML clock values: "s.mmm", "m:s.mmm", "h:m:s.mmm", "12.3s"; ms or null. */
export function ttmlTime(v) {
    if (typeof v !== 'string')
        return null;
    let s = 0;
    for (const part of v.trim().replace(/s$/, '').split(':')) {
        const n = Number(part);
        if (!part.trim() || !Number.isFinite(n))
            return null;
        s = s * 60 + n;
    }
    return s >= 0 ? Math.round(s * 1000) : null;
}

/** Collapses whitespace across words like the line text; whitespace stays at the end of the word it follows. */
function normalize(raw) {
    const words = [];
    let started = false, space = false;
    for (const w of raw) {
        let text = '';
        for (const c of w.text) {
            if (!/\s/.test(c)) {
                text += c;
                started = true;
                space = false;
            } else if (started && !space) {
                text += ' ';
                space = true;
            }
        }
        if (!text.trim()) {
            if (words.length)
                words.at(-1).text += text;
            continue;
        }
        words.push({...w, text});
    }
    const last = words.at(-1);
    if (last?.text.endsWith(' '))
        last.text = last.text.slice(0, -1);
    return {text: words.map(w => w.text).join(''), words};
}

/** A line from a source that times it directly; with words, the text is theirs joined. */
function timedLine(t, end, text, words) {
    const n = words.length ? normalize(words) : {text: collapse(text), words};
    return {t, end: end > t ? end : undefined, text: n.text, words: n.words};
}

/**
 * Shared post-processing into [{t, end?, text, words: [{start, end, text}]}] or null: drops credit, note-only and
 * header lines, turns empty lines into the previous line's end, resolves open word ends.
 */
function finalize(out) {
    out = out.filter(l => !CREDIT.test(l.text));
    for (const l of out) {
        if (/^[♪♫♬♩\s]*$/.test(l.text)) {
            l.text = '';
            l.words = [];
        }
    }
    out.sort((a, b) => a.t - b.t);
    // Sources often open with a "Title - Artist" header line.
    const first = out.findIndex(l => l.text);
    if (first >= 0 && out[first].text.includes(' - '))
        out.splice(first, 1);
    const lines = [];
    let prevText = false;
    for (const l of out) {
        if (l.text) {
            lines.push(l);
            prevText = true;
            continue;
        }
        const p = lines.at(-1);
        if (p && prevText && p.end === undefined && l.t > p.t)
            p.end = l.t;
        prevText = false;
    }
    lines.forEach((l, i) => l.words.forEach((w, j) => {
        if (w.end === null)
            w.end = Math.max(w.start, l.words[j + 1]?.start ?? l.end ?? lines[i + 1]?.t ?? w.start);
    }));
    // Every line on one cue (Apple's untimed lyrics via LyricsPlus, some LRCs) is plain text, not synced.
    const flat = lines.length > 1 && lines.every(l => l.t === lines[0].t && !l.words.length);
    return lines.length && !flat ? lines : null;
}

/** Parses LRC text, including enhanced <mm:ss.xx> word tags; null when it has no timed line with text. */
export function parseLrc(lrc) {
    if (!lrc)
        return null;
    const out = [];
    for (const raw of lrc.split(/\r?\n/)) {
        const times = [];
        let bodyStart = 0;
        for (const m of raw.matchAll(/\[(\d+):(\d+(?:[.:]\d+)?)\]/g)) {
            times.push(stampMs(m[1], m[2]));
            bodyStart = m.index + m[0].length;
        }
        if (!times.length)
            continue;
        // Enhanced LRC: each <mm:ss.xx> starts a word; one after the final word ends the line.
        const parts = raw.slice(bodyStart).split(/<(\d+):(\d+(?:[.:]\d+)?)>/);
        const lead = parts[0];
        const tags = [];
        for (let i = 1; i < parts.length; i += 3)
            tags.push({start: stampMs(parts[i], parts[i + 1]), text: parts[i + 2]});
        const lineEnd = tags.length && !tags.at(-1).text.trim() ? tags.pop().start : null;

        let text = collapse(lead), words = [], base = null;
        if (tags.length) {
            const first = tags[0].start;
            // Word tags are absolute; shift them for repeated stamps relative to the nearest one.
            base = times.reduce((a, b) => Math.abs(b - first) < Math.abs(a - first) ? b : a);
            const rawWords = lead.trim() ? [{start: Math.min(base, first), end: first, text: lead}] : [];
            tags.forEach((w, k) => rawWords.push({start: w.start, end: tags[k + 1]?.start ?? lineEnd, text: w.text}));
            ({text, words} = normalize(rawWords));
        }
        for (const t of times) {
            const shift = ms => ms === null || base === null ? ms : Math.max(0, ms + t - base);
            const end = shift(lineEnd);
            out.push({
                t, end: end > t ? end : undefined, text,
                words: words.map(w => ({start: shift(w.start), end: shift(w.end), text: w.text})),
            });
        }
    }
    return finalize(out);
}

/** `name="value"` in a raw attribute string, name preceded by a non-word char. */
const attr = (raw, name) => raw.match(new RegExp(`(?:^|\\W)${name}=(["'])(.*?)\\1`))?.[2];

/** Parses TTML (lrc.red, Better Lyrics, Unison): `<p begin end>` lines with optional timed `<span>` words. */
export function parseTtml(ttml) {
    const out = [];
    for (const [, attrs, body] of str(ttml).matchAll(/<(?:[\w.-]+:)?p\b([^>]*)>([\s\S]*?)<\/(?:[\w.-]+:)?p>/g)) {
        const begin = ttmlTime(attr(attrs, 'begin'));
        if (begin === null)
            continue;
        const words = [];
        let lead = '', depth = 0, skipFrom = 0;
        for (const [, close, name, a, empty, text] of body.matchAll(/<(\/?)([^\s/>]+)([^>]*?)(\/?)>|([^<]+)/g)) {
            if (text !== undefined) {
                if (!skipFrom && words.length)
                    words.at(-1).text += decodeXml(text);
                else if (!skipFrom)
                    lead += decodeXml(text);
            } else if (close) {
                if (skipFrom === depth)
                    skipFrom = 0;
                depth--;
            } else if (!empty) {
                depth++;
                if (skipFrom)
                    continue;
                // Translation and romanization spans (and everything inside) are not sung.
                if (/x-translation|x-roman/.test(a))
                    skipFrom = depth;
                else if (/^(?:[\w.-]+:)?span$/.test(name) && ttmlTime(attr(a, 'begin')) !== null)
                    words.push({start: ttmlTime(attr(a, 'begin')), end: ttmlTime(attr(a, 'end')), text: ''});
            }
        }
        if (words.length)
            words[0].text = lead + words[0].text;
        out.push(timedLine(begin, ttmlTime(attr(attrs, 'end')), lead, words));
    }
    return finalize(out);
}

/** Length a TTML document declares on `<body dur>`, in ms; null when absent. */
export function ttmlDuration(ttml) {
    const body = str(ttml).match(/<(?:[\w.-]+:)?body\b([^>]*)>/);
    return body ? ttmlTime(attr(body[1], 'dur')) : null;
}

/**
 * Whether lyrics belong to a `dur`-second recording: the source's reported length (`theirsMs`, when known) is within
 * DUR_TOLERANCE_S, and no line or word is timed past the end plus that tolerance.
 */
export function fits(lines, dur, theirsMs = null) {
    if (theirsMs !== null && Math.abs(theirsMs / 1000 - dur) > DUR_TOLERANCE_S)
        return false;
    const limit = (dur + DUR_TOLERANCE_S) * 1000;
    for (const l of lines) {
        if (l.t > limit || (l.end ?? 0) > limit || l.words.some(w => (w.end ?? 0) > limit))
            return false;
    }
    return true;
}

/** Limusic: `lines: [{time_ms, end_time_ms, text, words: [{text, start_ms, end_ms}]}]`. */
export function parseLimusic(v) {
    if (!Array.isArray(v?.lines))
        return null;
    const out = [];
    for (const l of v.lines) {
        if (uint(l?.time_ms) === null)
            continue;
        const words = (Array.isArray(l.words) ? l.words : [])
            .filter(w => uint(w?.start_ms) !== null && typeof w.text === 'string')
            .map(w => ({start: w.start_ms, end: uint(w.end_ms), text: w.text}));
        out.push(timedLine(l.time_ms, uint(l.end_time_ms), str(l.text), words));
    }
    return finalize(out);
}

/**
 * LyricsPlus (KPOE JSON). Null when its song is more than DUR_TOLERANCE_S off `dur`: its search strays onto other
 * tracks (e.g. a QQ Music remix). QQ answers have no totalDuration, so the end of their last song part stands in.
 */
export function parseKpoe(v, dur) {
    const parts = Array.isArray(v?.metadata?.songParts) ? v.metadata.songParts : [];
    const partsEnd = parts.reduce((end, p) => typeof p?.time === 'number' && typeof p?.duration === 'number'
        ? Math.max(end ?? 0, p.time + p.duration) : end, null);
    const theirs = ttmlTime(v?.metadata?.totalDuration) ?? partsEnd;
    if ((theirs !== null && Math.abs(theirs / 1000 - dur) > DUR_TOLERANCE_S) || !Array.isArray(v?.lyrics))
        return null;
    const ms = (x, k) => typeof x?.[k] === 'number' ? Math.round(Math.max(0, x[k])) : null;
    const plus = (t, d) => d === null ? null : t + d;
    // "Line" answers carry a syllabus too, untimed per word.
    const wordTimed = v.type === 'Word';
    const out = [];
    for (const l of v.lyrics) {
        const t = ms(l, 'time');
        if (t === null)
            continue;
        const words = [];
        for (const s of wordTimed && Array.isArray(l.syllabus) ? l.syllabus : []) {
            const start = ms(s, 'time');
            if (start !== null)
                words.push({start, end: plus(start, ms(s, 'duration')), text: str(s.text)});
        }
        out.push(timedLine(t, plus(t, ms(l, 'duration')), str(l.text), words));
    }
    return finalize(out);
}

/** Unison's `data`: TTML or LRC by `format`; "plain" has no timing. */
export function parseUnison(data) {
    const text = str(data?.lyrics);
    return data?.format === 'ttml' ? parseTtml(text) : data?.format === 'lrc' ? parseLrc(text) : null;
}

/** Netease YRC: `[start,dur](wstart,wdur,0)word…` per line; its JSON credit lines are skipped. */
export function parseYrc(yrc) {
    const num = s => /^\s*\d+\s*$/.test(s) ? parseInt(s) : null;
    const out = [];
    for (const raw of str(yrc).split(/\r?\n/)) {
        const m = raw.match(/^\[([^\]]*)\](.*)$/);
        const comma = m?.[1].indexOf(',') ?? -1;
        const start = comma >= 0 ? num(m[1].slice(0, comma)) : null;
        if (start === null)
            continue;
        const dur = num(m[1].slice(comma + 1));
        // Text before the first tag is dropped; a literal "(" belongs to the current word.
        const parts = m[2].split(/\(\s*(\d+)\s*,\s*(\d+)\s*,\s*\d+\s*\)/);
        const words = [];
        for (let i = 1; i < parts.length; i += 3)
            words.push({start: +parts[i], end: +parts[i] + +parts[i + 1], text: parts[i + 2]});
        out.push(timedLine(start, dur === null ? null : start + dur, '', words));
    }
    return finalize(out);
}

/**
 * Resolves the first word-timed hit, else the first line-synced one, else null.
 * `providers`: [() => Promise<{lines, source} | null>, mayHaveWords]; line-only ones are skipped once a fallback exists.
 */
export async function walk(providers) {
    let fallback = null;
    for (const [provider, mayHaveWords] of providers) {
        if (fallback && !mayHaveWords)
            continue;
        const hit = await provider();
        if (hit?.lines.some(l => l.words.length))
            return hit;
        fallback ??= hit;
    }
    return fallback;
}

/**
 * Built-in players in default priority order. `apps` are matched in the normalized MPRIS bus name or Identity, `site`
 * (case-insensitive) in a browser player's window titles.
 */
export const BUILTIN_PLAYERS = [
    {name: 'YouTube Music', apps: ['youtubemusic', 'pear', 'ytmdesktop', 'ytmusic'], site: 'YouTube Music'},
    {name: 'SoundCloud', apps: ['soundcloud'], site: 'SoundCloud'},
    {name: 'Spotify', apps: ['spotify'], site: 'Spotify'},
    {name: 'Limusic', apps: ['limusic'], site: null},
    {name: 'BitChord', apps: ['bitchord'], site: null},
    {name: 'Apple Music', apps: ['cider', 'applemusic'], site: 'Apple Music'},
];
const BROWSERS = ['chromium', 'chrome', 'firefox', 'brave', 'edge', 'vivaldi', 'opera', 'zen', 'librewolf', 'epiphany'];
const normName = s => s.replace(/[\s_-]/g, '').toLowerCase();
const normBus = bus => normName(bus.replace(/^org\.mpris\.MediaPlayer2\./, '').replace(/\.instance[\d_]*$/, ''));

/** The built-in entry called `name` (case-insensitive), or null for a custom one. */
export const builtinPlayer = name => BUILTIN_PLAYERS.find(b => b.name.toLowerCase() === name.trim().toLowerCase()) ?? null;

/** The browser behind an MPRIS player (its token, e.g. 'firefox'), or null for an app. Identity wins: Brave's bus says chromium. */
export function browserOf(busName, identity = '') {
    for (const h of [normName(identity), normBus(busName)]) {
        const b = h && BROWSERS.find(t => h.includes(t));
        if (b)
            return b;
    }
    return null;
}

/**
 * Index of the first `[name, enabled]` entry matching the player (only enabled ones with `enabledOnly`), or -1.
 * Custom entries use their normalized name as app token and the name as typed as site text.
 * `titles` are a browser player's window titles; MPRIS carries no page URL, so a site is only known from them.
 */
function findEntry(entries, busName, identity, titles, enabledOnly) {
    const hay = [normBus(busName), normName(identity)].filter(Boolean);
    const lower = browserOf(busName, identity) ? titles.map(t => t.toLowerCase()) : [];
    return entries.findIndex(([name, enabled]) => {
        if (enabledOnly && !enabled)
            return false;
        const b = builtinPlayer(name);
        const apps = b ? b.apps : [normName(name)].filter(Boolean);
        const site = b ? b.site : name.trim() || null;
        return apps.some(a => hay.some(h => h.includes(a))) ||
            (site !== null && lower.some(t => t.includes(site.toLowerCase())));
    });
}

/** Whether any entry, switched on or off, covers the player (the preferences window offers to add the rest). */
export const playerCovered = (entries, busName, identity = '', titles = []) =>
    findEntry(entries, busName, identity, titles, false) >= 0;

/** Priority (lower wins): index of the first enabled entry matching the player; null when none does, incl. all off. */
export function playerRank(entries, busName, identity = '', titles = []) {
    const i = findEntry(entries, busName, identity, titles, true);
    return i < 0 ? null : i;
}

/**
 * Sticky site match for a browser player: window titles that matched an entry stay in force until another listed
 * site is seen or the player leaves the bus, so a playlist in a background tab keeps its lyrics from song to song.
 * `memo` is the last return value's memo (null at first); returns the titles to rank with and the memo to keep.
 */
export function stickyTitles(memo, entries, busName, identity, titles) {
    if (playerRank(entries, busName, identity, titles) !== null)
        return {titles, memo: {titles}};
    return memo ? {titles: memo.titles, memo} : {titles, memo: null};
}

/**
 * Rank for a browser player whose site was never seen (its tab stayed in the background): a track with an album is
 * music from a site, so it gets the first enabled built-in music site; plain videos (no album) stay unmatched (null).
 */
export function guessSiteRank(entries, album) {
    if (!album?.trim())
        return null;
    const i = entries.findIndex(([name, enabled]) => enabled && builtinPlayer(name)?.site);
    return i < 0 ? null : i;
}

/** Returns the two most different colors [[r, g, b], [r, g, b]] of the art at a file:// URI, or null. */
export function artColors(uri) {
    try {
        // shortcut: synchronous decode on the main loop, fine for small cached covers; go async if track changes hitch.
        const pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(GLib.filename_from_uri(uri)[0], 2, 2, false);
        const px = pb.get_pixels();
        const quad = [0, 1, 2, 3].map(i => {
            const o = (i >> 1) * pb.get_rowstride() + (i & 1) * pb.get_n_channels();
            return [px[o], px[o + 1], px[o + 2]];
        });
        const dist = (a, b) => a.reduce((s, v, i) => s + (v - b[i]) ** 2, 0);
        let best = [quad[0], quad[1]];
        for (const a of quad) {
            for (const b of quad) {
                if (dist(a, b) > dist(...best))
                    best = [a, b];
            }
        }
        return best;
    } catch {
        return null;
    }
}

export class LyricsProvider {
    constructor() {
        this._session = new Soup.Session({
            user_agent: 'lyrics-island/1 (GNOME Shell extension)',
            timeout: 15,
        });
        this._dir = GLib.build_filenamev([GLib.get_user_cache_dir(), 'lyrics-island']);
        this._artDir = GLib.build_filenamev([this._dir, 'art']);
        GLib.mkdir_with_parents(this._artDir, 0o755);
    }

    _request(url, cancellable, headers = {}) {
        return new Promise((resolve, reject) => {
            const msg = Soup.Message.new('GET', url);
            for (const [k, v] of Object.entries(headers))
                msg.get_request_headers().append(k, v);
            this._session.send_and_read_async(msg, GLib.PRIORITY_DEFAULT, cancellable, (s, res) => {
                try {
                    const bytes = s.send_and_read_finish(res);
                    resolve({status: msg.get_status(), bytes});
                } catch (e) {
                    reject(e);
                }
            });
        });
    }

    async _requestJson(url, cancellable, headers) {
        const {status, bytes} = await this._request(url, cancellable, headers);
        if (status !== 200)
            return null;
        return JSON.parse(new TextDecoder().decode(bytes.get_data() ?? new Uint8Array()));
    }

    _readFile(path, cancellable) {
        return new Promise(resolve => {
            Gio.File.new_for_path(path).load_contents_async(cancellable, (f, res) => {
                try {
                    const [, contents] = f.load_contents_finish(res);
                    resolve(new TextDecoder().decode(contents));
                } catch {
                    resolve(null);
                }
            });
        });
    }

    _writeFile(path, bytes, cancellable) {
        return new Promise((resolve, reject) => {
            Gio.File.new_for_path(path).replace_contents_bytes_async(bytes, null, false,
                Gio.FileCreateFlags.REPLACE_DESTINATION, cancellable, (f, res) => {
                    try {
                        f.replace_contents_finish(res);
                        resolve();
                    } catch (e) {
                        reject(e);
                    }
                });
        });
    }

    /**
     * Returns {synced: [{t, end?, text, words: [{start, end, text}]}] | null, source: string | null}.
     * Only cancellation rejects; a source failing counts as a miss, and "not found" is cached for an hour.
     */
    async fetch(track, cancellable) {
        const title = cleanTitle(track.title);
        const artist = cleanArtist(track.artist);
        const album = track.album ?? '';
        const dur = Math.round(track.length / 1000);
        if (dur <= 0)
            return {synced: null, source: null};
        // Album is part of the key: Better Lyrics matches on it, so a late-arriving album is a different query.
        // v5: older entries may hold lyrics for another recording, from before every source had to match the length.
        const cachePath = GLib.build_filenamev([this._dir, `${md5(`v5\n${artist}\n${title}\n${dur}\n${album}`)}.json`]);

        const cachedText = await this._readFile(cachePath, cancellable);
        if (cachedText && cachedText.trim().length > 0) {
            try {
                const c = JSON.parse(cachedText);
                if (c.v === 5 && (c.lines || Date.now() - c.fetchedAt < NEGATIVE_TTL_MS))
                    return {synced: c.lines, source: c.source ?? null};
            } catch {
                // Corrupt cache entry; refetch.
            }
        }

        const firstArtist = artist.split(/,|&|\s+feat\.?\s+|\s+ft\.?\s+/i)[0].trim();
        // A source being down (or answering garbage) must not block the next one; only cancellation propagates.
        const soft = p => p.catch(e => {
            if (cancellable?.is_cancelled())
                throw e;
            return null;
        });
        const json = (url, headers) => this._requestJson(url, cancellable, headers);
        // Every source must match the track's length: lyrics of another recording are worse than none.
        const hit = (lines, source, theirsMs = null) => lines && fits(lines, dur, theirsMs) ? {lines, source} : null;
        const b64 = s => new TextDecoder().decode(GLib.base64_decode(s.replace(/\s/g, '')));
        // Candidates within DUR_TOLERANCE_S that pass `ok`, closest length first.
        const ranked = (list, secs, ok) => (Array.isArray(list) ? list : [])
            .filter(x => Math.abs(secs(x) - dur) <= DUR_TOLERANCE_S && ok(x))
            .sort((a, b) => Math.abs(secs(a) - dur) - Math.abs(secs(b) - dur));
        const picks = (list, name, singers, secs) =>
            ranked(list, secs, x => titleMatches(name(x), title) && titleMatches(singers(x), firstArtist));
        const names = list => (list ?? []).map(a => a.name).join(' ');

        // shortcut: players expose no YouTube video id, so a placeholder id makes Limusic answer by name; pass the real id if one ever shows up.
        const limusic = async () => hit(parseLimusic(await json(
            `${LIMUSIC}/v1/lyrics/00000000000?title=${enc(title)}&artist=${enc(artist)}&duration=${dur}`)), 'Limusic');
        const unison = async () => {
            const data = (await json(`${UNISON}?song=${enc(title)}&artist=${enc(artist)}&duration=${dur}`))?.data;
            return hit(parseUnison(data), 'Unison', data?.format === 'ttml' ? ttmlDuration(data.lyrics) : null);
        };
        const lyricsplus = async () => hit(parseKpoe(await json(
            `${LYRICSPLUS}?title=${enc(title)}&artist=${enc(artist)}&duration=${dur}${album ? `&album=${enc(album)}` : ''}`),
        dur), 'LyricsPlus');
        const lrcRed = async () => {
            const res = await json(`${LRC_RED}/api/v1?track=${enc(title)}&artist=${enc(firstArtist)}`);
            const h = ranked(res?.results, x => x.duration ?? 0,
                x => titleMatches(x.track_name, title) && str(x.lyricsUrl).startsWith(`${LRC_RED}/`))[0];
            const r = h && await this._request(h.lyricsUrl, cancellable);
            const ttml = r?.status === 200 ? utf8(r.bytes) : null;
            return ttml && hit(parseTtml(ttml), 'lrc.red', ttmlDuration(ttml));
        };
        // Better Lyrics serves cached songs keyless; a miss is 401 -> null.
        const better = async () => {
            const ttml = (await json(`${BETTER_API}/getLyrics?s=${enc(title)}&a=${enc(artist)}&al=${enc(album)}&d=${dur}`))?.ttml;
            return hit(parseTtml(ttml), 'Better Lyrics', ttmlDuration(ttml));
        };
        const lrclib = async () => {
            const res = await json(`${LRCLIB}/api/search?track_name=${enc(title)}&artist_name=${enc(firstArtist)}`);
            const h = picks(Array.isArray(res) ? res.filter(x => x.syncedLyrics) : [],
                x => x.trackName, x => x.artistName, x => x.duration)[0];
            return hit(parseLrc(h?.syncedLyrics), 'LRCLIB');
        };
        const netease = async () => {
            const res = await json(`${NETEASE}/api/search/get?s=${enc(`${firstArtist} ${title}`)}&type=1&limit=10`);
            // Copyright-restricted entries come back with empty lyrics; try the next match.
            for (const h of picks(res?.result?.songs, x => x.name, x => names(x.artists), x => x.duration / 1000).slice(0, 3)) {
                const lyr = await soft(json(`${NETEASE}/api/song/lyric/v1?id=${h.id}&lv=1&yv=1`));
                const lines = parseYrc(lyr?.yrc?.lyric) ?? parseLrc(lyr?.lrc?.lyric);
                if (lines)
                    return hit(lines, 'Netease Cloud Music');
            }
            return null;
        };
        const qq = async () => {
            const headers = {Referer: 'https://y.qq.com/'};
            const res = await json(
                `${QQ}/soso/fcgi-bin/client_search_cp?w=${enc(`${firstArtist} ${title}`)}&format=json&n=10&p=1&cr=1`, headers);
            const h = picks(res?.data?.song?.list, x => x.songname, x => names(x.singer), x => x.interval)[0];
            const lyric = h && (await json(
                `${QQ}/lyric/fcgi-bin/fcg_query_lyric_new.fcg?songmid=${h.songmid}&format=json&nobase64=0`, headers))?.lyric;
            return hit(lyric && parseLrc(b64(lyric)), 'QQ Music');
        };
        const kugou = async () => {
            const res = await json(
                `${KUGOU}/search?ver=1&man=yes&client=pc&keyword=${enc(`${firstArtist} - ${title}`)}&duration=${dur * 1000}`);
            const h = ranked(res?.candidates, x => (x.duration ?? 0) / 1000, x => titleMatches(x.song, title))[0];
            const content = h && (await json(
                `${KUGOU}/download?ver=1&client=pc&fmt=lrc&charset=utf8&id=${enc(h.id)}&accesskey=${enc(h.accesskey)}`))?.content;
            return hit(content && parseLrc(b64(content)), 'KuGou');
        };

        // Same order as SOURCES; QQ and KuGou never have word timing.
        const providers = [[limusic, true], [unison, true], [lyricsplus, true], [lrcRed, true], [better, true],
            [lrclib, true], [netease, true], [qq, false], [kugou, false]];
        let found = await walk(providers.map(([f, words]) => [() => soft(f()), words]));

        // The Better Lyrics browser extension fills the API cache when the song starts; give it time, then retry once.
        // Only when nothing at all was found: a line-synced fallback shows now rather than 8 s later.
        if (!found) {
            // Cancelling (new track or disable()) must remove the timeout, not leave it pending.
            cancellable?.set_error_if_cancelled();
            await new Promise((resolve, reject) => {
                let cid = 0;
                const id = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, BETTER_RETRY_S, () => {
                    if (cid)
                        cancellable.disconnect(cid);
                    resolve();
                    return GLib.SOURCE_REMOVE;
                });
                // g_cancellable_connect; disconnecting from inside this handler would deadlock.
                cid = cancellable?.connect(() => {
                    GLib.source_remove(id);
                    reject(new GLib.Error(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED, 'Operation was cancelled'));
                }) ?? 0;
            });
            found = await soft(better());
        }

        const entry = {v: 5, lines: found?.lines ?? null, source: found?.source ?? null, fetchedAt: Date.now()};
        this._writeFile(cachePath, new GLib.Bytes(new TextEncoder().encode(JSON.stringify(entry))), null)
            .catch(e => console.warn(`[lyrics-island] cache write: ${e.message}`));
        return {synced: entry.lines, source: entry.source};
    }

    /** Downloads album art to the cache and returns a file:// URI, or null. */
    async fetchArt(url, cancellable) {
        if (!url)
            return null;
        if (url.startsWith('file://'))
            return url;
        const file = Gio.File.new_for_path(GLib.build_filenamev([this._artDir, md5(url)]));
        if (file.query_exists(null))
            return file.get_uri();
        const {status, bytes} = await this._request(url, cancellable);
        if (status !== 200)
            return null;
        await this._writeFile(file.get_path(), bytes, cancellable);
        return file.get_uri();
    }

    destroy() {
        this._session.abort();
        this._session = null;
    }
}
