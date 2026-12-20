//! The island: compact pill with the current line, expanding into an interactive now-playing card.

use std::ops::Range;
use std::time::{Duration, Instant};

use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, PathBuilder, Pattern,
    Pixmap, Point, Shader, SpreadMode, Stroke, Transform,
};

use super::text::{style, Label, Rgba, Style, Text};
use super::{ease_in_out_quad, ease_out_quart, ease_out_quad, ease_out_spring, rrect, Anim};
use crate::model::{Command, LyricsSet};

pub const PILL_H: f32 = 34.0;
pub const PILL_MIN_W: f32 = 184.0;
pub const EXPANDED_W: f32 = 416.0;
pub const EXPANDED_H: f32 = 286.0;

const COMPACT_PAD_L: f32 = 14.0;
const COMPACT_PAD_R: f32 = 16.0;
const COMPACT_GAP: f32 = 10.0;
const BARS_W: f32 = 18.0;
const CARD_PAD_X: f32 = 24.0;

const BUTTONS: [(f32, Command); 3] = [
    (EXPANDED_W / 2.0 - 64.0, Command::Previous),
    (EXPANDED_W / 2.0, Command::PlayPause),
    (EXPANDED_W / 2.0 + 64.0, Command::Next),
];
const BUTTON_Y: f32 = 230.0;
const BUTTON_R: f32 = 18.0;
/// 44px diameter hit target around each transport button, leaving 20px clear gap between neighbors.
const BUTTON_HIT_R: f32 = 22.0;
const CREDIT_Y: f32 = 258.0;
const DEFAULT_TRACK_X: (f32, f32) = (62.0, EXPANDED_W - 62.0);

/// Right-click menu entries, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Hide,
    Lock,
    ClickThrough,
    Karaoke,
    ResetPlacement,
    Settings,
    Quit,
}
pub const MENU: [(MenuItem, &str); 7] = [
    (MenuItem::Hide, "Hide lyrics"),
    (MenuItem::Lock, "Lock position"),
    (MenuItem::ClickThrough, "Click-through"),
    (MenuItem::Karaoke, "Karaoke highlight"),
    (MenuItem::ResetPlacement, "Reset placement"),
    (MenuItem::Settings, "Settings\u{2026}"),
    (MenuItem::Quit, "Quit"),
];
const MENU_W: f32 = 232.0;
const MENU_PAD: f32 = 8.0;
const MENU_ROW_H: f32 = 34.0;
/// Menu rows are rounded rectangles, not pills; the panel's corner stays concentric with them across MENU_PAD.
const MENU_ROW_R: f32 = 8.0;
const MENU_H: f32 = MENU_PAD * 2.0 + MENU_ROW_H * MENU.len() as f32;
/// The source list: one column this wide up to `SOURCES_COL_ROWS` rows, else two across the card's width.
const SOURCES_W: f32 = 300.0;
/// Rows that fit in a column within `EXPANDED_H` (the island canvas is sized for the card).
const SOURCES_COL_ROWS: usize = ((EXPANDED_H - 2.0 * MENU_PAD) / MENU_ROW_H) as usize;
const BEST_MATCH: &str = "Best match";

/// What the expanded shape shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    /// The now-playing card.
    Card,
    /// The right-click menu.
    Menu,
    /// The lyrics source list, opened from the card's source line.
    Sources,
}

const TITLE: Style = style(14.67, 18.0, 700);
const ARTIST: Style = style(13.33, 17.0, 400);
const SIDE: Style = style(13.33, 18.0, 400);
const CUR: Style = style(17.33, 22.0, 700);
const TIME: Style = style(11.33, 14.0, 400);
const CREDIT: Style = style(10.67, 14.0, 400);
const MENU_LABEL: Style = style(13.33, 18.0, 400);
const SOURCE_TAG: Style = style(11.33, 18.0, 400);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Button(Command),
    Progress,
    PrevLine,
    NextLine,
    Menu(MenuItem),
    /// The card's "Lyrics · source" line: opens the source list.
    Credit,
    /// Source list row: 0 is the best match, `i + 1` is `LyricsSet::all[i]`.
    Source(usize),
}

/// Logical height of the compact pill for a point size, never shorter than `PILL_H`.
pub fn pill_height(font_pt: f32) -> f32 {
    (font_pt * (96.0 / 72.0) * 1.35 + 14.0).round().max(PILL_H)
}

/// Logical square side of the compact pill album art, leaving generous vertical and horizontal inset.
pub fn compact_art_size(font_pt: f32) -> f32 {
    (pill_height(font_pt) - 12.0).max(20.0)
}

/// Most lines the compact pill shows: current and next.
pub const MAX_ROWS: u8 = 2;
/// The next line of a two-row pill is this much smaller than the current line.
const SIDE_SCALE: f32 = 0.82;
/// Logical px along the pill's growing edge that resize it instead of moving it.
const RESIZE_BAND: f32 = 6.0;

/// Logical height each previous/next row adds to the compact pill.
pub fn side_row_height(font_pt: f32) -> f32 {
    (font_pt * (96.0 / 72.0) * SIDE_SCALE * 1.35).round()
}

/// Logical height of the compact pill showing `rows` lines (1 = current, 2 = + next).
pub fn pill_height_rows(font_pt: f32, rows: u8) -> f32 {
    pill_height(font_pt) + f32::from(rows.clamp(1, MAX_ROWS) - 1) * side_row_height(font_pt)
}

/// Overall opacity of the glass fill: slightly see-through, still opaque enough that text keeps WCAG AA
/// over any desktop (see the contrast test).
const GLASS_A: f32 = 0.92;
/// Bubbles shown on hover in a row centered under the compact pill (over it when the pill grows upward).
const BUBBLES: [Command; 3] = [Command::Previous, Command::PlayPause, Command::Next];
const BUBBLE_R: f32 = 16.0;
/// Space between neighboring bubbles, and between the row and the pill.
const BUBBLE_GAP: f32 = 8.0;
const BUBBLE_OFFSET: f32 = 6.0;

/// Caps a cover color's luma (dark theme) or darkness (light theme) while keeping its hue, so text over
/// the frosted art keeps WCAG AA on every possible cover.
pub fn tone_art(c: [u8; 3], light: bool) -> [u8; 3] {
    let luma = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let y = luma(c.map(f32::from));
    // Boost chroma so the cover's hue survives the tint layer; the luma cap below still bounds contrast.
    let c = c.map(|v| (y + (v as f32 - y) * 1.6).clamp(0.0, 255.0));
    let y = luma(c);
    if light {
        let f = (90.0 / (255.0 - y)).min(1.0);
        c.map(|v| (255.0 - (255.0 - v) * f).round() as u8)
    } else {
        let f = (45.0 / y).min(1.0);
        c.map(|v| (v * f).round() as u8)
    }
}

/// Tones a tiny (≤16px) album-art thumbnail for the frosted glass backdrop; transparency composites over black.
pub fn tone_frost(mut pm: Pixmap, light: bool) -> Pixmap {
    for px in pm.data_mut().as_chunks_mut::<4>().0 {
        let [r, g, b] = tone_art([px[0], px[1], px[2]], light);
        *px = [r, g, b, 255];
    }
    pm
}

#[derive(Clone, Copy)]
struct Palette {
    primary: Rgba,
    secondary: Rgba,
    karaoke_base: Rgba,
    line_hover_bg: Rgba,
    track_bg: Rgba,
    /// Progress fill: accent, or the primary text color over art.
    progress: Rgba,
    accent: Rgba,
    /// Glass button fill at rest; press adds 0.16 alpha.
    btn: Rgba,
    focus_ring: Rgba,
    rim_top: Rgba,
    rim_bot: Rgba,
    hairline: Rgba,
    /// Specular highlight alpha at the top edge.
    spec: f32,
    /// Layer over the frosted art.
    tint: Rgba,
    /// No-art glass gradient, top to bottom.
    base: (Rgba, Rgba),
}

impl Palette {
    fn for_theme(light: bool, art: bool) -> Self {
        if light {
            let primary = Rgba::rgba8(0x0B, 0x1A, 0x33, 1.0);
            let accent = Rgba::rgba8(0x3A, 0x7B, 0xEA, 1.0);
            Self {
                primary,
                secondary: primary.alpha(0.68),
                karaoke_base: primary.alpha(0.68),
                line_hover_bg: primary.alpha(0.07),
                track_bg: primary.alpha(0.14),
                progress: if art { primary } else { accent },
                accent,
                btn: Rgba(1.0, 1.0, 1.0, 0.30),
                // Deeper than the accent so the ring keeps 3:1 on the brightest glass.
                focus_ring: Rgba::rgba8(0x2A, 0x64, 0xD0, 1.0),
                rim_top: Rgba(1.0, 1.0, 1.0, 0.85),
                rim_bot: Rgba(1.0, 1.0, 1.0, 0.25),
                hairline: Rgba::rgba8(20, 40, 80, 0.10),
                spec: 0.45,
                tint: Rgba(1.0, 1.0, 1.0, 0.55),
                base: (Rgba::rgba8(0xF4, 0xF8, 0xFF, 1.0), Rgba::rgba8(0xDC, 0xE8, 0xFA, 1.0)),
            }
        } else {
            let primary = if art { Rgba(1.0, 1.0, 1.0, 1.0) } else { Rgba::rgba8(0xF2, 0xF6, 0xFF, 1.0) };
            let accent = Rgba::rgba8(0x7F, 0xB2, 0xFF, 1.0);
            Self {
                primary,
                // White rather than rgba(220,230,250) so secondary text keeps 4.5:1 over a white desktop.
                secondary: Rgba(1.0, 1.0, 1.0, 0.72),
                karaoke_base: Rgba(1.0, 1.0, 1.0, 0.72),
                line_hover_bg: Rgba(1.0, 1.0, 1.0, 0.10),
                track_bg: Rgba(1.0, 1.0, 1.0, 0.18),
                progress: if art { primary } else { accent },
                accent,
                btn: Rgba(1.0, 1.0, 1.0, 0.10),
                focus_ring: accent,
                rim_top: Rgba(1.0, 1.0, 1.0, 0.35),
                rim_bot: Rgba(1.0, 1.0, 1.0, 0.08),
                hairline: Rgba(0.0, 0.0, 0.0, 0.35),
                spec: 0.14,
                tint: Rgba::rgba8(14, 24, 48, 0.55),
                base: (Rgba::rgba8(0x1C, 0x2C, 0x4C, 1.0), Rgba::rgba8(0x0E, 0x18, 0x30, 1.0)),
            }
        }
    }
}

/// Per-frame inputs owned by the Ui.
pub struct Ctx<'a> {
    pub now: Instant,
    pub scale: f32,
    pub light: bool,
    pub font_pt: f32,
    pub playing: bool,
    /// Fixed x of the compact pill inside the canvas (its `align` point: left edge, center or right edge), physical px.
    pub anchor_x: f32,
    /// True when the pill sits near the bottom of the screen so the card expands upward.
    pub expand_up: bool,
    /// Seconds since the Ui started; drives the slow drift of the frosted art.
    pub clock: f32,
    pub pos_ms: u64,
    pub len_ms: u64,
    /// Active drag fraction (0.0..=1.0) when scrubbing the progress bar.
    pub scrub_frac: Option<f32>,
    pub has_prev_line: bool,
    pub has_next_line: bool,
    /// Sung part of the current line and the text it applies to.
    pub karaoke: Option<(&'a str, Range<usize>, f32)>,
    pub bars: [f32; 4],
    pub art_small: Option<&'a Pixmap>,
    pub art_large: Option<&'a Pixmap>,
    /// Tiny album-art thumbnail toned by `tone_frost` for the current theme; upscaled into the frosted glass.
    pub art_frost: Option<&'a Pixmap>,
    /// Check marks for `MENU` rows, same order.
    pub menu_checked: [bool; MENU.len()],
}

/// A label whose text changes slide out up and fade in from below.
pub struct Swap {
    pub label: Label,
    pending: Option<String>,
    t0: Option<Instant>,
}

const SWAP_OUT: Duration = Duration::from_millis(100);
const SWAP_IN: Duration = Duration::from_millis(180);

impl Swap {
    fn new() -> Self {
        Self { label: Label::new(), pending: None, t0: None }
    }

    /// Returns true when the text was applied right away.
    pub fn set(&mut self, s: &str, animate: bool, now: Instant) -> bool {
        if !animate {
            self.label.set(s);
            self.pending = None;
            self.t0 = None;
            return true;
        }
        if let Some(p) = &mut self.pending {
            p.clear();
            p.push_str(s);
        } else if self.label.text() != s {
            self.pending = Some(s.to_owned());
            self.t0 = Some(now);
        }
        false
    }

    /// Advances the swap; returns true when the pending text was just applied.
    pub fn step(&mut self, now: Instant) -> bool {
        let Some(t0) = self.t0 else { return false };
        if let Some(p) = &self.pending {
            if now >= t0 + SWAP_OUT {
                self.label.set(p);
                self.pending = None;
                self.t0 = Some(t0 + SWAP_OUT);
                return true;
            }
        } else if now >= t0 + SWAP_IN {
            self.t0 = None;
        }
        false
    }

    pub fn animating(&self) -> bool {
        self.t0.is_some()
    }

    pub fn settled(&self) -> bool {
        self.pending.is_none()
    }

    /// (alpha, y offset in logical px).
    fn look(&self, now: Instant) -> (f32, f32) {
        let Some(t0) = self.t0 else { return (1.0, 0.0) };
        let e = now.saturating_duration_since(t0).as_secs_f32();
        if self.pending.is_some() {
            let p = ease_out_quad((e / SWAP_OUT.as_secs_f32()).min(1.0));
            (1.0 - p, -5.0 * p)
        } else {
            let p = ease_out_quad((e / SWAP_IN.as_secs_f32()).min(1.0));
            (p, 5.0 * (1.0 - p))
        }
    }
}

/// The four "now playing" bars; values are 0..1 of the available height.
pub struct Bars {
    v: [Anim; 4],
    next: Instant,
    on: bool,
    seed: u32,
}

impl Bars {
    pub fn new(now: Instant) -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.subsec_nanos())
            | 1;
        Self { v: [Anim::new(0.0, now); 4], next: now, on: false, seed }
    }

    pub fn step(&mut self, now: Instant, playing: bool) {
        if playing {
            if now >= self.next {
                for a in &mut self.v {
                    self.seed ^= self.seed << 13;
                    self.seed ^= self.seed >> 17;
                    self.seed ^= self.seed << 5;
                    a.set((self.seed % 1000) as f32 / 999.0, 170, 0, ease_in_out_quad, now);
                }
                self.next = now + Duration::from_millis(180);
            }
            self.on = true;
        } else if self.on {
            self.on = false;
            for a in &mut self.v {
                a.set(0.0, 200, 0, ease_out_quad, now);
            }
        }
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.on || self.v.iter().any(|a| !a.done(now))
    }

    pub fn values(&self, now: Instant) -> [f32; 4] {
        self.v.map(|a| a.value(now))
    }
}

pub struct Island {
    pub expanded: bool,
    pub panel: Panel,
    /// Which pill point stays fixed as the pill and card grow: 0.0 left edge (grows right), 0.5 center, 1.0 right edge.
    pub align: f32,
    menu_labels: [Label; MENU.len()],
    /// Source list rows (name, "words" / "lines"), the best match first; empty without lyrics.
    source_rows: Vec<(Label, Label)>,
    /// The checked source list row: the user's pick, else the best match.
    source_checked: usize,
    /// Logical width of the credit line at its last layout, for hit testing.
    credit_w: f32,
    pub w: Anim,
    pub h: Anim,
    compact_a: Anim,
    expanded_a: Anim,
    pub line: Swap,
    pub cur: Swap,
    pub prev: Label,
    pub next: Label,
    pub title: Label,
    pub artist: Label,
    pub elapsed: Label,
    pub total: Label,
    pub credit: Label,
    scrub_elapsed: Label,
    pub pressed: Option<Hit>,
    pub focus: Option<Hit>,
    /// Menu row under the pointer, highlighted like a hovered card line.
    pub hover: Option<Hit>,
    pub left_at: Option<Instant>,
    /// Lines the compact pill shows (1..=MAX_ROWS); the Ui drops it to 1 while there are no lyrics.
    pub rows: u8,
    /// Compact row under `line` when `rows` is 2: the next line.
    pub line_next: Swap,
    /// Logical width the compact pill wants for its current lines.
    pub pill_w: f32,
    /// Track title the compact pill shows when no lyric line is active; always drawn centered.
    pub title_text: String,
    /// The artist row under `title_text` in a two-row pill; empty when the title shows on one row.
    pub artist_text: String,
    /// Fade of the hover bubbles (previous, play/pause, next) beside the compact pill.
    bubbles_a: Anim,
    /// Logical height of the compact pill for its current font size and rows.
    pub pill_h: f32,
    /// Last laid-out logical `(x0, x1)` bounds of the progress bar track.
    track_x: (f32, f32),
    /// Reused per-frame clip mask so rendering never allocates on the heap.
    mask: Option<Mask>,
}

impl Island {
    pub fn new(now: Instant) -> Self {
        Self {
            expanded: false,
            panel: Panel::Card,
            align: 0.5,
            menu_labels: std::array::from_fn(|i| {
                let mut l = Label::new();
                l.set(MENU[i].1);
                l
            }),
            source_rows: Vec::new(),
            source_checked: 0,
            credit_w: 0.0,
            w: Anim::new(PILL_MIN_W, now),
            h: Anim::new(PILL_H, now),
            compact_a: Anim::new(1.0, now),
            expanded_a: Anim::new(0.0, now),
            line: Swap::new(),
            cur: Swap::new(),
            prev: Label::new(),
            next: Label::new(),
            title: Label::new(),
            artist: Label::new(),
            elapsed: Label::new(),
            total: Label::new(),
            credit: Label::new(),
            scrub_elapsed: Label::new(),
            pressed: None,
            focus: None,
            hover: None,
            left_at: None,
            rows: 1,
            line_next: Swap::new(),
            pill_w: PILL_MIN_W,
            title_text: String::new(),
            artist_text: String::new(),
            bubbles_a: Anim::new(0.0, now),
            pill_h: PILL_H,
            track_x: DEFAULT_TRACK_X,
            mask: None,
        }
    }

    /// True while shape, cross-fade, or text-swap transitions are actively running (120 Hz path).
    pub fn transitioning(&self, now: Instant) -> bool {
        !(self.w.done(now)
            && self.h.done(now)
            && self.compact_a.done(now)
            && self.expanded_a.done(now)
            && self.bubbles_a.done(now))
            || self.line.animating()
            || self.line_next.animating()
            || self.cur.animating()
    }

    /// Measures the compact lines at `font_pt` and eases or jumps the pill to fit them.
    pub fn fit_pill(&mut self, t: &mut Text, scale: f32, font_pt: f32, max_w: f32, now: Instant, animate: bool) {
        let line_px = font_pt * (96.0 / 72.0);
        let line_h = (line_px * 1.35).round();
        let art = compact_art_size(font_pt);
        let chrome = COMPACT_PAD_L + art + COMPACT_GAP + COMPACT_GAP + BARS_W + COMPACT_PAD_R;
        let max_w = max_w.max(PILL_MIN_W);
        let text_w = (max_w - chrome).max(1.0) * scale;
        // A current line wider than half the max pill wraps onto rows instead of stretching across the screen,
        // never truncated: the narrowest width that still fits two rows (balanced), else as many rows as it needs.
        let cur = style(line_px, line_h, 600);
        self.line.label.layout(t, cur, scale, f32::MAX / 4.0, 1);
        let natural = self.line.label.width();
        let half_w = ((max_w * 0.5 - chrome).max(1.0)) * scale;
        if natural > half_w {
            let label = &mut self.line.label;
            let mut fits = |w: f32| {
                label.layout(t, cur, scale, w, 0);
                label.lines() <= 2
            };
            let wrap_w = if fits(text_w) {
                let (mut lo, mut hi) = ((natural / 2.0).floor().min(text_w), text_w);
                while hi - lo > scale {
                    let mid = ((lo + hi) / 2.0).round();
                    if fits(mid) { hi = mid } else { lo = mid }
                }
                hi
            } else {
                text_w
            };
            self.line.label.layout(t, cur, scale, wrap_w, 0);
        } else {
            self.line.label.layout(t, cur, scale, text_w, 1);
        }
        let side = style(line_px * SIDE_SCALE, side_row_height(font_pt), 500);
        let mut widest = self.line.label.width();
        // Context rows never widen the pill past half the max or the current line, whichever is wider.
        let side_w = half_w.max(widest).min(text_w);
        let rows = self.rows_shown();
        if rows >= 2 {
            self.line_next.label.layout(t, side, scale, side_w, 1);
            widest = widest.max(self.line_next.label.width());
        }
        self.pill_w = (widest / scale + chrome).clamp(PILL_MIN_W, max_w).round();
        self.pill_h = pill_height_rows(font_pt, rows) + (self.line.label.lines() - 1) as f32 * line_h;
        if self.expanded {
            return;
        }
        if !animate {
            self.w.jump(self.pill_w);
            self.h.jump(self.pill_h);
            return;
        }
        if (self.pill_w - self.w.to).abs() < 3.0 && (self.pill_h - self.h.to).abs() < 0.5 {
            return;
        }
        self.w.set(self.pill_w, 240, 0, ease_out_quart, now);
        self.h.set(self.pill_h, 240, 0, ease_out_quart, now);
    }

    /// Lists a song's lyrics sources in the source list. An open list grows as sources arrive; with none left (a new
    /// song) it goes back to the card.
    pub fn set_sources(&mut self, set: Option<&LyricsSet>, now: Instant) {
        let rows = set.map_or(0, |s| s.all.len() + 1);
        if self.source_rows.len() != rows && self.expanded && self.panel == Panel::Sources {
            self.source_rows.resize_with(rows, || (Label::new(), Label::new()));
            if rows == 0 {
                self.open(now, Panel::Card);
            } else {
                let (w, h) = self.card_size();
                self.w.set(w, 240, 0, ease_out_quart, now);
                self.h.set(h, 240, 0, ease_out_quart, now);
            }
        }
        self.source_rows.resize_with(rows, || (Label::new(), Label::new()));
        let Some(set) = set else { return };
        self.source_rows[0].0.set(BEST_MATCH);
        for ((name, tag), l) in self.source_rows[1..].iter_mut().zip(&set.all) {
            name.set(&l.source);
            tag.set(if l.lines.iter().any(|l| !l.words.is_empty()) { "words" } else { "lines" });
        }
        self.source_checked = if set.pinned { set.shown + 1 } else { 0 };
    }

    /// Whether the card's source line opens a source list.
    pub fn has_sources(&self) -> bool {
        !self.source_rows.is_empty()
    }

    /// Corner radius of the menu and source list at logical height `h`: the pill's round ends at the pill's height,
    /// easing to concentric with the rows (row radius plus padding) once fully open, so the open panel's corner sits
    /// exactly `MENU_PAD` from every row's corner whatever the pill's font size or rows.
    fn list_corner(&self, h: f32) -> f32 {
        let (open, pill) = (MENU_ROW_R + MENU_PAD, self.pill_h / 2.0);
        let (_, full) = self.card_size();
        let t = ((h - self.pill_h) / (full - self.pill_h).max(1.0)).clamp(0.0, 1.0);
        pill + (open - pill) * t
    }

    /// Source list `(columns, rows per column, width, height)` in logical px.
    fn sources_grid(&self) -> (usize, usize, f32, f32) {
        let n = self.source_rows.len().max(1);
        let cols = if n <= SOURCES_COL_ROWS { 1 } else { 2 };
        let rows = n.div_ceil(cols);
        let w = if cols == 1 { SOURCES_W } else { EXPANDED_W };
        (cols, rows, w, MENU_PAD * 2.0 + MENU_ROW_H * rows as f32)
    }

    /// Logical size of the expanded shape for the current panel.
    fn card_size(&self) -> (f32, f32) {
        match self.panel {
            Panel::Card => (EXPANDED_W, EXPANDED_H),
            Panel::Menu => (MENU_W, MENU_H),
            Panel::Sources => {
                let (_, _, w, h) = self.sources_grid();
                (w, h)
            }
        }
    }

    /// Expands into `panel`; switching while expanded morphs and cross-fades the content.
    pub fn open(&mut self, now: Instant, panel: Panel) {
        if self.expanded && self.panel == panel {
            return;
        }
        let switching = self.expanded;
        self.expanded = true;
        self.panel = panel;
        self.pressed = None;
        self.focus = None;
        self.left_at = None;
        if switching {
            self.expanded_a.jump(0.0);
        } else {
            let text = self.cur.pending.take().unwrap_or_default();
            if !text.is_empty() {
                self.cur.label.set(&text);
            }
            self.cur.t0 = None;
            self.compact_a.set(0.0, 85, 0, ease_out_quad, now);
        }
        let (w, h) = self.card_size();
        self.w.set(w, 310, 0, ease_out_spring, now);
        self.h.set(h, 310, 0, ease_out_spring, now);
        self.expanded_a.set(1.0, 180, 55, ease_out_quad, now);
    }

    /// Whether the compact pill draws its next row (the next lyric, or the artist under the title). A line with
    /// nothing after it (end of song, or a title without artist) shows alone in the vertical middle of the pill.
    fn shows_next_row(&self) -> bool {
        self.rows_shown() >= 2 && !self.line_next.label.text().trim().is_empty()
    }

    /// The configured rows, or two while the title shows with its artist under it (also on a one-row pill).
    fn rows_shown(&self) -> u8 {
        if !self.artist_text.is_empty() && self.line.label.text() == self.title_text {
            self.rows.max(2)
        } else {
            self.rows
        }
    }

    /// Fades the hover bubbles in or out.
    pub fn show_bubbles(&mut self, on: bool, now: Instant) {
        let to = if on { 1.0 } else { 0.0 };
        if self.bubbles_a.to != to {
            self.bubbles_a.set(to, if on { 140 } else { 110 }, 0, ease_out_quad, now);
        }
    }

    /// Bubble centers in physical px, left to right: a row `BUBBLE_OFFSET` below the compact pill (above it when the
    /// pill sits low on the screen and grows upward), on the pill's side like its text: flush with its left edge,
    /// centered, or flush with its right edge. That is the pill's fixed point, so the row stays put as the pill resizes.
    fn bubble_centers(&self, win_size: (u32, u32), scale: f32, anchor_x: f32, expand_up: bool) -> [(f32, f32); 3] {
        let (cx, cy, cw, ch) = self.compact_rect(win_size, scale, anchor_x, expand_up);
        let r = BUBBLE_R * scale;
        let y = if expand_up { cy - BUBBLE_OFFSET * scale - r } else { cy + ch + BUBBLE_OFFSET * scale + r };
        let step = (2.0 * BUBBLE_R + BUBBLE_GAP) * scale;
        let row_w = 2.0 * step + 2.0 * r;
        let first = cx + (cw - row_w) * self.align + r;
        [0.0, 1.0, 2.0].map(|k| (first + k * step, y))
    }

    /// The bubble command under physical `p`; None unless the bubbles are showing on the compact pill.
    pub fn bubble_at(&self, win_size: (u32, u32), scale: f32, anchor_x: f32, expand_up: bool, p: (f32, f32)) -> Option<Command> {
        if self.expanded || self.bubbles_a.to < 1.0 {
            return None;
        }
        let r = (BUBBLE_R + BUBBLE_GAP / 2.0) * scale;
        let centers = self.bubble_centers(win_size, scale, anchor_x, expand_up);
        centers.into_iter().zip(BUBBLES).find(|((x, y), _)| (p.0 - x).powi(2) + (p.1 - y).powi(2) <= r * r).map(|(_, cmd)| cmd)
    }

    /// The bubbles wear the pill's glass: the same cover blur and tint, laid out over the pill's rect `glass`.
    fn render_bubbles(&self, pm: &mut Pixmap, c: &Ctx, a: f32, pal: Palette, glass: (f32, f32, f32, f32)) {
        let s = c.scale;
        let r = BUBBLE_R * s;
        let centers = self.bubble_centers((pm.width(), pm.height()), s, c.anchor_x, c.expand_up);
        for ((cx, cy), cmd) in centers.into_iter().zip(BUBBLES) {
            if let Some(disc) = PathBuilder::from_circle(cx, cy, r) {
                fill_glass(pm, &disc, glass, (cy - r, cy - r + 0.9 * r), c, pal, a);
            }
            let lift = self.lift(Hit::Button(cmd));
            if lift > 0.0 {
                fill(pm, PathBuilder::from_circle(cx, cy, r), Rgba(1.0, 1.0, 1.0, lift * a));
            }
            stroke(pm, PathBuilder::from_circle(cx, cy, r + 0.5 * s), 1.0 * s, pal.hairline.alpha(a));
            let rim_c = (pal.rim_top.alpha(a), pal.rim_bot.alpha(a));
            rim(pm, PathBuilder::from_circle(cx, cy, r - 0.5 * s), (cy - r, cy + r), rim_c, 1.0 * s);
            let icon = match cmd {
                Command::Previous => skip_icon(cx, cy, s * 0.85, -1.0),
                Command::Next => skip_icon(cx, cy, s * 0.85, 1.0),
                Command::PlayPause if c.playing => pause_icon(cx, cy, s * 0.85),
                _ => play_icon(cx, cy, s * 0.85),
            };
            fill(pm, icon, pal.primary.alpha(a));
        }
    }

    /// Left edge of a `w`-wide shape: its `align` point sits on `anchor_x`, clamped to the canvas.
    fn box_x(&self, win_w: f32, anchor_x: f32, w: f32) -> f32 {
        (anchor_x - w * self.align).round().clamp(0.0, (win_w - w).max(0.0))
    }

    /// The caller re-runs fit_pill afterwards so the pill eases back to the current line.
    pub fn collapse(&mut self, now: Instant) {
        if !self.expanded {
            return;
        }
        self.expanded = false;
        for row in [&mut self.line, &mut self.line_next] {
            if let Some(p) = row.pending.take() {
                row.label.set(&p);
            }
            row.t0 = None;
        }
        self.pressed = None;
        self.focus = None;
        self.left_at = None;
        self.expanded_a.set(0.0, 80, 0, ease_out_quad, now);
        self.compact_a.set(1.0, 160, 70, ease_out_quad, now);
    }

    /// Top-left `(ox, oy)` and size `(w, h)` of the morphing shape in physical px inside the fixed canvas.
    pub fn shape_rect(
        &self,
        win_size: (u32, u32),
        scale: f32,
        anchor_x: f32,
        expand_up: bool,
        now: Instant,
    ) -> (f32, f32, f32, f32) {
        let w = (self.w.value(now) * scale).max(1.0);
        let h = (self.h.value(now) * scale).max(1.0);
        let ox = self.box_x(win_size.0 as f32, anchor_x, w);
        let oy = box_y(win_size.1 as f32, expand_up, h);
        (ox, oy, w, h)
    }

    /// Stationary compact pill top-left `(cox, coy)` and size `(cw, ch)` in physical px.
    /// Does not change during expand/collapse so the small lyrics never shifts on screen.
    pub fn compact_rect(
        &self,
        win_size: (u32, u32),
        scale: f32,
        anchor_x: f32,
        expand_up: bool,
    ) -> (f32, f32, f32, f32) {
        let cw = (self.pill_w * scale).max(1.0);
        let ch = (self.pill_h * scale).max(1.0);
        (self.box_x(win_size.0 as f32, anchor_x, cw), box_y(win_size.1 as f32, expand_up, ch), cw, ch)
    }

    /// Whether physical `(px, py)` is on the compact pill's growing edge (bottom, or top when it grows upward),
    /// where a drag resizes the pill instead of moving it. Leaves the rounded ends out.
    pub fn on_resize_edge(&self, win_size: (u32, u32), scale: f32, anchor_x: f32, expand_up: bool, p: (f32, f32)) -> bool {
        if self.expanded {
            return false;
        }
        let (x, y, w, h) = self.compact_rect(win_size, scale, anchor_x, expand_up);
        let r = (h / 2.0).min(30.0 * scale);
        let band = RESIZE_BAND * scale;
        let top = if expand_up { y } else { y + h - band };
        (x + r / 2.0..=x + w - r / 2.0).contains(&p.0) && (top..=top + band).contains(&p.1)
    }

    /// Expanded card origin `(eox, eoy)` in physical px.
    pub fn expanded_origin(&self, win_size: (u32, u32), scale: f32, anchor_x: f32, expand_up: bool) -> (f32, f32) {
        let (cw, ch) = self.card_size();
        let (ew, eh) = (cw * scale, ch * scale);
        (self.box_x(win_size.0 as f32, anchor_x, ew), box_y(win_size.1 as f32, expand_up, eh))
    }

    /// Padded integer physical bounding box `(x, y, w, h)` of the active shape for input masking and dirty blits.
    pub fn bounds(
        &self,
        win_size: (u32, u32),
        scale: f32,
        anchor_x: f32,
        expand_up: bool,
        now: Instant,
    ) -> (i32, i32, u32, u32) {
        let (ox, oy, w, h) = self.shape_rect(win_size, scale, anchor_x, expand_up, now);
        let (mut l, mut t, mut r, mut b) = (ox, oy, ox + w, oy + h);
        // Showing bubbles join the box (with the gap to the pill), so they take input and get redrawn.
        if !self.expanded && (self.bubbles_a.to > 0.0 || self.bubbles_a.value(now) > 0.0) {
            let c = self.bubble_centers(win_size, scale, anchor_x, expand_up);
            let br = (BUBBLE_R + 1.0) * scale;
            (l, r) = (l.min(c[0].0 - br), r.max(c[2].0 + br));
            (t, b) = (t.min(c[0].1 - br), b.max(c[0].1 + br));
        }
        let x0 = (l.floor() as i32 - 2).clamp(0, win_size.0 as i32);
        let y0 = (t.floor() as i32 - 2).clamp(0, win_size.1 as i32);
        let x1 = (r.ceil() as i32 + 2).clamp(x0, win_size.0 as i32);
        let y1 = (b.ceil() as i32 + 2).clamp(y0, win_size.1 as i32);
        (x0, y0, (x1 - x0) as u32, (y1 - y0) as u32)
    }

    /// Interactive control under `(x, y)` in logical px relative to the expanded card origin (expanded only).
    pub fn hit_at(&self, x: f32, y: f32, has_prev: bool, has_next: bool, has_len: bool) -> Option<Hit> {
        if !self.expanded {
            return None;
        }
        match self.panel {
            Panel::Menu => {
                let row = ((y - MENU_PAD) / MENU_ROW_H).floor();
                if !(MENU_PAD..=MENU_W - MENU_PAD).contains(&x) || row < 0.0 {
                    return None;
                }
                return MENU.get(row as usize).map(|&(item, _)| Hit::Menu(item));
            }
            Panel::Sources => {
                let (cols, rows, w, _) = self.sources_grid();
                let col_w = (w - 2.0 * MENU_PAD) / cols as f32;
                let (col, row) = (((x - MENU_PAD) / col_w).floor(), ((y - MENU_PAD) / MENU_ROW_H).floor());
                if !(0.0..cols as f32).contains(&col) || !(0.0..rows as f32).contains(&row) {
                    return None;
                }
                let i = col as usize * rows + row as usize;
                return (i < self.source_rows.len()).then_some(Hit::Source(i));
            }
            Panel::Card => {}
        }
        if self.has_sources()
            && (CREDIT_Y - 8.0..=CREDIT_Y + 22.0).contains(&y)
            && (x - EXPANDED_W / 2.0).abs() <= self.credit_w / 2.0 + 16.0
        {
            return Some(Hit::Credit);
        }
        if let Some(&(_, cmd)) = BUTTONS
            .iter()
            .find(|(cx, _)| (x - cx).powi(2) + (y - BUTTON_Y).powi(2) <= BUTTON_HIT_R * BUTTON_HIT_R)
        {
            return Some(Hit::Button(cmd));
        }
        if has_len && (CARD_PAD_X..=EXPANDED_W - CARD_PAD_X).contains(&x) && (178.0..=206.0).contains(&y) {
            return Some(Hit::Progress);
        }
        if has_prev
            && !self.prev.text().is_empty()
            && (CARD_PAD_X - 6.0..=EXPANDED_W - CARD_PAD_X + 6.0).contains(&x)
            && (80.0..=105.0).contains(&y)
        {
            return Some(Hit::PrevLine);
        }
        if has_next
            && !self.next.text().is_empty()
            && (CARD_PAD_X - 6.0..=EXPANDED_W - CARD_PAD_X + 6.0).contains(&x)
            && (152.0..=177.0).contains(&y)
        {
            return Some(Hit::NextLine);
        }
        None
    }

    /// Maps logical `x` relative to the expanded card origin into `0.0..=1.0` along the progress track.
    pub fn progress_frac(&self, x: f32) -> f32 {
        let (x0, x1) = self.track_x;
        ((x - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0)
    }

    /// Cycles keyboard focus forward (`Tab`) or backward (`Shift+Tab`) through active expanded controls.
    pub fn move_focus(&mut self, reverse: bool, has_prev: bool, has_next: bool, has_len: bool) {
        let mut items = Vec::with_capacity(MENU.len().max(self.source_rows.len()));
        match self.panel {
            Panel::Menu => items.extend(MENU.iter().map(|&(item, _)| Hit::Menu(item))),
            Panel::Sources => items.extend((0..self.source_rows.len()).map(Hit::Source)),
            Panel::Card => {
                if has_prev {
                    items.push(Hit::PrevLine);
                }
                if has_next {
                    items.push(Hit::NextLine);
                }
                if has_len {
                    items.push(Hit::Progress);
                }
                items.extend(BUTTONS.iter().map(|&(_, cmd)| Hit::Button(cmd)));
                if self.has_sources() {
                    items.push(Hit::Credit);
                }
            }
        }
        if items.is_empty() {
            return;
        }
        let next = match self.focus.and_then(|cur| items.iter().position(|&item| item == cur)) {
            Some(i) if reverse => items[(i + items.len() - 1) % items.len()],
            Some(i) => items[(i + 1) % items.len()],
            None if reverse => items[items.len() - 1],
            None => items[0],
        };
        self.focus = Some(next);
    }

    pub fn render(&mut self, pm: &mut Pixmap, t: &mut Text, c: &Ctx) {
        let (s, now) = (c.scale, c.now);
        let win_size = (pm.width(), pm.height());
        let (ox, oy, w, h) = self.shape_rect(win_size, s, c.anchor_x, c.expand_up, now);
        let corner = if self.panel == Panel::Card { 30.0 } else { self.list_corner(h / s) };
        let radius = (h / 2.0).min(corner * s);
        let Some(shape) = rrect(ox, oy, w, h, radius) else { return };
        let pal = Palette::for_theme(c.light, c.art_frost.is_some());
        fill_glass(pm, &shape, (ox, oy, w, h), (oy, oy + 0.45 * h), c, pal, 1.0);

        let ca = self.compact_a.value(now);
        if ca > 0.01 {
            // Render compact content at its stationary compact box so small lyrics never moves when expanding/collapsing.
            let crect = self.compact_rect(win_size, s, c.anchor_x, c.expand_up);
            self.render_compact(pm, t, c, crect, ca, pal);
        }
        let ea = self.expanded_a.value(now);
        if ea > 0.01 {
            let eorig = self.expanded_origin(win_size, s, c.anchor_x, c.expand_up);
            match self.panel {
                Panel::Card => self.render_expanded(pm, t, c, eorig, ea, pal),
                Panel::Menu => self.render_menu(pm, t, c, eorig, ea, pal),
                Panel::Sources => self.render_sources(pm, t, c, eorig, ea, pal),
            }
        }

        // Reuse the cached mask and apply it strictly over the active shape's bounding rows/cols.
        let (bx, by, bw, bh) = self.bounds(win_size, s, c.anchor_x, c.expand_up, now);
        if self.mask.as_ref().is_none_or(|m| m.width() != win_size.0 || m.height() != win_size.1) {
            self.mask = Mask::new(win_size.0, win_size.1);
        }
        if let Some(mask) = self.mask.as_mut() {
            let pw = win_size.0 as usize;
            let (x0, y0, x1, y1) = (bx as usize, by as usize, (bx as usize + bw as usize).min(pw), (by as usize + bh as usize).min(win_size.1 as usize));
            let mdata = mask.data_mut();
            for row in y0..y1 {
                mdata[row * pw + x0..row * pw + x1].fill(0);
            }
            mask.fill_path(&shape, FillRule::Winding, true, Transform::identity());
            let mdata = mask.data();
            let pdata = pm.data_mut();
            for row in y0..y1 {
                for col in x0..x1 {
                    let i = row * pw + col;
                    let ma = mdata[i] as u32;
                    if ma < 255 {
                        let px = &mut pdata[i * 4..i * 4 + 4];
                        if ma == 0 {
                            px.fill(0);
                        } else {
                            px[0] = ((px[0] as u32 * ma + 127) / 255) as u8;
                            px[1] = ((px[1] as u32 * ma + 127) / 255) as u8;
                            px[2] = ((px[2] as u32 * ma + 127) / 255) as u8;
                            px[3] = ((px[3] as u32 * ma + 127) / 255) as u8;
                        }
                    }
                }
            }
        }

        // Outer hairline separates the glass from light desktops; the gradient rim inside it catches the light.
        let edge = |inset: f32| rrect(ox + inset, oy + inset, w - 2.0 * inset, h - 2.0 * inset, (radius - inset).max(0.0));
        stroke(pm, edge(0.5 * s), 1.0 * s, pal.hairline);
        rim(pm, edge(1.5 * s), (oy, oy + h), (pal.rim_top, pal.rim_bot), 1.0 * s);

        // After the shape mask, which clears everything outside the pill.
        let ba = self.bubbles_a.value(now) * ca;
        if !self.expanded && ba > 0.01 {
            self.render_bubbles(pm, c, ba, pal, (ox, oy, w, h));
        }
    }

    fn render_compact(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        c: &Ctx,
        crect: (f32, f32, f32, f32),
        a: f32,
        pal: Palette,
    ) {
        let (cox, coy, cw, ch) = crect;
        let s = c.scale;
        let art = compact_art_size(c.font_pt);
        draw_art(
            pm,
            c.art_small,
            (cox + COMPACT_PAD_L * s, coy + (ch - art * s) / 2.0, art * s),
            art * s / 3.0,
            a,
            pal,
        );

        let line_px = c.font_pt * (96.0 / 72.0);
        let line_h = (line_px * 1.35).round();
        let side_h = side_row_height(c.font_pt);
        let (la, dy) = self.line.look(c.now);
        let x = cox + (COMPACT_PAD_L + art + COMPACT_GAP) * s;
        let right = cox + cw - (COMPACT_PAD_R + BARS_W + COMPACT_GAP) * s;
        // Rows stack as one block centered in the pill: current (one or two wrapped lines)[, next].
        let show_next = self.shows_next_row();
        let cur_h = line_h * self.line.label.lines() as f32;
        let cur_y = coy + (ch - (cur_h + if show_next { side_h } else { 0.0 }) * s) / 2.0;
        let y = cur_y + dy * s;
        let clip = (x, coy, right, coy + ch);
        // Lyric rows follow the pill's screen side (left, centered or right between the art and the bars);
        // the track title (and the artist under it) shown between lyrics is always centered.
        let titled = |l: &Label| {
            l.text() == self.title_text || (!self.artist_text.is_empty() && l.text() == self.artist_text)
        };
        let align_of = |l: &Label| if titled(l) { 0.5 } else { self.align };
        let cx = |l: &Label| x + (right - x - l.width()).max(0.0) * align_of(l);
        if show_next {
            let (row, ry) = (&self.line_next, cur_y + cur_h * s);
            let (ra, rdy) = row.look(c.now);
            t.draw(pm, &row.label, (cx(&row.label), ry + rdy * s), pal.secondary.alpha(a * ra), clip, None);
        }
        let (cur, lx, al) = (&self.line.label, cx(&self.line.label), align_of(&self.line.label));
        match &c.karaoke {
            Some((line, word, frac)) if self.line.settled() && cur.text() == *line => {
                t.draw_aligned(pm, cur, (lx, y), pal.karaoke_base.alpha(a * la), clip, None, al);
                t.draw_aligned(pm, cur, (lx, y), pal.primary.alpha(a * la), clip, Some((word.clone(), *frac)), al);
            }
            _ => t.draw_aligned(pm, cur, (lx, y), pal.primary.alpha(a * la), clip, None, al),
        }

        let bar_h = (pill_height(c.font_pt) * 0.48).round().min(18.0);
        draw_bars(
            pm,
            c.bars,
            (cox + cw - (COMPACT_PAD_R + BARS_W) * s, coy + ch / 2.0),
            bar_h,
            s,
            pal.primary.alpha(a),
        );
    }

    fn render_expanded(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        c: &Ctx,
        orig: (f32, f32),
        a: f32,
        pal: Palette,
    ) {
        let (eox, eoy) = orig;
        let s = c.scale;
        let x = |v: f32| eox + v * s;
        let y = |v: f32| eoy + v * s;
        let clip = (x(CARD_PAD_X), eoy, x(EXPANDED_W - CARD_PAD_X), eoy + EXPANDED_H * s);

        draw_art(pm, c.art_large, (x(CARD_PAD_X), y(18.0), 56.0 * s), 14.0 * s, a, pal);
        let meta_x = CARD_PAD_X + 56.0 + 12.0;
        let bars_x = EXPANDED_W - CARD_PAD_X - BARS_W;
        let meta_w = (bars_x - 12.0 - meta_x) * s;
        self.title.layout(t, TITLE, s, meta_w, 1);
        self.artist.layout(t, ARTIST, s, meta_w, 1);
        t.draw(pm, &self.title, (x(meta_x), y(28.5)), pal.primary.alpha(a), clip, None);
        t.draw(pm, &self.artist, (x(meta_x), y(46.5)), pal.secondary.alpha(a), clip, None);
        draw_bars(pm, c.bars, (x(bars_x), y(46.0)), 20.0, s, pal.primary.alpha(a));

        let text_w = (EXPANDED_W - 2.0 * CARD_PAD_X) * s;
        self.prev.layout(t, SIDE, s, text_w, 1);
        self.next.layout(t, SIDE, s, text_w, 1);
        self.cur.label.layout(t, CUR, s, text_w, 2);

        let can_prev = c.has_prev_line && !self.prev.text().is_empty();
        let prev_col = if can_prev && self.focus == Some(Hit::PrevLine) {
            pal.primary
        } else {
            pal.secondary
        };
        t.draw(pm, &self.prev, (x(CARD_PAD_X), y(86.0)), prev_col.alpha(a), clip, None);
        if can_prev && self.focus == Some(Hit::PrevLine) {
            stroke(
                pm,
                rrect(x(CARD_PAD_X - 6.0), y(82.0), (EXPANDED_W - 2.0 * (CARD_PAD_X - 6.0)) * s, 24.0 * s, 12.0 * s),
                2.0 * s,
                pal.focus_ring.alpha(a),
            );
        }

        let (la, dy) = self.cur.look(c.now);
        let cy = y(108.0 + dy);
        match &c.karaoke {
            Some((line, word, frac)) if self.cur.settled() && self.cur.label.text() == *line => {
                t.draw(pm, &self.cur.label, (x(CARD_PAD_X), cy), pal.karaoke_base.alpha(a * la), clip, None);
                t.draw(
                    pm,
                    &self.cur.label,
                    (x(CARD_PAD_X), cy),
                    pal.primary.alpha(a * la),
                    clip,
                    Some((word.clone(), *frac)),
                );
            }
            _ => t.draw(pm, &self.cur.label, (x(CARD_PAD_X), cy), pal.primary.alpha(a * la), clip, None),
        }

        let can_next = c.has_next_line && !self.next.text().is_empty();
        let next_col = if can_next && self.focus == Some(Hit::NextLine) {
            pal.primary
        } else {
            pal.secondary
        };
        t.draw(pm, &self.next, (x(CARD_PAD_X), y(156.0)), next_col.alpha(a), clip, None);
        if can_next && self.focus == Some(Hit::NextLine) {
            stroke(
                pm,
                rrect(x(CARD_PAD_X - 6.0), y(152.0), (EXPANDED_W - 2.0 * (CARD_PAD_X - 6.0)) * s, 24.0 * s, 12.0 * s),
                2.0 * s,
                pal.focus_ring.alpha(a),
            );
        }

        self.elapsed.layout(t, TIME, s, 80.0 * s, 1);
        self.total.layout(t, TIME, s, 80.0 * s, 1);
        let tw = self.total.width();
        let (ew, frac) = match c.scrub_frac {
            Some(sf) => {
                let clamped = sf.clamp(0.0, 1.0);
                let preview_ms = (clamped * c.len_ms as f32).round() as u64;
                self.scrub_elapsed.set(&fmt_time(preview_ms));
                self.scrub_elapsed.layout(t, TIME, s, 80.0 * s, 1);
                t.draw(pm, &self.scrub_elapsed, (x(CARD_PAD_X), y(186.0)), pal.primary.alpha(a), clip, None);
                (self.elapsed.width().max(self.scrub_elapsed.width()), clamped)
            }
            None => {
                t.draw(pm, &self.elapsed, (x(CARD_PAD_X), y(186.0)), pal.secondary.alpha(a), clip, None);
                let f = if c.len_ms > 0 { (c.pos_ms as f32 / c.len_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                (self.elapsed.width(), f)
            }
        };
        t.draw(pm, &self.total, (x(EXPANDED_W - CARD_PAD_X) - tw, y(186.0)), pal.secondary.alpha(a), clip, None);

        let lx0 = CARD_PAD_X + ew / s + 10.0;
        let lx1 = (EXPANDED_W - CARD_PAD_X - tw / s - 10.0).max(lx0 + 1.0);
        if c.scrub_frac.is_none() {
            self.track_x = (lx0, lx1);
        }
        let (tx0, tx1) = (x(lx0), x(lx1));
        let can_seek = c.len_ms > 0;
        let prog_active = can_seek && (self.focus == Some(Hit::Progress) || c.scrub_frac.is_some());
        let th = if prog_active { 6.0 * s } else { 4.0 * s };
        let tcy = y(193.0);
        fill(pm, rrect(tx0, tcy - th / 2.0, tx1 - tx0, th, th / 2.0), pal.track_bg.alpha(a));
        fill(pm, rrect(tx0, tcy - th / 2.0, (tx1 - tx0) * frac, th, th / 2.0), pal.progress.alpha(a));
        if prog_active {
            let thumb_x = tx0 + (tx1 - tx0) * frac;
            fill(pm, PathBuilder::from_circle(thumb_x, tcy, 6.0 * s), pal.progress.alpha(a));
        }
        if can_seek && self.focus == Some(Hit::Progress) {
            stroke(
                pm,
                rrect(tx0 - 8.0 * s, y(183.0), (tx1 - tx0) + 16.0 * s, 20.0 * s, 10.0 * s),
                2.0 * s,
                pal.focus_ring.alpha(a),
            );
        }

        for (bx, cmd) in BUTTONS {
            let hit = Hit::Button(cmd);
            let (cx, cy) = (x(bx), y(BUTTON_Y));
            // The play button is the hero control; its look still fits inside the 44px hit target.
            let r = if cmd == Command::PlayPause { BUTTON_HIT_R } else { BUTTON_R } * s;
            glass_button(pm, (cx, cy), r, s, pal, self.lift(hit), a);
            let icon = match cmd {
                Command::Previous => skip_icon(cx, cy, s, -1.0),
                Command::Next => skip_icon(cx, cy, s, 1.0),
                Command::PlayPause if c.playing => pause_icon(cx, cy, s),
                Command::PlayPause => play_icon(cx, cy, s),
                _ => None,
            };
            fill(pm, icon, pal.primary.alpha(a));
            if self.focus == Some(hit) {
                stroke(
                    pm,
                    PathBuilder::from_circle(cx, cy, r + 2.0 * s),
                    2.0 * s,
                    pal.focus_ring.alpha(a),
                );
            }
        }

        // With a source list to open, the line reads as a dropdown: a chevron, and a pill on hover, press or focus.
        let chevron = if self.has_sources() { 12.0 * s } else { 0.0 };
        self.credit.layout(t, CREDIT, s, text_w - chevron, 1);
        let cw = self.credit.width() + chevron;
        self.credit_w = cw / s;
        let (cx0, cy) = (x(EXPANDED_W / 2.0) - cw / 2.0, y(CREDIT_Y));
        let col = if self.hover == Some(Hit::Credit) { pal.primary } else { pal.secondary };
        if self.has_sources() {
            let pill = || rrect(cx0 - 10.0 * s, cy - 4.0 * s, cw + 20.0 * s, 22.0 * s, 11.0 * s);
            if self.pressed == Some(Hit::Credit) {
                fill(pm, pill(), pal.line_hover_bg.alpha(2.0 * a));
            } else if self.hover == Some(Hit::Credit) {
                fill(pm, pill(), pal.line_hover_bg.alpha(a));
            }
            if self.focus == Some(Hit::Credit) {
                stroke(pm, pill(), 2.0 * s, pal.focus_ring.alpha(a));
            }
            let (vx, vy) = (cx0 + cw - 4.0 * s, cy + CREDIT.line / 2.0 * s);
            let mut pb = PathBuilder::new();
            pb.move_to(vx - 3.5 * s, vy - 1.5 * s);
            pb.line_to(vx, vy + 2.0 * s);
            pb.line_to(vx + 3.5 * s, vy - 1.5 * s);
            stroke(pm, pb.finish(), 1.4 * s, col.alpha(a));
        }
        t.draw(pm, &self.credit, (cx0, cy), col.alpha(a), clip, None);
    }

    /// Hover, press and focus look of a menu or source list row.
    fn row_chrome(&self, pm: &mut Pixmap, hit: Hit, (rx, ry, rw): (f32, f32, f32), s: f32, a: f32, pal: Palette) {
        let row = || rrect(rx, ry, rw, MENU_ROW_H * s, MENU_ROW_R * s);
        if self.pressed == Some(hit) {
            fill(pm, row(), pal.line_hover_bg.alpha(2.0 * a));
        } else if self.hover == Some(hit) {
            fill(pm, row(), pal.line_hover_bg.alpha(a));
        }
        if self.focus == Some(hit) {
            stroke(pm, row(), 2.0 * s, pal.focus_ring.alpha(a));
        }
    }

    fn render_menu(&mut self, pm: &mut Pixmap, t: &mut Text, c: &Ctx, orig: (f32, f32), a: f32, pal: Palette) {
        let (eox, eoy) = orig;
        let s = c.scale;
        let clip = (eox, eoy, eox + MENU_W * s, eoy + MENU_H * s);
        let row_w = (MENU_W - 2.0 * MENU_PAD) * s;
        for (i, &(item, _)) in MENU.iter().enumerate() {
            let (rx, ry) = (eox + MENU_PAD * s, eoy + (MENU_PAD + i as f32 * MENU_ROW_H) * s);
            self.row_chrome(pm, Hit::Menu(item), (rx, ry, row_w), s, a, pal);
            let label = &mut self.menu_labels[i];
            label.layout(t, MENU_LABEL, s, row_w - 44.0 * s, 1);
            let ty = ry + (MENU_ROW_H - MENU_LABEL.line) / 2.0 * s;
            t.draw(pm, label, (rx + 12.0 * s, ty), pal.primary.alpha(a), clip, None);
            if c.menu_checked[i] {
                check_mark(pm, (rx + row_w - 20.0 * s, ry + MENU_ROW_H / 2.0 * s), s, pal.accent.alpha(a));
            }
        }
    }

    /// Source list: "Best match", then every source's lyrics best first, each tagged word- or line-timed.
    fn render_sources(&mut self, pm: &mut Pixmap, t: &mut Text, c: &Ctx, orig: (f32, f32), a: f32, pal: Palette) {
        let (eox, eoy) = orig;
        let s = c.scale;
        let (cols, rows, w, h) = self.sources_grid();
        let clip = (eox, eoy, eox + w * s, eoy + h * s);
        let row_w = (w - 2.0 * MENU_PAD) / cols as f32 * s;
        for i in 0..self.source_rows.len() {
            let (col, row) = (i / rows, i % rows);
            let (rx, ry) = (eox + MENU_PAD * s + col as f32 * row_w, eoy + (MENU_PAD + row as f32 * MENU_ROW_H) * s);
            self.row_chrome(pm, Hit::Source(i), (rx, ry, row_w), s, a, pal);
            let (name, tag) = &mut self.source_rows[i];
            // Tag left of the check mark, name in what is left.
            let tag_right = rx + row_w - 34.0 * s;
            tag.layout(t, SOURCE_TAG, s, 60.0 * s, 1);
            let tw = tag.width();
            name.layout(t, MENU_LABEL, s, (tag_right - tw - 8.0 * s - rx - 12.0 * s).max(1.0), 1);
            let ty = ry + (MENU_ROW_H - MENU_LABEL.line) / 2.0 * s;
            t.draw(pm, name, (rx + 12.0 * s, ty), pal.primary.alpha(a), clip, None);
            t.draw(pm, tag, (tag_right - tw, ty), pal.secondary.alpha(a), clip, None);
            if self.source_checked == i {
                check_mark(pm, (rx + row_w - 20.0 * s, ry + MENU_ROW_H / 2.0 * s), s, pal.accent.alpha(a));
            }
        }
    }

    /// Extra glass-button alpha while `hit` is pressed.
    fn lift(&self, hit: Hit) -> f32 {
        if self.pressed == Some(hit) {
            0.16
        } else {
            0.0
        }
    }
}

fn check_mark(pm: &mut Pixmap, (cx, cy): (f32, f32), s: f32, color: Rgba) {
    let mut pb = PathBuilder::new();
    pb.move_to(cx - 5.0 * s, cy);
    pb.line_to(cx - 1.5 * s, cy + 3.5 * s);
    pb.line_to(cx + 5.0 * s, cy - 4.0 * s);
    stroke(pm, pb.finish(), 2.0 * s, color);
}

fn box_y(win_h: f32, expand_up: bool, h: f32) -> f32 {
    if expand_up {
        (win_h - h).round().max(0.0)
    } else {
        0.0
    }
}

fn fmt_time(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

fn color(c: Rgba) -> Color {
    Color::from_rgba(c.0, c.1, c.2, c.3.clamp(0.0, 1.0)).unwrap_or(Color::WHITE)
}

/// Vertical linear gradient from `c.0` at `y.0` to `c.1` at `y.1`.
fn vgrad(y: (f32, f32), c: (Rgba, Rgba)) -> Shader<'static> {
    LinearGradient::new(
        Point::from_xy(0.0, y.0),
        Point::from_xy(0.0, y.1),
        vec![GradientStop::new(0.0, color(c.0)), GradientStop::new(1.0, color(c.1))],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(color(c.0)))
}

fn fill(pm: &mut Pixmap, path: Option<tiny_skia::Path>, c: Rgba) {
    let Some(path) = path else { return };
    let mut paint = Paint::default();
    paint.set_color(color(c));
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

fn stroke(pm: &mut Pixmap, path: Option<tiny_skia::Path>, width: f32, c: Rgba) {
    let Some(path) = path else { return };
    let mut paint = Paint::default();
    paint.set_color(color(c));
    let st = Stroke { width, ..Stroke::default() };
    pm.stroke_path(&path, &paint, &st, Transform::identity(), None);
}

/// Glass rim: a stroke that is brightest where the light hits the top edge.
fn rim(pm: &mut Pixmap, path: Option<tiny_skia::Path>, y: (f32, f32), c: (Rgba, Rgba), width: f32) {
    let Some(path) = path else { return };
    let paint = Paint { shader: vgrad(y, c), anti_alias: true, ..Paint::default() };
    pm.stroke_path(&path, &paint, &Stroke { width, ..Stroke::default() }, Transform::identity(), None);
}

/// Frosted glass in `path`: the blurred cover laid out over `art` (x, y, w, h) and tinted, or the theme gradient
/// without a cover, then the white sheen fading out over `sheen` (y0, y1). `a` fades all of it.
fn fill_glass(pm: &mut Pixmap, path: &tiny_skia::Path, art: (f32, f32, f32, f32), sheen: (f32, f32), c: &Ctx, pal: Palette, a: f32) {
    let (ox, oy, w, h) = art;
    let mut paint = Paint::default();
    match c.art_frost {
        Some(img) => {
            // Bilinear upscale of the tiny art reads as a heavy blur; it drifts slowly sideways so the glass feels alive.
            let k = (c.clock * std::f32::consts::TAU / 16.0).sin();
            let side = w.max(h) * 1.3;
            let sc = side / img.width().max(1) as f32;
            let (tx, ty) = (ox + (w - side) / 2.0 + k * 0.12 * w, oy + (h - side) / 2.0);
            paint.shader = Pattern::new(
                img.as_ref(),
                SpreadMode::Pad,
                FilterQuality::Bilinear,
                GLASS_A * a,
                Transform::from_scale(sc, sc).post_translate(tx, ty),
            );
            pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
            // SourceAtop keeps the glass alpha while tinting.
            paint.shader = Shader::SolidColor(color(pal.tint.alpha(a)));
            paint.blend_mode = BlendMode::SourceAtop;
        }
        None => paint.shader = vgrad((oy, oy + h), (pal.base.0.alpha(GLASS_A * a), pal.base.1.alpha(GLASS_A * a))),
    }
    pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    paint.blend_mode = BlendMode::SourceOver;
    let white = Rgba(1.0, 1.0, 1.0, pal.spec * a);
    paint.shader = vgrad(sheen, (white, white.alpha(0.0)));
    pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// Circular glass button: translucent white disc with a half-strength rim; `lift` adds press alpha.
fn glass_button(pm: &mut Pixmap, center: (f32, f32), r: f32, s: f32, pal: Palette, lift: f32, a: f32) {
    let (cx, cy) = center;
    fill(pm, PathBuilder::from_circle(cx, cy, r), Rgba(1.0, 1.0, 1.0, (pal.btn.3 + lift) * a));
    let edge = (pal.rim_top.alpha(0.5 * a), pal.rim_bot.alpha(0.5 * a));
    rim(pm, PathBuilder::from_circle(cx, cy, r - 0.5 * s), (cy - r, cy + r), edge, 1.0 * s);
}

fn draw_art(pm: &mut Pixmap, art: Option<&Pixmap>, rect: (f32, f32, f32), r: f32, a: f32, pal: Palette) {
    let (x, y, size) = rect;
    let Some(path) = rrect(x, y, size, size, r) else { return };
    let mut paint = Paint::default();
    match art {
        Some(img) => {
            let sx = size / img.width().max(1) as f32;
            let sy = size / img.height().max(1) as f32;
            paint.shader = Pattern::new(
                img.as_ref(),
                SpreadMode::Pad,
                FilterQuality::Bilinear,
                a,
                Transform::from_scale(sx, sy).post_translate(x, y),
            );
        }
        None => paint.set_color(color(pal.btn.alpha(a))),
    }
    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    let edge = (pal.rim_top.alpha(0.5 * a), pal.rim_bot.alpha(0.5 * a));
    rim(pm, rrect(x + 0.5, y + 0.5, size - 1.0, size - 1.0, (r - 0.5).max(0.0)), (y, y + size), edge, 1.0);
}

fn draw_bars(pm: &mut Pixmap, bars: [f32; 4], pos: (f32, f32), max_h: f32, s: f32, color: Rgba) {
    let (x, cy) = pos;
    for (i, v) in bars.into_iter().enumerate() {
        let h = (3.0 + v * (max_h - 3.0)) * s;
        fill(pm, rrect(x + i as f32 * 5.0 * s, cy - h / 2.0, 3.0 * s, h, 1.5 * s), color);
    }
}

fn tri(pb: &mut PathBuilder, p: [(f32, f32); 3]) {
    pb.move_to(p[0].0, p[0].1);
    pb.line_to(p[1].0, p[1].1);
    pb.line_to(p[2].0, p[2].1);
    pb.close();
}

/// Skip-back icon when `dir = -1.0`, skip-forward when `dir = 1.0`.
fn skip_icon(cx: f32, cy: f32, s: f32, dir: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    tri(&mut pb, [(cx - 5.0 * s * dir, cy - 6.0 * s), (cx - 5.0 * s * dir, cy + 6.0 * s), (cx + 5.0 * s * dir, cy)]);
    let bx = cx + 5.0 * s * dir;
    pb.push_rect(tiny_skia::Rect::from_ltrb(
        bx.min(bx + 2.0 * s * dir),
        cy - 6.0 * s,
        bx.max(bx + 2.0 * s * dir),
        cy + 6.0 * s,
    )?);
    pb.finish()
}

fn play_icon(cx: f32, cy: f32, s: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    tri(&mut pb, [(cx - 5.0 * s, cy - 7.0 * s), (cx - 5.0 * s, cy + 7.0 * s), (cx + 7.0 * s, cy)]);
    pb.finish()
}

fn pause_icon(cx: f32, cy: f32, s: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    for x0 in [cx - 6.0 * s, cx + 2.0 * s] {
        pb.push_rect(tiny_skia::Rect::from_xywh(x0, cy - 7.0 * s, 4.0 * s, 14.0 * s)?);
    }
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel_lum(rgb: [u8; 3]) -> f64 {
        let ch = |v: u8| {
            let c = v as f64 / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(rgb[0]) + 0.7152 * ch(rgb[1]) + 0.0722 * ch(rgb[2])
    }

    fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f64 {
        let (la, lb) = (rel_lum(a), rel_lum(b));
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn composite(fg: Rgba, bg: [u8; 3]) -> [u8; 3] {
        let a = fg.3.clamp(0.0, 1.0) as f64;
        let mix = |f: f32, b: u8| (f as f64 * 255.0 * a + b as f64 * (1.0 - a)).round() as u8;
        [mix(fg.0, bg[0]), mix(fg.1, bg[1]), mix(fg.2, bg[2])]
    }

    #[test]
    fn pill_height_and_compact_box_stay_stationary_across_expand_collapse() {
        assert_eq!(pill_height(8.0), PILL_H);
        assert_eq!(pill_height(11.0), 34.0);
        assert_eq!(pill_height(18.0), 46.0);

        // Verify compact art never overflows the semicircular pill cap (pad_l + r > pill_r).
        let r_pill = pill_height(11.0) / 2.0;
        assert!(COMPACT_PAD_L + compact_art_size(11.0) / 3.0 > r_pill);

        let now = Instant::now();
        let mut isl = Island::new(now);
        let win = (850, 310);
        let before_down = isl.compact_rect(win, 1.0, 425.0, false);
        let before_up = isl.compact_rect(win, 1.0, 425.0, true);
        isl.open(now, Panel::Card);
        assert_eq!(isl.compact_rect(win, 1.0, 425.0, false), before_down);
        assert_eq!(isl.compact_rect(win, 1.0, 425.0, true), before_up);
        isl.collapse(now + Duration::from_millis(200));
        assert_eq!(isl.compact_rect(win, 1.0, 425.0, false), before_down);
        assert_eq!(isl.compact_rect(win, 1.0, 425.0, true), before_up);
    }

    #[test]
    fn long_current_line_wraps_to_a_second_row() {
        let now = Instant::now();
        let mut t = Text::new();
        let mut isl = Island::new(now);
        let line_h = (11.0f32 * (96.0 / 72.0) * 1.35).round();
        isl.line.label.set("Short line");
        isl.fit_pill(&mut t, 1.0, 11.0, 500.0, now, false);
        assert_eq!((isl.line.label.lines(), isl.pill_h), (1, pill_height(11.0)));
        isl.line.label.set("Pretty girls that you gon' remember, know that you could never, nothing ever trigger me");
        isl.fit_pill(&mut t, 1.0, 11.0, 500.0, now, false);
        assert_eq!((isl.line.label.lines(), isl.pill_h), (2, pill_height(11.0) + line_h));
        assert!(isl.pill_w <= 500.0, "wraps instead of growing past the max width");

        // Mantra (JENNIE) at the user's 800 px max width, 10 pt: fits one row but is past half the max, so two balanced rows.
        isl.line.label.set("Pretty girls packed in a Defender, know I'ma defend her, never let her catch no stray");
        isl.fit_pill(&mut t, 1.0, 10.0, 800.0, now, false);
        assert_eq!(isl.line.label.lines(), 2);
        assert!(isl.pill_w < 400.0 + 40.0, "balanced rows keep the pill near half the max: {}", isl.pill_w);
        assert!(!isl.line.label.truncated());
        // Uneven word breaks (screenshot: "…through your e…") still fit two rows in full.
        isl.line.label.set("'Cause I love watching Christmas through your eyes");
        isl.fit_pill(&mut t, 1.0, 10.0, 800.0, now, false);
        assert_eq!(isl.line.label.lines(), 2);
        assert!(!isl.line.label.truncated());
        // Too long for two rows even at the max width: more rows, never cut off.
        isl.line.label.set(&"never let her catch no stray ".repeat(8));
        isl.fit_pill(&mut t, 1.0, 10.0, 400.0, now, false);
        assert!(isl.line.label.lines() > 2);
        assert!(!isl.line.label.truncated());
        assert_eq!(isl.pill_h, pill_height(10.0) + (isl.line.label.lines() - 1) as f32 * (10.0f32 * (96.0 / 72.0) * 1.35).round());
        // With the next row on, a long next line doesn't widen it back.
        isl.line.label.set("Pretty girls packed in a Defender, know I'ma defend her, never let her catch no stray");
        isl.rows = 2;
        isl.line_next.label.set("This that pretty girl mantra, she's that stunna, make you wanna swing both ways");
        isl.fit_pill(&mut t, 1.0, 10.0, 800.0, now, false);
        assert!(isl.pill_w < 400.0 + 40.0, "the next row stays within the wrapped width: {}", isl.pill_w);
        isl.rows = 1;
        // A line under half the max stays one row.
        isl.line.label.set("Pretty girls don't do drama");
        isl.fit_pill(&mut t, 1.0, 10.0, 800.0, now, false);
        assert_eq!((isl.line.label.lines(), isl.pill_h), (1, pill_height(10.0)));
    }

    #[test]
    fn hover_bubbles_sit_beside_the_pill_on_the_side_away_from_the_screen_edge() {
        let now = Instant::now();
        let mut isl = Island::new(now);
        let (win, anchor) = ((600, 400), 300.0);
        let mid_of = |isl: &Island, up| {
            let (x, y, w, h) = isl.compact_rect(win, 1.0, anchor, up);
            (x + w / 2.0, y, y + h)
        };
        let (mx, top, bottom) = mid_of(&isl, false);
        let below = (mx, bottom + BUBBLE_OFFSET + BUBBLE_R);
        assert_eq!(isl.bubble_at(win, 1.0, anchor, false, below), None, "hidden until hovered");
        isl.show_bubbles(true, now);
        assert_eq!(isl.bubble_at(win, 1.0, anchor, false, below), Some(Command::PlayPause));
        let step = 2.0 * BUBBLE_R + BUBBLE_GAP;
        assert_eq!(isl.bubble_at(win, 1.0, anchor, false, (mx - step, below.1)), Some(Command::Previous));
        assert_eq!(isl.bubble_at(win, 1.0, anchor, false, (mx + step, below.1)), Some(Command::Next));
        assert_eq!(isl.bubble_at(win, 1.0, anchor, false, (mx, top - BUBBLE_OFFSET - BUBBLE_R)), None, "not above a top pill");
        // The input/redraw box spans the pill, the gap and the row.
        let (_, by, _, bh) = isl.bounds(win, 1.0, anchor, false, now);
        assert!(by as f32 <= top && (by + bh as i32) as f32 >= below.1 + BUBBLE_R);
        // A pill low on the screen grows upward: the row goes above it.
        let (mx, top, _) = mid_of(&isl, true);
        assert_eq!(isl.bubble_at(win, 1.0, anchor, true, (mx, top - BUBBLE_OFFSET - BUBBLE_R)), Some(Command::PlayPause));
        // Left and right thirds: the row is flush with the pill's fixed edge, whatever the pill's width.
        let row_w = 6.0 * BUBBLE_R + 2.0 * BUBBLE_GAP;
        let (wide, anchor) = ((1400, 400), 700.0);
        for (align, w) in [(0.0, 300.0), (0.0, 420.0), (1.0, 300.0), (1.0, 420.0)] {
            isl.align = align;
            isl.pill_w = w;
            let (px, _, pw, _) = isl.compact_rect(wide, 1.0, anchor, false);
            let c = isl.bubble_centers(wide, 1.0, anchor, false);
            let (l, r) = (c[0].0 - BUBBLE_R, c[2].0 + BUBBLE_R);
            assert!((r - l - row_w).abs() < 0.01);
            if align == 0.0 {
                assert!((l - px).abs() < 0.01 && (l - anchor).abs() < 0.01, "left edge pinned");
            } else {
                assert!((r - (px + pw)).abs() < 0.01 && (r - anchor).abs() < 0.01, "right edge pinned");
            }
        }
        isl.open(now, Panel::Card);
        assert_eq!(isl.bubble_at(win, 1.0, anchor, true, (mx, top - BUBBLE_OFFSET - BUBBLE_R)), None, "never on the card");
    }

    #[test]
    fn two_row_pill_drops_an_empty_next_row() {
        let mut isl = Island::new(Instant::now());
        isl.rows = 2;
        isl.line.label.set("Pretty girls don't do drama");
        isl.line_next.label.set("This that pretty girl mantra");
        assert!(isl.shows_next_row());
        isl.line_next.label.set(" ");
        assert!(!isl.shows_next_row(), "last line, or a title without artist: nothing under it");
        isl.rows = 1;
        assert!(!isl.shows_next_row(), "one-row pill: no next lyric");
        (isl.title_text, isl.artist_text) = ("Mantra".into(), "JENNIE".into());
        isl.line.label.set("Mantra");
        isl.line_next.label.set("JENNIE");
        assert!(isl.shows_next_row(), "artist under the title, also on a one-row pill");
        let mut t = Text::new();
        isl.fit_pill(&mut t, 1.0, 11.0, 800.0, Instant::now(), false);
        assert_eq!(isl.pill_h, pill_height_rows(11.0, 2), "the one-row pill grows a row for the artist");
    }

    #[test]
    fn multi_row_pill_resizes_on_the_edge_it_grows_from() {
        let side = side_row_height(11.0);
        assert_eq!(pill_height_rows(11.0, 1), pill_height(11.0));
        assert_eq!(pill_height_rows(11.0, 2), pill_height(11.0) + side);
        assert_eq!(pill_height_rows(11.0, 9), pill_height_rows(11.0, 2), "two rows at most");

        let now = Instant::now();
        let mut isl = Island::new(now);
        isl.pill_w = 300.0;
        isl.pill_h = pill_height_rows(11.0, 2);
        let win = (850, 310);
        let edge = |isl: &Island, up: bool, y: f32| isl.on_resize_edge(win, 1.0, 425.0, up, (425.0, y));
        let (_, y, _, h) = isl.compact_rect(win, 1.0, 425.0, false);
        assert!(edge(&isl, false, y + h - 2.0), "grows down: the bottom edge resizes");
        assert!(!edge(&isl, false, y + 2.0));
        assert!(!edge(&isl, false, y + h / 2.0), "the body moves the pill");
        let (_, uy, _, uh) = isl.compact_rect(win, 1.0, 425.0, true);
        assert_eq!(uy + uh, 310.0, "grows up from a fixed bottom edge");
        assert!(edge(&isl, true, uy + 2.0), "grows up: the top edge resizes");
        assert!(!edge(&isl, true, uy + uh - 2.0));
        isl.open(now, Panel::Card);
        assert!(!edge(&isl, false, y + h - 2.0), "the card doesn't resize");
    }

    #[test]
    fn glass_text_keeps_wcag_aa_on_any_cover_and_desktop() {
        let steps = [0u8, 51, 102, 153, 204, 255];
        let covers: Vec<[u8; 3]> = steps.iter().flat_map(|&r| steps.map(|g| steps.map(|b| [r, g, b]))).flatten().collect();
        let rgb = |c: Rgba| [c.0, c.1, c.2].map(|v| (v * 255.0).round() as u8);
        let glass = |c: [u8; 3]| Rgba::rgba8(c[0], c[1], c[2], GLASS_A);
        for light in [false, true] {
            for art in [false, true] {
                let pal = Palette::for_theme(light, art);
                let fills: Vec<[u8; 3]> = if art {
                    covers.iter().map(|&c| composite(pal.tint, tone_art(c, light))).collect()
                } else {
                    vec![rgb(pal.base.0), rgb(pal.base.1)]
                };
                for fill in fills {
                    // Worst-case desktops behind the translucent glass, with and without the specular highlight.
                    for desk in [[0, 0, 0], [255, 255, 255]] {
                        for spec in [0.0, pal.spec] {
                            let bg = composite(Rgba(1.0, 1.0, 1.0, spec), composite(glass(fill), desk));
                            let ratio = |fg: Rgba| contrast_ratio(composite(fg, bg), bg);
                            let at = format!("{fill:?} over {desk:?}, spec {spec} (light={light}, art={art})");
                            assert!(ratio(pal.primary) >= 6.0, "primary {at}");
                            assert!(ratio(pal.secondary) >= 4.5, "secondary {at}");
                            assert!(ratio(pal.karaoke_base) >= 4.5, "karaoke base {at}");
                            assert!(ratio(pal.focus_ring) >= 3.0, "focus ring {at}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn hit_at_respects_expanded_state_and_44px_targets() {
        let now = Instant::now();
        let mut isl = Island::new(now);
        isl.prev.set("Earlier line");
        isl.next.set("Upcoming line");

        let mid = EXPANDED_W / 2.0;
        assert_eq!(isl.hit_at(mid, BUTTON_Y, true, true, true), None);
        assert_eq!(isl.hit_at(mid, 193.0, true, true, true), None);

        isl.open(now, Panel::Card);
        assert_eq!(isl.hit_at(mid - 64.0, BUTTON_Y, true, true, true), Some(Hit::Button(Command::Previous)));
        assert_eq!(isl.hit_at(mid, BUTTON_Y, true, true, true), Some(Hit::Button(Command::PlayPause)));
        assert_eq!(isl.hit_at(mid + 64.0, BUTTON_Y, true, true, true), Some(Hit::Button(Command::Next)));
        assert_eq!(isl.hit_at(mid + 21.5, BUTTON_Y, true, true, true), Some(Hit::Button(Command::PlayPause)));
        assert_eq!(isl.hit_at(mid - 32.0, BUTTON_Y, true, true, true), None);

        assert_eq!(isl.hit_at(mid, 193.0, true, true, true), Some(Hit::Progress));
        assert_eq!(isl.hit_at(mid, 193.0, true, true, false), None);

        assert_eq!(isl.hit_at(mid, 92.0, true, true, true), Some(Hit::PrevLine));
        assert_eq!(isl.hit_at(mid, 92.0, false, true, true), None);
        assert_eq!(isl.hit_at(mid, 164.0, true, true, true), Some(Hit::NextLine));
        assert_eq!(isl.hit_at(mid, 164.0, true, false, true), None);
    }

    #[test]
    fn progress_frac_clamps_and_maps_track_bounds() {
        let isl = Island::new(Instant::now());
        assert_eq!(isl.progress_frac(0.0), 0.0);
        assert_eq!(isl.progress_frac(62.0), 0.0);
        assert!((isl.progress_frac(EXPANDED_W / 2.0) - 0.5).abs() < 1e-6);
        assert_eq!(isl.progress_frac(EXPANDED_W - 62.0), 1.0);
        assert_eq!(isl.progress_frac(EXPANDED_W), 1.0);
    }

    #[test]
    fn move_focus_cycles_forward_backward_and_clears_on_collapse() {
        let now = Instant::now();
        let mut isl = Island::new(now);
        isl.open(now, Panel::Card);

        let all = [
            Hit::PrevLine,
            Hit::NextLine,
            Hit::Progress,
            Hit::Button(Command::Previous),
            Hit::Button(Command::PlayPause),
            Hit::Button(Command::Next),
        ];
        for expected in all {
            isl.move_focus(false, true, true, true);
            assert_eq!(isl.focus, Some(expected));
        }
        isl.move_focus(false, true, true, true);
        assert_eq!(isl.focus, Some(Hit::PrevLine));

        isl.move_focus(true, true, true, true);
        assert_eq!(isl.focus, Some(Hit::Button(Command::Next)));

        isl.collapse(now);
        assert_eq!(isl.focus, None);
    }

    #[test]
    fn shapes_grow_away_from_the_aligned_pill_edge_and_menu_rows_hit() {
        let now = Instant::now();
        let mut isl = Island::new(now);
        let win = (850, 310);
        let ax = 425.0;
        for (align, card_x) in [(0.0, ax), (0.5, ax - EXPANDED_W / 2.0), (1.0, ax - EXPANDED_W)] {
            isl.align = align;
            assert_eq!(isl.expanded_origin(win, 1.0, ax, false).0, card_x.round(), "align {align}");
            // A wider lyric line only grows the pill away from its fixed edge.
            for pw in [PILL_MIN_W, 400.0] {
                isl.pill_w = pw;
                assert_eq!(isl.compact_rect(win, 1.0, ax, false).0, (ax - pw * align).round(), "align {align} w {pw}");
            }
        }

        isl.open(now, Panel::Menu);
        let first = MENU_PAD + MENU_ROW_H / 2.0;
        assert_eq!(isl.hit_at(MENU_W / 2.0, first, true, true, true), Some(Hit::Menu(MenuItem::Hide)));
        let last = MENU_PAD + MENU_ROW_H * (MENU.len() as f32 - 0.5);
        assert_eq!(isl.hit_at(MENU_W / 2.0, last, true, true, true), Some(Hit::Menu(MenuItem::Quit)));
        assert_eq!(isl.hit_at(MENU_W / 2.0, MENU_H - 2.0, true, true, true), None);
        assert_eq!(isl.hit_at(MENU_W + 4.0, first, true, true, true), None);

        // Open, the corner is concentric with the rows for any pill height (font size, two rows); at the pill's
        // height it is the pill's round end.
        for pill_h in [PILL_H, 54.0, 80.0] {
            isl.pill_h = pill_h;
            assert_eq!(isl.list_corner(MENU_H), MENU_ROW_R + MENU_PAD, "pill {pill_h}");
            assert_eq!(isl.list_corner(pill_h), pill_h / 2.0);
        }
    }

    #[test]
    fn source_list_fits_the_canvas_and_rows_hit() {
        use crate::model::{Lyrics, LyricsSet};
        use std::sync::Arc;
        let now = Instant::now();
        let mut isl = Island::new(now);
        let set = |n: usize, pinned: Option<usize>| LyricsSet {
            all: (0..n).map(|i| Arc::new(Lyrics { lines: Vec::new(), source: format!("s{i}") })).collect(),
            shown: pinned.unwrap_or(0),
            pinned: pinned.is_some(),
        };
        let row_y = |r: usize| MENU_PAD + MENU_ROW_H * (r as f32 + 0.5);

        // No lyrics: the card's source line is plain text.
        isl.open(now, Panel::Card);
        assert_eq!(isl.hit_at(EXPANDED_W / 2.0, CREDIT_Y + 7.0, true, true, true), None);
        isl.set_sources(Some(&set(3, Some(1))), now);
        assert_eq!(isl.hit_at(EXPANDED_W / 2.0, CREDIT_Y + 7.0, true, true, true), Some(Hit::Credit));
        assert_eq!(isl.source_checked, 2, "the pick is checked, after the best match row");

        // Up to a column of rows: one column; row 0 is the best match.
        isl.open(now, Panel::Sources);
        assert_eq!(isl.card_size(), (SOURCES_W, MENU_PAD * 2.0 + MENU_ROW_H * 4.0));
        assert_eq!(isl.hit_at(SOURCES_W / 2.0, row_y(0), true, true, true), Some(Hit::Source(0)));
        assert_eq!(isl.hit_at(SOURCES_W / 2.0, row_y(3), true, true, true), Some(Hit::Source(3)));
        assert_eq!(isl.hit_at(SOURCES_W / 2.0, row_y(4), true, true, true), None);

        // All twelve sources and the best match: two columns, still inside the card's height.
        isl.set_sources(Some(&set(12, None)), now);
        assert_eq!(isl.source_checked, 0, "no pick: the best match is checked");
        let (w, h) = isl.card_size();
        assert!(w <= EXPANDED_W && h <= EXPANDED_H, "{w}x{h}");
        let rows = (13usize).div_ceil(2);
        assert_eq!(isl.hit_at(MENU_PAD + 4.0, row_y(rows - 1), true, true, true), Some(Hit::Source(rows - 1)));
        assert_eq!(isl.hit_at(w - MENU_PAD - 4.0, row_y(0), true, true, true), Some(Hit::Source(rows)));
        assert_eq!(isl.hit_at(w - MENU_PAD - 4.0, row_y(rows - 1), true, true, true), None, "13 rows: last cell empty");

        // A new song while the list is open: back to the card.
        isl.set_sources(None, now);
        assert_eq!(isl.panel, Panel::Card);
        assert!(!isl.has_sources());
    }
}
