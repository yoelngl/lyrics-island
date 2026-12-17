//! Companion settings panel for Lyrics Island.
//!
//! Liquid glass, iOS Settings-like: the whole window is a rounded (28) translucent glass panel over a
//! serene blue/white gradient with a soft top-left bloom, specular sheen and top-lit rim. Sections are
//! inset frosted cards (18) with left-inset hairline dividers; controls are pill glass buttons, iOS
//! switches, pill segments and steppers, rounded (12) text fields. One blue accent for switch-on, caret,
//! selected segment and the 2px focus ring; text keeps WCAG AA over any desktop (see contrast test).
//! Below 460 logical px labels stack above full-width controls so narrow windows never clip.

use std::path::{Path, PathBuf};

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LinearGradient, Mask, Paint, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, Shader, SpreadMode, Stroke, Transform,
};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

use super::rrect;
use super::text::{style, Clip, Label, Rgba, Style, Text};
use crate::config::{Config, Hotkeys};
use crate::hotkeys::format_shortcut;
use crate::media::players::{self, Seen};
use crate::model::{PlayerChoice, PlayerEntry, Theme, UiAction};

pub mod popup;

pub const DEFAULT_W: f32 = 420.0;
pub const DEFAULT_H: f32 = 746.0;
pub const MIN_W: f32 = 360.0;
pub const MIN_H: f32 = 560.0;

const HEADER_H: f32 = 84.0;
const NARROW_W: f32 = 460.0;
const SCROLL_MARGIN: f32 = 18.0;
/// Space above a section heading, and the heading's own block (text + gap to its card).
const SECTION_GAP: f32 = 28.0;
const SECTION_HEAD_H: f32 = 30.0;
const R_WINDOW: f32 = 28.0;
const R_CARD: f32 = 18.0;
/// Buttons, selectors, steppers and segments are 36 high: fully round pills.
const R_PILL: f32 = 18.0;
const R_INPUT: f32 = 12.0;
/// Window glass opacity: slightly see-through, still AA for all text over a white or black desktop.
const GLASS_A: f32 = 0.92;

const HEADER_TITLE: Style = style(28.0, 34.0, 700);
const HEADER_SUB: Style = style(12.5, 16.0, 400);
const SECTION_HEAD: Style = style(13.0, 18.0, 600);
const ROW_TITLE: Style = style(14.0, 18.0, 500);
const ROW_SUB: Style = style(12.5, 16.5, 400);
const CTRL_TEXT: Style = style(13.0, 17.0, 500);
const INPUT_TEXT: Style = style(13.0, 17.0, 400);
const VALUE_TEXT: Style = style(13.5, 18.0, 500);

const HOTKEY_LABELS: [&str; 7] = [
    "Show or hide island",
    "Toggle click-through",
    "Play or pause",
    "Lyrics 250 ms earlier",
    "Lyrics 250 ms later",
    "Reset lyrics offset",
    "Reset island placement",
];

const LRC_EMPTY_STATE: &str = "No extra folders configured. Local .lrc files next to audio files load automatically; add a folder below to search Artist - Title.lrc.";
const CAPTURE_PROMPT: &str = "Press keys... (Esc cancel, Backspace disable)";
const POS_RESET_STATUS: &str = "Status: Window positions reset to defaults";
const PLAYERS_INTRO: &str = "Lyrics show for the apps and websites switched on. Higher in the list wins when several play.";
const PLAYER_PLACEHOLDER: &str = "App name, e.g. VLC";
const PLAYER_HINT_SUB: &str = "Running now, not followed";
/// About rows: (title, subtitle, subtitle line budget).
const ABOUT_ROWS: [(&str, &str, usize); 3] = [
    ("Lyrics Island", concat!("Version ", env!("CARGO_PKG_VERSION")), 1),
    ("Created by yoelngl", "github.com/yoelngl/lyrics-island · MIT License", 1),
    (
        "Lyrics provided by",
        "LRCLIB, Lyrics+, BetterLyrics, Boidu, LiMusic, lrc.red, Kugou, NetEase Cloud Music, QQ Music, LastWave and lrc mux",
        2,
    ),
];

fn lrc_placeholder() -> &'static str {
    if cfg!(windows) {
        "C:\\Music\\Lyrics"
    } else {
        "/path/to/lyrics"
    }
}

#[derive(Clone, Copy)]
struct Palette {
    /// Window glass gradient, glass alpha included.
    bg_top: Rgba,
    bg_bottom: Rgba,
    /// Soft top-left light bloom and the specular sheen over the top 45%.
    bloom: Rgba,
    specular: Rgba,
    /// Top-lit rim just inside glass edges (top -> bottom) and the outer separating hairline.
    rim_top: Rgba,
    rim_bottom: Rgba,
    hairline: Rgba,
    input_rgba: Rgba,
    /// Frosted section card.
    card_rgba: Rgba,
    /// Resting glass fill of buttons, steppers and selectors.
    ctrl_rgba: Rgba,
    hover_rgba: Rgba,
    seg_track: Rgba,
    /// Selected theme segment.
    seg_active: Rgba,
    divider: Rgba,
    switch_off_bg: Rgba,
    text_primary: Rgba,
    text_secondary: Rgba,
    accent: Rgba,
    /// Accent used for text (selected segment): AA on its glass.
    accent_text: Rgba,
    error: Rgba,
    success: Rgba,
    scrollbar: Rgba,
}

const WHITE: Rgba = Rgba(1.0, 1.0, 1.0, 1.0);

impl Palette {
    fn dark() -> Self {
        Self {
            bg_top: Rgba::rgba8(0x1C, 0x2C, 0x4C, GLASS_A),
            bg_bottom: Rgba::rgba8(0x0E, 0x18, 0x30, GLASS_A),
            // Bloom, sheen and control fills sit below the shared glass tokens: on a 746px-tall pane the
            // full-strength values push light text under 4.5:1 when a white desktop shows through.
            bloom: Rgba::rgba8(0x9C, 0xC2, 0xFF, 0.05),
            specular: WHITE.alpha(0.06),
            rim_top: WHITE.alpha(0.35),
            rim_bottom: WHITE.alpha(0.08),
            hairline: Rgba::rgba8(0, 0, 0, 0.35),
            input_rgba: Rgba::rgba8(0x06, 0x0E, 0x22, 0.35),
            card_rgba: WHITE.alpha(0.07),
            ctrl_rgba: WHITE.alpha(0.08),
            hover_rgba: WHITE.alpha(0.13),
            seg_track: Rgba::rgba8(0x06, 0x0E, 0x22, 0.30),
            seg_active: WHITE.alpha(0.12),
            divider: WHITE.alpha(0.10),
            switch_off_bg: WHITE.alpha(0.18),
            text_primary: Rgba::rgba8(0xF2, 0xF6, 0xFF, 1.0),
            text_secondary: Rgba::rgba8(220, 230, 250, 0.90),
            accent: Rgba::rgba8(0x7F, 0xB2, 0xFF, 1.0),
            accent_text: Rgba::rgba8(0xC8, 0xDE, 0xFF, 1.0),
            error: Rgba::rgba8(0xFF, 0xD0, 0xD0, 1.0),
            success: Rgba::rgba8(0xA8, 0xF0, 0xC4, 1.0),
            scrollbar: WHITE.alpha(0.28),
        }
    }

    fn light() -> Self {
        Self {
            bg_top: Rgba::rgba8(0xF4, 0xF8, 0xFF, GLASS_A),
            bg_bottom: Rgba::rgba8(0xDC, 0xE8, 0xFA, GLASS_A),
            bloom: WHITE.alpha(0.30),
            specular: WHITE.alpha(0.45),
            rim_top: WHITE.alpha(0.85),
            rim_bottom: WHITE.alpha(0.25),
            hairline: Rgba::rgba8(20, 40, 80, 0.10),
            input_rgba: WHITE.alpha(0.80),
            card_rgba: WHITE.alpha(0.62),
            ctrl_rgba: WHITE.alpha(0.30),
            hover_rgba: WHITE.alpha(0.38),
            seg_track: Rgba::rgba8(11, 26, 51, 0.07),
            seg_active: WHITE.alpha(0.95),
            divider: Rgba::rgba8(11, 26, 51, 0.10),
            switch_off_bg: Rgba::rgba8(11, 26, 51, 0.14),
            text_primary: Rgba::rgba8(0x0B, 0x1A, 0x33, 1.0),
            text_secondary: Rgba::rgba8(11, 26, 51, 0.68),
            accent: Rgba::rgba8(0x3A, 0x7B, 0xEA, 1.0),
            accent_text: Rgba::rgba8(0x2A, 0x64, 0xCC, 1.0),
            error: Rgba::rgba8(0xB9, 0x1C, 0x1C, 1.0),
            success: Rgba::rgba8(0x15, 0x75, 0x38, 1.0),
            scrollbar: Rgba::rgba8(11, 26, 51, 0.25),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RectL {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectL {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    fn inflate(&self, d: f32) -> Self {
        Self { x: self.x - d, y: self.y - d, w: self.w + 2.0 * d, h: self.h + 2.0 * d }
    }

    fn scaled(&self, scale: f32, dy: f32) -> Self {
        Self {
            x: self.x * scale,
            y: (self.y + dy) * scale,
            w: self.w * scale,
            h: self.h * scale,
        }
    }

    #[cfg(test)]
    fn intersects(&self, other: &Self) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlId {
    Close,
    ThemeSystem,
    ThemeDark,
    ThemeLight,
    ToggleIsland,
    ToggleKaraoke,
    ToggleClickThrough,
    MaxWidthDec,
    MaxWidthInc,
    CompactFontDec,
    CompactFontInc,
    ResetPositions,
    OpenUpdate,
    OffsetReset,
    OffsetM250,
    OffsetM50,
    OffsetP50,
    OffsetP250,
    MediaSource,
    ToggleAutostart,
    TogglePlayer(usize),
    /// Custom entries only; built-ins can just be switched off.
    RemovePlayer(usize),
    /// Index into the detected `Settings::players`.
    AddPlayerHint(usize),
    PlayerInput,
    AddPlayer,
    RemoveLrcDir(usize),
    LrcInput,
    AddLrcDir,
    Hotkey(usize),
    RestoreHotkeys,
}

#[derive(Clone, Copy, Debug)]
struct ControlBox {
    id: ControlId,
    in_header: bool,
    vis: RectL,
    hit: RectL,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Feedback {
    Status(String),
    Error(String),
}

struct LabelPool {
    items: Vec<Label>,
    used: usize,
}

impl LabelPool {
    fn new() -> Self {
        Self { items: Vec::new(), used: 0 }
    }

    fn begin(&mut self) {
        self.used = 0;
    }

    fn next(&mut self, text: &str) -> &mut Label {
        if self.used == self.items.len() {
            self.items.push(Label::new());
        }
        let lbl = &mut self.items[self.used];
        self.used += 1;
        lbl.set(text);
        lbl
    }
}

/// Deterministic geometry for both hit-testing and rendering at a given logical window width.
struct Layout {
    narrow: bool,
    pad_x: f32,
    card_w: f32,
    inner_x: f32,
    inner_w: f32,
    content_h: f32,
    controls: Vec<ControlBox>,

    sec_appearance_y: f32,
    theme_label_y: f32,
    /// Track behind the three theme segments.
    theme_track: RectL,

    app_card: RectL,
    row_island_y: f32,
    row_karaoke_y: f32,
    row_click_y: f32,
    row_click_h: f32,
    row_max_w_y: f32,
    max_w_val: RectL,
    row_cfont_y: f32,
    cfont_val: RectL,
    row_pos_y: f32,
    row_pos_h: f32,

    sec_timing_y: f32,
    timing_card: RectL,
    row_offset_y: f32,
    row_offset_h: f32,
    offset_readout_pos: (f32, f32),
    row_media_y: f32,
    row_media_h: f32,
    row_autostart_y: f32,
    row_autostart_h: f32,

    sec_players_y: f32,
    players_card: RectL,
    players_intro_y: f32,
    player_rows: Vec<(f32, f32)>,
    /// (index into `Settings::players`, row y, row h).
    player_hint_rows: Vec<(usize, f32, f32)>,
    players_form_y: f32,
    players_feedback_y: Option<f32>,

    sec_lrc_y: f32,
    lrc_card: RectL,
    lrc_empty_rect: Option<RectL>,
    lrc_dir_rows: Vec<(f32, f32)>,
    lrc_form_y: f32,
    lrc_feedback_y: Option<f32>,

    sec_hotkeys_y: f32,
    hotkeys_card: RectL,
    hotkey_rows: [(f32, f32); HOTKEY_LABELS.len()],
    restore_row_y: f32,

    sec_about_y: f32,
    about_card: RectL,
    about_rows: [(f32, f32); 3],
}

impl Layout {
    fn max_scroll(&self, win_h: f32) -> f32 {
        let body_h = (win_h - HEADER_H).max(1.0);
        (self.content_h - body_h).max(0.0)
    }

    fn find(&self, id: ControlId) -> Option<&ControlBox> {
        self.controls.iter().find(|c| c.id == id)
    }
}

pub struct Settings {
    cfg: Config,
    autostart: bool,
    players: Vec<PlayerChoice>,
    status_line: String,
    hotkey_errors: Vec<(usize, String)>,
    autostart_error: Option<String>,
    recording_hotkey: Option<usize>,

    scroll_y: f32,
    last_win_w: f32,
    hover: Option<ControlId>,
    focus: Option<ControlId>,

    folder_input: String,
    lrc_feedback: Option<Feedback>,
    player_input: String,
    players_feedback: Option<Feedback>,
    positions_status: Option<String>,
    media_status: Option<String>,
    hotkey_status: Option<String>,
    /// Newer released version found by the update check.
    pub update: Option<String>,
    /// Download/install progress of that update, shown on the version row (Settings never opens the popup).
    pub update_phase: Option<popup::Phase>,

    labels: LabelPool,
}

impl Settings {
    pub fn new(cfg: &crate::config::Config, autostart: bool) -> Self {
        Self {
            cfg: cfg.clone(),
            autostart,
            players: Vec::new(),
            status_line: "No active media player".into(),
            hotkey_errors: Vec::new(),
            autostart_error: None,
            recording_hotkey: None,
            scroll_y: 0.0,
            last_win_w: DEFAULT_W,
            hover: None,
            focus: None,
            folder_input: String::new(),
            lrc_feedback: None,
            player_input: String::new(),
            players_feedback: None,
            positions_status: None,
            media_status: None,
            hotkey_status: None,
            update: None,
            update_phase: None,
            labels: LabelPool::new(),
        }
    }

    pub fn sync(&mut self, cfg: &crate::config::Config, autostart: bool) {
        self.cfg = cfg.clone();
        self.autostart = autostart;
    }

    pub fn set_players(&mut self, players: Vec<PlayerChoice>) {
        self.players = players;
        if !self.players.is_empty() {
            self.media_status = None;
        }
    }

    pub fn set_status_line(&mut self, summary: &str) {
        let trimmed = summary.trim();
        self.status_line.clear();
        if trimmed.is_empty() {
            self.status_line.push_str("No active media player");
        } else {
            self.status_line.push_str(trimmed);
        }
    }

    pub fn set_hotkey_errors(&mut self, errs: Vec<(usize, String)>) {
        self.hotkey_errors = errs;
    }

    pub fn set_autostart_error(&mut self, err: Option<String>) {
        self.autostart_error = err;
    }

    pub fn is_recording_hotkey(&self) -> bool {
        self.recording_hotkey.is_some()
    }

    /// Logical px coordinates. True when pressing in the top header bar outside the Close button.
    pub fn is_drag_header(&self, x: f32, y: f32, win_w: f32) -> bool {
        let w = sanitize_w(win_w);
        (0.0..w).contains(&x) && (0.0..HEADER_H).contains(&y) && !close_hit_rect(w).contains(x, y)
    }

    pub fn on_cursor_move(&mut self, x: f32, y: f32, win_w: f32, win_h: f32) -> bool {
        if win_w.is_finite() && win_w > 0.0 {
            self.last_win_w = win_w;
        }
        let layout = self.compute_layout(self.last_win_w);
        self.scroll_y = self.scroll_y.clamp(0.0, layout.max_scroll(win_h));
        let next_hover = self.hit_test(&layout, x, y, self.last_win_w, win_h);
        if self.hover != next_hover {
            self.hover = next_hover;
            true
        } else {
            false
        }
    }

    pub fn on_mouse_wheel(&mut self, dy_logical: f32, win_h: f32) -> bool {
        if !dy_logical.is_finite() {
            return false;
        }
        let layout = self.compute_layout(self.last_win_w);
        let max_scroll = layout.max_scroll(win_h);
        let next = (self.scroll_y - dy_logical).clamp(0.0, max_scroll);
        if (next - self.scroll_y).abs() > 0.01 {
            self.scroll_y = next;
            true
        } else {
            false
        }
    }

    /// Returns `(actions, close_requested, redraw_needed)`.
    pub fn on_mouse_down(
        &mut self,
        x: f32,
        y: f32,
        win_w: f32,
        win_h: f32,
    ) -> (Vec<UiAction>, bool, bool) {
        if win_w.is_finite() && win_w > 0.0 {
            self.last_win_w = win_w;
        }
        let layout = self.compute_layout(self.last_win_w);
        self.scroll_y = self.scroll_y.clamp(0.0, layout.max_scroll(win_h));

        let hit = self.hit_test(&layout, x, y, self.last_win_w, win_h);
        self.hover = hit;

        // Clicking anywhere outside the active shortcut capture cancels recording cleanly.
        if let Some(rec_idx) = self.recording_hotkey {
            if hit != Some(ControlId::Hotkey(rec_idx)) {
                self.recording_hotkey = None;
                if hit.is_none() {
                    return (Vec::new(), false, true);
                }
            }
        }

        let Some(id) = hit else {
            let had_input_focus = self.text_input_focused();
            if had_input_focus {
                self.focus = None;
            }
            return (Vec::new(), false, had_input_focus);
        };

        self.focus = Some(id);
        self.activate_control(id, win_h)
    }

    /// Returns `(actions, close_requested, redraw_needed)`.
    pub fn on_key(
        &mut self,
        event: &KeyEvent,
        mods: ModifiersState,
        win_h: f32,
    ) -> (Vec<UiAction>, bool, bool) {
        self.handle_key(
            event.state,
            &event.logical_key,
            event.physical_key,
            event.text.as_deref(),
            mods,
            win_h,
        )
    }

    pub fn render(&mut self, pm: &mut Pixmap, t: &mut Text, scale: f32, light: bool) {
        if pm.width() == 0 || pm.height() == 0 {
            return;
        }
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let win_w = pm.width() as f32 / scale;
        let win_h = pm.height() as f32 / scale;
        self.last_win_w = win_w;

        let pal = if light { Palette::light() } else { Palette::dark() };
        let (pw, ph) = (pm.width() as f32, pm.height() as f32);
        paint_window_glass(pm, &pal, pw, ph);

        let layout = self.compute_layout(win_w);
        let max_scroll = layout.max_scroll(win_h);
        self.scroll_y = self.scroll_y.clamp(0.0, max_scroll);

        let header_h_px = (HEADER_H * scale).round();
        let body_clip: Clip = (0.0, header_h_px, pw, ph);
        let dy = HEADER_H - self.scroll_y;

        let mut body_mask = Mask::new(pm.width(), pm.height());
        if let Some(m) = body_mask.as_mut() {
            if let Some(rect) = Rect::from_ltrb(0.0, header_h_px, pw, ph) {
                let mut pb = PathBuilder::new();
                pb.push_rect(rect);
                if let Some(path) = pb.finish() {
                    m.fill_path(&path, FillRule::Winding, false, Transform::identity());
                }
            }
        }
        let mask_ref = body_mask.as_ref();

        self.labels.begin();

        self.render_appearance(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);
        self.render_timing(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);
        self.render_players(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);
        self.render_lrc_dirs(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);
        self.render_hotkeys(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);
        self.render_about(pm, t, &pal, &layout, scale, dy, body_clip, mask_ref);

        // Scrollbar thumb on the right edge when content exceeds the body viewport.
        let body_h = (win_h - HEADER_H).max(1.0);
        if layout.content_h > body_h + 0.5 {
            // Stop above the rounded bottom corner so the thumb is never clipped by it.
            let track_h = (body_h - 6.0 - R_WINDOW).max(20.0);
            let thumb_h = ((body_h / layout.content_h) * track_h).clamp(28.0, track_h);
            let frac = if max_scroll > 0.0 { (self.scroll_y / max_scroll).clamp(0.0, 1.0) } else { 0.0 };
            let thumb_y = HEADER_H + 6.0 + frac * (track_h - thumb_h);
            let thumb_x = win_w - if layout.narrow { 6.0 } else { 9.0 };
            fill_rrect(
                pm,
                RectL::new(thumb_x, thumb_y, 4.0, thumb_h).scaled(scale, 0.0),
                2.0 * scale,
                pal.scrollbar,
                mask_ref,
            );
        }

        // Header is drawn last; the body mask already keeps scrolled content out of it.
        self.render_header(pm, t, &pal, &layout, scale, win_w, header_h_px);

        let win_r = R_WINDOW * scale;
        glass_rim(pm, RectL::new(0.0, 0.0, pw, ph), win_r, scale, &pal, 1.0, None);
        // Undecorated transparent window: everything outside the rounded glass stays fully transparent.
        if let (Some(path), Some(mut m)) = (rrect(0.0, 0.0, pw, ph, win_r), Mask::new(pm.width(), pm.height())) {
            m.fill_path(&path, FillRule::Winding, true, Transform::identity());
            pm.apply_mask(&m);
        }
    }

    fn handle_key(
        &mut self,
        state: ElementState,
        logical_key: &Key,
        physical_key: PhysicalKey,
        text: Option<&str>,
        mods: ModifiersState,
        win_h: f32,
    ) -> (Vec<UiAction>, bool, bool) {
        if state != ElementState::Pressed {
            return (Vec::new(), false, false);
        }

        // Priority 1: active global hotkey capture.
        if let Some(idx) = self.recording_hotkey {
            if *logical_key == Key::Named(NamedKey::Escape) {
                self.recording_hotkey = None;
                self.hotkey_status = Some("Status: Shortcut capture cancelled".into());
                return (Vec::new(), false, true);
            }
            if matches!(logical_key, Key::Named(NamedKey::Backspace | NamedKey::Delete)) {
                if let Some(field) = self.cfg.hotkeys.field_mut(idx) {
                    field.clear();
                }
                self.recording_hotkey = None;
                self.hotkey_errors.retain(|(i, _)| *i != idx);
                self.hotkey_status = Some(format!("Status: Disabled '{}'", HOTKEY_LABELS[idx]));
                return (vec![UiAction::SetHotkeys(self.cfg.hotkeys.clone())], false, true);
            }
            if let PhysicalKey::Code(code) = physical_key {
                if let Some(accel) = format_shortcut(mods, code) {
                    if let Some(field) = self.cfg.hotkeys.field_mut(idx) {
                        *field = accel.clone();
                    }
                    self.recording_hotkey = None;
                    self.hotkey_errors.retain(|(i, _)| *i != idx);
                    self.hotkey_status =
                        Some(format!("Status: Bound '{}' to {accel}", HOTKEY_LABELS[idx]));
                    return (vec![UiAction::SetHotkeys(self.cfg.hotkeys.clone())], false, true);
                }
            }
            return (Vec::new(), false, false);
        }

        // Priority 2: Escape clears text input focus, or closes the window when idle.
        if *logical_key == Key::Named(NamedKey::Escape) {
            if self.text_input_focused() {
                self.focus = None;
                return (Vec::new(), false, true);
            }
            return (Vec::new(), true, false);
        }

        // Priority 3: sequential Tab / Shift+Tab focus navigation in strict visual order.
        if *logical_key == Key::Named(NamedKey::Tab) {
            let layout = self.compute_layout(self.last_win_w);
            if layout.controls.is_empty() {
                return (Vec::new(), false, false);
            }
            let len = layout.controls.len();
            let cur_idx = self.focus.and_then(|f| layout.controls.iter().position(|c| c.id == f));
            let next_idx = if mods.shift_key() {
                match cur_idx {
                    Some(0) | None => len - 1,
                    Some(i) => i - 1,
                }
            } else {
                match cur_idx {
                    Some(i) if i + 1 < len => i + 1,
                    _ => 0,
                }
            };
            self.focus = Some(layout.controls[next_idx].id);
            self.ensure_focused_visible(&layout, win_h);
            return (Vec::new(), false, true);
        }

        // PageUp / PageDown scrolling works from any focus state.
        if matches!(logical_key, Key::Named(NamedKey::PageUp | NamedKey::PageDown)) {
            let body_h = (win_h - HEADER_H).max(80.0);
            let step = (body_h * 0.85).max(80.0);
            let dy = if *logical_key == Key::Named(NamedKey::PageUp) { step } else { -step };
            let moved = self.on_mouse_wheel(dy, win_h);
            return (Vec::new(), false, moved);
        }

        // Priority 4: typing, pasting, Backspace, and Enter inside a text input.
        if self.text_input_focused() {
            let lrc = self.focus == Some(ControlId::LrcInput);
            if *logical_key == Key::Named(NamedKey::Enter) {
                return if lrc { self.submit_lrc_folder(win_h) } else { self.submit_player_input(win_h) };
            }
            let is_paste_v = (mods.control_key() || mods.super_key())
                && (physical_key == PhysicalKey::Code(KeyCode::KeyV)
                    || matches!(logical_key, Key::Character(s) if s.eq_ignore_ascii_case("v")));
            let pasted = if is_paste_v { read_clipboard_text() } else { None };
            let (buf, feedback) = if lrc {
                (&mut self.folder_input, &mut self.lrc_feedback)
            } else {
                (&mut self.player_input, &mut self.players_feedback)
            };
            let edited = if *logical_key == Key::Named(NamedKey::Backspace) {
                if mods.control_key() {
                    buf.clear();
                } else {
                    buf.pop();
                }
                true
            } else if *logical_key == Key::Named(NamedKey::Delete) {
                buf.clear();
                true
            } else if is_paste_v {
                pasted.is_some_and(|s| {
                    buf.push_str(&s);
                    true
                })
            } else if !mods.control_key() && !mods.super_key() {
                let before = buf.len();
                if let Some(s) = text {
                    buf.extend(s.chars().filter(|c| !c.is_control()));
                } else if *logical_key == Key::Named(NamedKey::Space) {
                    buf.push(' ');
                } else if let Key::Character(s) = logical_key {
                    buf.extend(s.chars().filter(|c| !c.is_control()));
                }
                buf.len() != before
            } else {
                false
            };
            if edited && matches!(feedback, Some(Feedback::Error(_))) {
                *feedback = None;
            }
            return (Vec::new(), false, edited);
        }

        // Home / End scroll when not editing text.
        if matches!(logical_key, Key::Named(NamedKey::Home | NamedKey::End)) {
            let layout = self.compute_layout(self.last_win_w);
            let target = if *logical_key == Key::Named(NamedKey::Home) {
                0.0
            } else {
                layout.max_scroll(win_h)
            };
            if (target - self.scroll_y).abs() > 0.01 {
                self.scroll_y = target;
                return (Vec::new(), false, true);
            }
            return (Vec::new(), false, false);
        }

        // ArrowUp / ArrowDown gently scroll the panel when not editing text.
        if matches!(logical_key, Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown)) {
            let dy = if *logical_key == Key::Named(NamedKey::ArrowUp) { 40.0 } else { -40.0 };
            let moved = self.on_mouse_wheel(dy, win_h);
            return (Vec::new(), false, moved);
        }

        let Some(focused) = self.focus else {
            return (Vec::new(), false, false);
        };

        // ArrowLeft / ArrowRight adjust segmented theme selector, steppers, and media source.
        if matches!(logical_key, Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight)) {
            let dir = if *logical_key == Key::Named(NamedKey::ArrowRight) { 1 } else { -1 };
            return self.adjust_focused_horizontal(focused, dir, mods.shift_key());
        }

        let is_activate = *logical_key == Key::Named(NamedKey::Enter)
            || *logical_key == Key::Named(NamedKey::Space)
            || matches!(logical_key, Key::Character(s) if s == " ");
        if is_activate {
            return self.activate_control(focused, win_h);
        }

        (Vec::new(), false, false)
    }

    fn adjust_focused_horizontal(
        &mut self,
        focused: ControlId,
        dir: i32,
        fine_boost: bool,
    ) -> (Vec<UiAction>, bool, bool) {
        match focused {
            ControlId::ThemeSystem | ControlId::ThemeDark | ControlId::ThemeLight => {
                let themes = [
                    (Theme::System, ControlId::ThemeSystem),
                    (Theme::Dark, ControlId::ThemeDark),
                    (Theme::Light, ControlId::ThemeLight),
                ];
                let cur = themes.iter().position(|(t, _)| *t == self.cfg.ui.theme).unwrap_or(0);
                let next = (cur as i32 + dir).rem_euclid(3) as usize;
                self.cfg.ui.theme = themes[next].0;
                self.focus = Some(themes[next].1);
                (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
            }
            ControlId::MaxWidthDec | ControlId::MaxWidthInc => {
                self.step_max_width(25.0 * dir as f32)
            }
            ControlId::CompactFontDec | ControlId::CompactFontInc => {
                self.step_compact_font(1.0 * dir as f32)
            }
            ControlId::OffsetReset
            | ControlId::OffsetM250
            | ControlId::OffsetM50
            | ControlId::OffsetP50
            | ControlId::OffsetP250 => {
                let step = if fine_boost { 250 } else { 50 } * dir as i64;
                self.step_offset(step)
            }
            ControlId::MediaSource => self.cycle_media_source(dir),
            _ => (Vec::new(), false, false),
        }
    }

    fn activate_control(&mut self, id: ControlId, win_h: f32) -> (Vec<UiAction>, bool, bool) {
        match id {
            ControlId::Close => (Vec::new(), true, false),
            ControlId::ThemeSystem => self.set_theme(Theme::System),
            ControlId::ThemeDark => self.set_theme(Theme::Dark),
            ControlId::ThemeLight => self.set_theme(Theme::Light),
            ControlId::ToggleIsland => {
                self.cfg.ui.island_visible = !self.cfg.ui.island_visible;
                (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
            }
            ControlId::ToggleKaraoke => {
                self.cfg.ui.karaoke = !self.cfg.ui.karaoke;
                (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
            }
            ControlId::ToggleClickThrough => {
                self.cfg.ui.click_through = !self.cfg.ui.click_through;
                (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
            }
            ControlId::MaxWidthDec => self.step_max_width(-25.0),
            ControlId::MaxWidthInc => self.step_max_width(25.0),
            ControlId::CompactFontDec => self.step_compact_font(-1.0),
            ControlId::CompactFontInc => self.step_compact_font(1.0),
            ControlId::ResetPositions => {
                self.cfg.ui.island_pos = None;
                self.positions_status = Some(POS_RESET_STATUS.into());
                let layout = self.compute_layout(self.last_win_w);
                self.ensure_focused_visible(&layout, win_h);
                (vec![UiAction::ResetPositions], false, true)
            }
            // Downloads right here, the row showing progress; while downloading the button cancels.
            ControlId::OpenUpdate => match &self.update_phase {
                Some(popup::Phase::Downloading(..)) => (vec![UiAction::UpdateCancel], false, false),
                Some(popup::Phase::Installing) => (vec![], false, false),
                _ => (vec![UiAction::UpdateNow], false, false),
            },
            ControlId::OffsetReset => {
                if self.cfg.ui.offset_ms != 0 {
                    self.cfg.ui.offset_ms = 0;
                    if self.focus == Some(ControlId::OffsetReset) {
                        self.focus = Some(ControlId::OffsetM250);
                    }
                    (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
                } else {
                    (Vec::new(), false, false)
                }
            }
            ControlId::OffsetM250 => self.step_offset(-250),
            ControlId::OffsetM50 => self.step_offset(-50),
            ControlId::OffsetP50 => self.step_offset(50),
            ControlId::OffsetP250 => self.step_offset(250),
            ControlId::MediaSource => self.cycle_media_source(1),
            ControlId::ToggleAutostart => {
                self.autostart = !self.autostart;
                self.autostart_error = None;
                (vec![UiAction::SetAutostart(self.autostart)], false, true)
            }
            ControlId::TogglePlayer(idx) => {
                let Some(p) = self.cfg.players.get_mut(idx) else { return (Vec::new(), false, false) };
                p.enabled = !p.enabled;
                self.players_feedback = None;
                (vec![UiAction::SetPlayers(self.cfg.players.clone())], false, true)
            }
            ControlId::RemovePlayer(idx) => {
                if self.cfg.players.get(idx).is_none_or(|p| players::builtin(&p.name).is_some()) {
                    return (Vec::new(), false, false);
                }
                let removed = self.cfg.players.remove(idx);
                self.players_feedback = Some(Feedback::Status(format!("Status: Removed {}", removed.name)));
                if self.focus == Some(ControlId::RemovePlayer(idx)) {
                    // Built-ins always remain, so a row is left to land on.
                    self.focus = Some(ControlId::TogglePlayer(idx.min(self.cfg.players.len() - 1)));
                }
                let layout = self.compute_layout(self.last_win_w);
                self.scroll_y = self.scroll_y.clamp(0.0, layout.max_scroll(win_h));
                (vec![UiAction::SetPlayers(self.cfg.players.clone())], false, true)
            }
            ControlId::AddPlayerHint(i) => {
                let Some(name) = self.players.get(i).map(|p| p.name.clone()) else {
                    return (Vec::new(), false, false);
                };
                // The hint row disappears once followed; keep focus on the new entry instead.
                if self.focus == Some(id) {
                    self.focus = Some(ControlId::TogglePlayer(self.cfg.players.len()));
                }
                self.add_player(&name, win_h)
            }
            ControlId::PlayerInput => (Vec::new(), false, true),
            ControlId::AddPlayer => self.submit_player_input(win_h),
            ControlId::RemoveLrcDir(idx) => {
                if idx < self.cfg.lrc_dirs.len() {
                    self.cfg.lrc_dirs.remove(idx);
                    self.lrc_feedback = Some(Feedback::Status("Status: Folder removed".into()));
                    if self.focus == Some(ControlId::RemoveLrcDir(idx)) {
                        self.focus = Some(if self.cfg.lrc_dirs.is_empty() {
                            ControlId::LrcInput
                        } else {
                            ControlId::RemoveLrcDir(idx.min(self.cfg.lrc_dirs.len() - 1))
                        });
                    }
                    let layout = self.compute_layout(self.last_win_w);
                    self.scroll_y = self.scroll_y.clamp(0.0, layout.max_scroll(win_h));
                    (vec![UiAction::SetLrcDirs(self.cfg.lrc_dirs.clone())], false, true)
                } else {
                    (Vec::new(), false, false)
                }
            }
            ControlId::LrcInput => (Vec::new(), false, true),
            ControlId::AddLrcDir => self.submit_lrc_folder(win_h),
            ControlId::Hotkey(idx) => {
                if self.recording_hotkey == Some(idx) {
                    self.recording_hotkey = None;
                } else {
                    self.recording_hotkey = Some(idx);
                    self.hotkey_status = None;
                }
                let layout = self.compute_layout(self.last_win_w);
                self.ensure_focused_visible(&layout, win_h);
                (Vec::new(), false, true)
            }
            ControlId::RestoreHotkeys => {
                self.cfg.hotkeys = Hotkeys::default();
                self.recording_hotkey = None;
                self.hotkey_errors.clear();
                self.hotkey_status = Some("Status: Default shortcuts restored".into());
                let layout = self.compute_layout(self.last_win_w);
                self.ensure_focused_visible(&layout, win_h);
                (vec![UiAction::SetHotkeys(self.cfg.hotkeys.clone())], false, true)
            }
        }
    }

    fn set_theme(&mut self, theme: Theme) -> (Vec<UiAction>, bool, bool) {
        if self.cfg.ui.theme == theme {
            return (Vec::new(), false, true);
        }
        self.cfg.ui.theme = theme;
        (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
    }

    fn step_max_width(&mut self, delta: f32) -> (Vec<UiAction>, bool, bool) {
        let next = (self.cfg.ui.island_max_width + delta).round().clamp(200.0, 1400.0);
        if (next - self.cfg.ui.island_max_width).abs() < 0.1 {
            return (Vec::new(), false, false);
        }
        self.cfg.ui.island_max_width = next;
        (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
    }

    fn step_compact_font(&mut self, delta: f32) -> (Vec<UiAction>, bool, bool) {
        let next = (self.cfg.ui.island_font_pt + delta).round().clamp(8.0, 18.0);
        if (next - self.cfg.ui.island_font_pt).abs() < 0.1 {
            return (Vec::new(), false, false);
        }
        self.cfg.ui.island_font_pt = next;
        (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
    }

    fn step_offset(&mut self, delta_ms: i64) -> (Vec<UiAction>, bool, bool) {
        let next = (self.cfg.ui.offset_ms + delta_ms).clamp(-30_000, 30_000);
        if next == self.cfg.ui.offset_ms {
            return (Vec::new(), false, false);
        }
        self.cfg.ui.offset_ms = next;
        (vec![UiAction::SetUiConfig(self.cfg.ui.clone())], false, true)
    }

    fn cycle_media_source(&mut self, dir: i32) -> (Vec<UiAction>, bool, bool) {
        let mut options: Vec<Option<String>> = Vec::with_capacity(self.players.len() + 2);
        options.push(None);
        for p in &self.players {
            options.push(Some(p.id.clone()));
        }
        if let Some(cur) = &self.cfg.preferred_player {
            if !options.iter().any(|o| o.as_deref() == Some(cur.as_str())) {
                options.push(Some(cur.clone()));
            }
        }
        if options.len() <= 1 {
            self.cfg.preferred_player = None;
            self.media_status =
                Some("Status: Automatic source active; open a media player to pin it".into());
            return (vec![UiAction::SelectPlayer(None)], false, true);
        }
        let cur_idx = options.iter().position(|o| *o == self.cfg.preferred_player).unwrap_or(0);
        let next_idx = (cur_idx as i32 + dir).rem_euclid(options.len() as i32) as usize;
        let next = options[next_idx].clone();
        self.cfg.preferred_player = next.clone();
        self.media_status = None;
        (vec![UiAction::SelectPlayer(next)], false, true)
    }

    fn submit_lrc_folder(&mut self, win_h: f32) -> (Vec<UiAction>, bool, bool) {
        let trimmed = self.folder_input.trim();
        if trimmed.is_empty() {
            self.lrc_feedback =
                Some(Feedback::Error("Error: folder not found (enter a directory path)".into()));
            let layout = self.compute_layout(self.last_win_w);
            self.ensure_focused_visible(&layout, win_h);
            return (Vec::new(), false, true);
        }
        let candidate = Path::new(trimmed);
        if !candidate.is_dir() {
            self.lrc_feedback =
                Some(Feedback::Error(format!("Error: folder not found: {trimmed}")));
            let layout = self.compute_layout(self.last_win_w);
            self.ensure_focused_visible(&layout, win_h);
            return (Vec::new(), false, true);
        }
        let pb = PathBuf::from(trimmed);
        if self.cfg.lrc_dirs.iter().any(|existing| existing == &pb) {
            self.lrc_feedback =
                Some(Feedback::Error("Error: Folder is already in the list".into()));
            let layout = self.compute_layout(self.last_win_w);
            self.ensure_focused_visible(&layout, win_h);
            return (Vec::new(), false, true);
        }
        self.cfg.lrc_dirs.push(pb);
        self.folder_input.clear();
        self.lrc_feedback = Some(Feedback::Status("Status: Folder added".into()));
        let layout = self.compute_layout(self.last_win_w);
        self.ensure_focused_visible(&layout, win_h);
        (vec![UiAction::SetLrcDirs(self.cfg.lrc_dirs.clone())], false, true)
    }

    fn submit_player_input(&mut self, win_h: f32) -> (Vec<UiAction>, bool, bool) {
        let name = std::mem::take(&mut self.player_input);
        let res = self.add_player(&name, win_h);
        if res.0.is_empty() {
            self.player_input = name;
        }
        res
    }

    /// Adds a custom entry, or switches an existing entry of that name back on.
    fn add_player(&mut self, name: &str, win_h: f32) -> (Vec<UiAction>, bool, bool) {
        let name = name.trim();
        let key = players::normalize(name);
        let existing = self.cfg.players.iter_mut().find(|p| players::normalize(&p.name) == key);
        let actions = match existing {
            _ if key.is_empty() => {
                self.players_feedback = Some(Feedback::Error("Error: enter an app name".into()));
                Vec::new()
            }
            Some(p) if p.enabled => {
                self.players_feedback = Some(Feedback::Error(format!("Error: {} is already in the list", p.name)));
                Vec::new()
            }
            Some(p) => {
                p.enabled = true;
                self.players_feedback = Some(Feedback::Status(format!("Status: Switched {} on", p.name)));
                vec![UiAction::SetPlayers(self.cfg.players.clone())]
            }
            None => {
                self.cfg.players.push(PlayerEntry { name: name.to_owned(), enabled: true });
                self.players_feedback = Some(Feedback::Status(format!("Status: Added {name}")));
                vec![UiAction::SetPlayers(self.cfg.players.clone())]
            }
        };
        let layout = self.compute_layout(self.last_win_w);
        self.ensure_focused_visible(&layout, win_h);
        (actions, false, true)
    }

    /// Running apps no entry covers, as indices into `players`. Browsers are left out: following a whole
    /// browser would catch every video, so websites are added by name instead.
    fn player_hints(&self) -> impl Iterator<Item = usize> + '_ {
        self.players
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                let seen = Seen { id: &p.id, name: &p.name, titles: &[] };
                !p.followed
                    && players::browser_token(&p.id, &p.name).is_none()
                    && !self.cfg.players.iter().any(|e| players::entry_match(e, &seen).is_some())
            })
            .map(|(i, _)| i)
    }

    fn text_input_focused(&self) -> bool {
        matches!(self.focus, Some(ControlId::LrcInput | ControlId::PlayerInput))
    }

    fn ensure_focused_visible(&mut self, layout: &Layout, win_h: f32) {
        let Some(focused) = self.focus else { return };
        let Some(ctrl) = layout.find(focused) else { return };
        if ctrl.in_header {
            return;
        }
        let body_h = (win_h - HEADER_H).max(1.0);
        let top = (ctrl.vis.y - SCROLL_MARGIN).max(0.0);
        let bottom = ctrl.vis.y + ctrl.vis.h + SCROLL_MARGIN;
        if top < self.scroll_y {
            self.scroll_y = top;
        } else if bottom > self.scroll_y + body_h {
            self.scroll_y = bottom - body_h;
        }
        self.scroll_y = self.scroll_y.clamp(0.0, layout.max_scroll(win_h));
    }

    fn hit_test(
        &self,
        layout: &Layout,
        x: f32,
        y: f32,
        win_w: f32,
        win_h: f32,
    ) -> Option<ControlId> {
        let w = sanitize_w(win_w);
        if !x.is_finite() || !y.is_finite() || x < 0.0 || x >= w || y < 0.0 || y >= win_h {
            return None;
        }
        if y < HEADER_H {
            return layout
                .controls
                .iter()
                .find(|c| c.in_header && c.hit.contains(x, y))
                .map(|c| c.id);
        }
        let cy = y - HEADER_H + self.scroll_y;
        layout.controls.iter().find(|c| !c.in_header && c.hit.contains(x, cy)).map(|c| c.id)
    }

    fn hotkey_error_for(&self, idx: usize) -> Option<&str> {
        self.hotkey_errors.iter().find(|(i, _)| *i == idx).map(|(_, msg)| msg.as_str())
    }

    fn media_source_label(&self) -> String {
        match &self.cfg.preferred_player {
            None => "Automatic".into(),
            Some(id) => {
                if let Some(p) = self.players.iter().find(|p| p.id == *id) {
                    p.name.clone()
                } else {
                    id.strip_prefix("org.mpris.MediaPlayer2.").unwrap_or(id).to_owned()
                }
            }
        }
    }

    fn click_through_subtitle(&self) -> String {
        let accel = self.cfg.hotkeys.toggle_click_through.trim();
        if accel.is_empty() {
            "Overlays ignore mouse input (shortcut disabled below)".into()
        } else {
            format!("Overlays ignore mouse input; press {accel} to turn off")
        }
    }

    fn compute_layout(&self, win_w: f32) -> Layout {
        let w = sanitize_w(win_w);
        let narrow = w < NARROW_W;
        let pad_x = if narrow { 16.0 } else { 24.0 };
        let card_w = (w - 2.0 * pad_x).max(200.0);
        let inner_x = pad_x + 16.0;
        let inner_w = (card_w - 32.0).max(176.0);

        let mut controls = Vec::with_capacity(28 + self.cfg.lrc_dirs.len());
        controls.push(ControlBox {
            id: ControlId::Close,
            in_header: true,
            vis: RectL::new(w - pad_x - 36.0, 18.0, 36.0, 36.0),
            hit: close_hit_rect(w),
        });

        let mut y = 10.0;

        // 1. Appearance
        let sec_appearance_y = y;
        y += SECTION_HEAD_H;

        let theme_row_y = y;
        let (theme_row_h, theme_label_y, seg_x, seg_y, seg_total_w) = if narrow {
            (86.0, theme_row_y + 12.0, inner_x + 3.0, theme_row_y + 40.0, inner_w - 6.0)
        } else {
            let sw = 246.0f32.min(inner_w);
            (52.0, theme_row_y + 17.0, inner_x + inner_w - sw - 3.0, theme_row_y + 8.0, sw)
        };
        let seg_gap = 2.0;
        let seg_w = ((seg_total_w - 2.0 * seg_gap) / 3.0).max(48.0);
        for (i, id) in
            [ControlId::ThemeSystem, ControlId::ThemeDark, ControlId::ThemeLight].into_iter().enumerate()
        {
            let sx = seg_x + i as f32 * (seg_w + seg_gap);
            controls.push(ControlBox {
                id,
                in_header: false,
                vis: RectL::new(sx, seg_y, seg_w, 36.0),
                hit: RectL::new(sx, seg_y - 4.0, seg_w, 44.0),
            });
        }
        let theme_track = RectL::new(seg_x, seg_y, seg_total_w, 36.0).inflate(3.0);
        y += theme_row_h + 1.0;

        let app_card_y = theme_row_y;
        let toggle_w = 82.0;

        let row_island_y = y;
        push_toggle_control(&mut controls, ControlId::ToggleIsland, inner_x, inner_w, toggle_w, y);
        y += 49.0;

        let row_karaoke_y = y;
        push_toggle_control(&mut controls, ControlId::ToggleKaraoke, inner_x, inner_w, toggle_w, y);
        y += 49.0;

        let row_click_y = y;
        let row_click_h = 68.0;
        {
            let (vx, vy) = (inner_x + inner_w - toggle_w, row_click_y + (row_click_h - 36.0) / 2.0);
            controls.push(ControlBox {
                id: ControlId::ToggleClickThrough,
                in_header: false,
                vis: RectL::new(vx, vy, toggle_w, 36.0),
                hit: RectL::new(vx, vy - 4.0, toggle_w, 44.0),
            });
        }
        y += row_click_h + 1.0;

        let row_max_w_y = y;
        let max_w_val = push_stepper_controls(
            &mut controls,
            ControlId::MaxWidthDec,
            ControlId::MaxWidthInc,
            narrow,
            inner_x,
            inner_w,
            y,
        );
        y += if narrow { 78.0 } else { 49.0 };

        let row_cfont_y = y;
        let cfont_val = push_stepper_controls(
            &mut controls,
            ControlId::CompactFontDec,
            ControlId::CompactFontInc,
            narrow,
            inner_x,
            inner_w,
            y,
        );
        y += if narrow { 78.0 } else { 49.0 };

        let row_pos_y = y;
        let status_extra = if self.positions_status.is_some() {
            if narrow { 28.0 } else { 24.0 }
        } else {
            0.0
        };
        let row_pos_base = if narrow { 78.0 } else { 50.0 };
        let row_pos_h = row_pos_base + status_extra;
        {
            let (bx, by, bw) = if narrow {
                (inner_x, row_pos_y + 34.0, inner_w)
            } else {
                (inner_x + inner_w - 136.0, row_pos_y + 7.0, 136.0)
            };
            controls.push(ControlBox {
                id: ControlId::ResetPositions,
                in_header: false,
                vis: RectL::new(bx, by, bw, 36.0),
                hit: RectL::new(bx, by - 4.0, bw, 44.0),
            });
        }
        y += row_pos_h;
        let app_card = RectL::new(pad_x, app_card_y, card_w, y - app_card_y);

        // 2. Timing & Playback
        y += SECTION_GAP;
        let sec_timing_y = y;
        y += SECTION_HEAD_H;

        let timing_card_y = y;
        let row_offset_y = y;
        let has_offset_reset = self.cfg.ui.offset_ms != 0;
        let (row_offset_h, offset_readout_pos) = if narrow {
            let readout = (inner_x, row_offset_y + 10.0);
            let mut by = row_offset_y + 54.0;
            if has_offset_reset {
                controls.push(ControlBox {
                    id: ControlId::OffsetReset,
                    in_header: false,
                    vis: RectL::new(inner_x, by, inner_w, 36.0),
                    hit: RectL::new(inner_x, by - 4.0, inner_w, 44.0),
                });
                by += 46.0;
            }
            let half_w = (inner_w - 8.0) / 2.0;
            for (row_i, pair) in [
                [ControlId::OffsetM250, ControlId::OffsetM50],
                [ControlId::OffsetP50, ControlId::OffsetP250],
            ]
            .into_iter()
            .enumerate()
            {
                let ry = by + row_i as f32 * 46.0;
                for (col_i, id) in pair.into_iter().enumerate() {
                    let rx = inner_x + col_i as f32 * (half_w + 8.0);
                    controls.push(ControlBox {
                        id,
                        in_header: false,
                        vis: RectL::new(rx, ry, half_w, 36.0),
                        hit: RectL::new(rx, ry - 4.0, half_w, 44.0),
                    });
                }
            }
            let total_h = (by + 92.0) - row_offset_y;
            (total_h, readout)
        } else {
            let readout_right = if has_offset_reset {
                let rx = inner_x + inner_w - 68.0;
                controls.push(ControlBox {
                    id: ControlId::OffsetReset,
                    in_header: false,
                    vis: RectL::new(rx, row_offset_y + 8.0, 68.0, 36.0),
                    hit: RectL::new(rx, row_offset_y + 4.0, 68.0, 44.0),
                });
                rx - 10.0
            } else {
                inner_x + inner_w
            };
            let btn_gap = 8.0;
            let btn_w = (inner_w - 3.0 * btn_gap) / 4.0;
            let by = row_offset_y + 54.0;
            for (i, id) in [
                ControlId::OffsetM250,
                ControlId::OffsetM50,
                ControlId::OffsetP50,
                ControlId::OffsetP250,
            ]
            .into_iter()
            .enumerate()
            {
                let bx = inner_x + i as f32 * (btn_w + btn_gap);
                controls.push(ControlBox {
                    id,
                    in_header: false,
                    vis: RectL::new(bx, by, btn_w, 36.0),
                    hit: RectL::new(bx, by - 4.0, btn_w, 44.0),
                });
            }
            (100.0, (readout_right, row_offset_y + 16.0))
        };
        y += row_offset_h + 1.0;

        let row_media_y = y;
        let media_extra = if self.media_status.is_some() {
            if narrow { 34.0 } else { 24.0 }
        } else {
            0.0
        };
        let row_media_base = if narrow { 78.0 } else { 50.0 };
        let row_media_h = row_media_base + media_extra;
        {
            let (bx, by, bw) = if narrow {
                (inner_x, row_media_y + 34.0, inner_w)
            } else {
                let w_btn = 196.0f32.min(inner_w * 0.52);
                (inner_x + inner_w - w_btn, row_media_y + 7.0, w_btn)
            };
            controls.push(ControlBox {
                id: ControlId::MediaSource,
                in_header: false,
                vis: RectL::new(bx, by, bw, 36.0),
                hit: RectL::new(bx, by - 4.0, bw, 44.0),
            });
        }
        y += row_media_h + 1.0;

        let row_autostart_y = y;
        let auto_extra = if self.autostart_error.is_some() {
            if narrow { 38.0 } else { 28.0 }
        } else {
            0.0
        };
        let row_autostart_h = 48.0 + auto_extra;
        push_toggle_control(&mut controls, ControlId::ToggleAutostart, inner_x, inner_w, toggle_w, row_autostart_y);
        y += row_autostart_h;
        let timing_card = RectL::new(pad_x, timing_card_y, card_w, y - timing_card_y);

        // 3. Players
        y += SECTION_GAP;
        let sec_players_y = y;
        y += SECTION_HEAD_H;
        let players_card_y = y;
        let players_intro_y = y + 12.0;
        y += if narrow { 64.0 } else { 58.0 } + 1.0;
        let mut player_rows = Vec::with_capacity(self.cfg.players.len());
        for (idx, p) in self.cfg.players.iter().enumerate() {
            let rh = 58.0;
            let (tx, ty) = (inner_x + inner_w - toggle_w, y + (rh - 36.0) / 2.0);
            if players::builtin(&p.name).is_none() {
                let bx = tx - 8.0 - 84.0;
                controls.push(ControlBox {
                    id: ControlId::RemovePlayer(idx),
                    in_header: false,
                    vis: RectL::new(bx, ty, 84.0, 36.0),
                    hit: RectL::new(bx, ty - 4.0, 84.0, 44.0),
                });
            }
            controls.push(ControlBox {
                id: ControlId::TogglePlayer(idx),
                in_header: false,
                vis: RectL::new(tx, ty, toggle_w, 36.0),
                hit: RectL::new(tx, ty - 4.0, toggle_w, 44.0),
            });
            player_rows.push((y, rh));
            y += rh + 1.0;
        }
        let mut player_hint_rows = Vec::new();
        for i in self.player_hints() {
            let rh = 58.0;
            push_row_button(&mut controls, ControlId::AddPlayerHint(i), inner_x, inner_w, y, rh);
            player_hint_rows.push((i, y, rh));
            y += rh + 1.0;
        }
        let players_form_y = y;
        y += push_input_form(&mut controls, ControlId::PlayerInput, ControlId::AddPlayer, narrow, inner_x, inner_w, y);
        let players_feedback_y = self.players_feedback.as_ref().map(|_| {
            let fy = y;
            y += if narrow { 38.0 } else { 28.0 };
            fy
        });
        let players_card = RectL::new(pad_x, players_card_y, card_w, y - players_card_y);

        // 4. Local Lyrics Folders (.lrc)
        y += SECTION_GAP;
        let sec_lrc_y = y;
        y += SECTION_HEAD_H;

        let lrc_card_y = y;
        let mut lrc_empty_rect = None;
        let mut lrc_dir_rows = Vec::with_capacity(self.cfg.lrc_dirs.len());
        if self.cfg.lrc_dirs.is_empty() {
            let eh = if narrow { 86.0 } else { 64.0 };
            lrc_empty_rect = Some(RectL::new(inner_x, y + 12.0, inner_w, eh - 24.0));
            y += eh + 1.0;
        } else {
            for idx in 0..self.cfg.lrc_dirs.len() {
                let rh = 48.0;
                push_row_button(&mut controls, ControlId::RemoveLrcDir(idx), inner_x, inner_w, y, rh);
                lrc_dir_rows.push((y, rh));
                y += rh + 1.0;
            }
        }

        let lrc_form_y = y;
        y += push_input_form(&mut controls, ControlId::LrcInput, ControlId::AddLrcDir, narrow, inner_x, inner_w, y);

        let lrc_feedback_y = if self.lrc_feedback.is_some() {
            let fy = y;
            y += if narrow { 38.0 } else { 28.0 };
            Some(fy)
        } else {
            None
        };
        let lrc_card = RectL::new(pad_x, lrc_card_y, card_w, y - lrc_card_y);

        // 5. Global Hotkeys
        y += SECTION_GAP;
        let sec_hotkeys_y = y;
        y += SECTION_HEAD_H;

        let hotkeys_card_y = y;
        let mut hotkey_rows = [(0.0, 0.0); HOTKEY_LABELS.len()];
        for (idx, slot) in hotkey_rows.iter_mut().enumerate() {
            let ry = y;
            let is_rec = self.recording_hotkey == Some(idx);
            let stacked = narrow || is_rec;
            let err_extra = if self.hotkey_error_for(idx).is_some() {
                if narrow { 34.0 } else { 26.0 }
            } else {
                0.0
            };
            let base_h = if stacked { 78.0 } else { 48.0 };
            let rh = base_h + err_extra;
            let (bx, by, bw) = if stacked {
                (inner_x, ry + 34.0, inner_w)
            } else {
                (inner_x + inner_w - 168.0, ry + 6.0, 168.0)
            };
            controls.push(ControlBox {
                id: ControlId::Hotkey(idx),
                in_header: false,
                vis: RectL::new(bx, by, bw, 36.0),
                hit: RectL::new(bx, by - 4.0, bw, 44.0),
            });
            *slot = (ry, rh);
            y += rh + 1.0;
        }

        let restore_row_y = y;
        let restore_extra = if self.hotkey_status.is_some() {
            if narrow { 32.0 } else { 24.0 }
        } else {
            0.0
        };
        let restore_w = if narrow { inner_w } else { 212.0 };
        controls.push(ControlBox {
            id: ControlId::RestoreHotkeys,
            in_header: false,
            vis: RectL::new(inner_x, restore_row_y + 9.0, restore_w, 36.0),
            hit: RectL::new(inner_x, restore_row_y + 5.0, restore_w, 44.0),
        });
        y += 54.0 + restore_extra;
        let hotkeys_card = RectL::new(pad_x, hotkeys_card_y, card_w, y - hotkeys_card_y);

        // 6. About
        y += SECTION_GAP;
        let sec_about_y = y;
        y += SECTION_HEAD_H;
        let about_card_y = y;
        let mut about_rows = [(0.0, 0.0); 3];
        for (i, (slot, (_, _, lines))) in about_rows.iter_mut().zip(ABOUT_ROWS).enumerate() {
            let mut rh = 10.0 + ROW_TITLE.line + 2.0 + ROW_SUB.line * lines as f32 + 10.0;
            if i == 0 && self.update.is_some() {
                let (bx, by, bw) = if narrow { (inner_x, y + rh, inner_w) } else { (inner_x + inner_w - 168.0, y + 12.0, 168.0) };
                controls.push(ControlBox {
                    id: ControlId::OpenUpdate,
                    in_header: false,
                    vis: RectL::new(bx, by, bw, 36.0),
                    hit: RectL::new(bx, by - 4.0, bw, 44.0),
                });
                if narrow {
                    rh += 46.0;
                }
            }
            *slot = (y, rh);
            y += rh + 1.0;
        }
        let about_card = RectL::new(pad_x, about_card_y, card_w, y - about_card_y);

        let content_h = y + 24.0;

        Layout {
            narrow,
            pad_x,
            card_w,
            inner_x,
            inner_w,
            content_h,
            controls,
            sec_appearance_y,
            theme_track,
            theme_label_y,
            app_card,
            row_island_y,
            row_karaoke_y,
            row_click_y,
            row_click_h,
            row_max_w_y,
            max_w_val,
            row_cfont_y,
            cfont_val,
            row_pos_y,
            row_pos_h,
            sec_timing_y,
            timing_card,
            row_offset_y,
            row_offset_h,
            offset_readout_pos,
            row_media_y,
            row_media_h,
            row_autostart_y,
            row_autostart_h,
            sec_players_y,
            players_card,
            players_intro_y,
            player_rows,
            player_hint_rows,
            players_form_y,
            players_feedback_y,
            sec_lrc_y,
            lrc_card,
            lrc_empty_rect,
            lrc_dir_rows,
            lrc_form_y,
            lrc_feedback_y,
            sec_hotkeys_y,
            hotkeys_card,
            hotkey_rows,
            restore_row_y,
            sec_about_y,
            about_card,
            about_rows,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_header(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        win_w: f32,
        header_h_px: f32,
    ) {
        let pw = pm.width() as f32;
        // iOS-style: the header hairline only appears once content scrolls beneath it.
        if self.scroll_y > 0.5 {
            let hw = scale.max(1.0);
            fill_rect_px(pm, 0.0, (header_h_px - hw).max(0.0), pw, hw, pal.divider, None);
        }

        let close_box = layout.find(ControlId::Close).copied();
        let title_x = layout.pad_x + 4.0;
        let text_right = close_box.map_or(win_w - layout.pad_x, |c| c.hit.x - 8.0);
        let max_text_w = ((text_right - title_x).max(80.0)) * scale;
        let hdr_clip: Clip = (0.0, 0.0, pw, header_h_px);

        let title_lbl = self.labels.next("Settings");
        title_lbl.layout(t, HEADER_TITLE, scale, max_text_w, 1);
        t.draw(
            pm,
            title_lbl,
            ((title_x * scale).round(), (14.0 * scale).round()),
            pal.text_primary,
            hdr_clip,
            None,
        );

        let status_copy = self.status_line.clone();
        let sub_lbl = self.labels.next(&status_copy);
        sub_lbl.layout(t, HEADER_SUB, scale, max_text_w, 1);
        t.draw(
            pm,
            sub_lbl,
            ((title_x * scale).round(), (52.0 * scale).round()),
            pal.text_secondary,
            hdr_clip,
            None,
        );

        if let Some(cb) = close_box {
            let vr = cb.vis.scaled(scale, 0.0);
            let hovered = self.hover == Some(ControlId::Close);
            let fill = if hovered { pal.hover_rgba } else { pal.ctrl_rgba };
            ctrl_surface(pm, vr, vr.w / 2.0, scale, fill, pal, None);
            draw_close_icon(pm, vr.x + vr.w / 2.0, vr.y + vr.h / 2.0, scale, pal.text_primary);
            if self.focus == Some(ControlId::Close) {
                draw_focus_ring(pm, cb.vis, scale, 0.0, cb.vis.w / 2.0, pal.accent, None);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_appearance(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(pm, t, pal, "Appearance", layout.pad_x, layout.sec_appearance_y, layout.card_w, scale, dy, clip);

        // One card: theme row on top, then the toggles and steppers.
        draw_card(pm, layout.app_card.scaled(scale, dy), scale, pal, mask);
        self.draw_body_label(
            pm,
            t,
            "Theme",
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            layout.theme_label_y,
            if layout.narrow { layout.inner_w } else { layout.inner_w - 260.0 },
            1,
            scale,
            dy,
            clip,
        );
        fill_rrect(pm, layout.theme_track.scaled(scale, dy), (R_PILL + 3.0) * scale, pal.seg_track, mask);
        for (id, name, theme) in [
            (ControlId::ThemeSystem, "System", Theme::System),
            (ControlId::ThemeDark, "Dark", Theme::Dark),
            (ControlId::ThemeLight, "Light", Theme::Light),
        ] {
            if let Some(cb) = layout.find(id) {
                let active = self.cfg.ui.theme == theme;
                self.draw_segment_btn(pm, t, pal, cb, name, active, scale, dy, clip, mask);
            }
        }
        draw_divider(pm, layout, layout.row_island_y - 1.0, scale, dy, pal, mask);

        self.draw_toggle_row(
            pm,
            t,
            pal,
            layout,
            "Show island",
            layout.row_island_y,
            ControlId::ToggleIsland,
            self.cfg.ui.island_visible,
            scale,
            dy,
            clip,
            mask,
        );
        draw_divider(pm, layout, layout.row_karaoke_y - 1.0, scale, dy, pal, mask);

        self.draw_toggle_row(
            pm,
            t,
            pal,
            layout,
            "Karaoke word highlight",
            layout.row_karaoke_y,
            ControlId::ToggleKaraoke,
            self.cfg.ui.karaoke,
            scale,
            dy,
            clip,
            mask,
        );
        draw_divider(pm, layout, layout.row_click_y - 1.0, scale, dy, pal, mask);

        // Click-through row with live hotkey subtitle
        let click_sub = self.click_through_subtitle();
        let text_max_w = (layout.inner_w - 98.0).max(100.0);
        self.draw_body_label(
            pm,
            t,
            "Click-through overlays",
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            layout.row_click_y + 10.0,
            text_max_w,
            1,
            scale,
            dy,
            clip,
        );
        self.draw_body_label(
            pm,
            t,
            &click_sub,
            ROW_SUB,
            pal.text_secondary,
            layout.inner_x,
            layout.row_click_y + 30.0,
            text_max_w,
            2,
            scale,
            dy,
            clip,
        );
        if let Some(cb) = layout.find(ControlId::ToggleClickThrough) {
            self.draw_switch(pm, t, pal, cb, self.cfg.ui.click_through, scale, dy, clip, mask);
        }
        draw_divider(pm, layout, layout.row_click_y + layout.row_click_h, scale, dy, pal, mask);

        // Steppers
        let max_w_str = format!("{} px", self.cfg.ui.island_max_width.round() as i32);
        self.draw_stepper_row(
            pm,
            t,
            pal,
            layout,
            "Max compact width",
            layout.row_max_w_y,
            layout.max_w_val,
            &max_w_str,
            ControlId::MaxWidthDec,
            ControlId::MaxWidthInc,
            self.cfg.ui.island_max_width <= 200.0,
            self.cfg.ui.island_max_width >= 1400.0,
            scale,
            dy,
            clip,
            mask,
        );
        draw_divider(pm, layout, layout.row_cfont_y - 1.0, scale, dy, pal, mask);

        let cfont_str = format!("{} pt", self.cfg.ui.island_font_pt.round() as i32);
        self.draw_stepper_row(
            pm,
            t,
            pal,
            layout,
            "Compact font size",
            layout.row_cfont_y,
            layout.cfont_val,
            &cfont_str,
            ControlId::CompactFontDec,
            ControlId::CompactFontInc,
            self.cfg.ui.island_font_pt <= 8.0,
            self.cfg.ui.island_font_pt >= 18.0,
            scale,
            dy,
            clip,
            mask,
        );
        draw_divider(pm, layout, layout.row_pos_y - 1.0, scale, dy, pal, mask);

        // Window placement
        let pos_title_y = if layout.narrow { layout.row_pos_y + 10.0 } else { layout.row_pos_y + 16.0 };
        let pos_title_w = if layout.narrow { layout.inner_w } else { layout.inner_w - 148.0 };
        self.draw_body_label(
            pm,
            t,
            "Window placement",
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            pos_title_y,
            pos_title_w,
            1,
            scale,
            dy,
            clip,
        );
        if let Some(cb) = layout.find(ControlId::ResetPositions) {
            self.draw_button(pm, t, pal, cb, "Reset positions", false, scale, dy, clip, mask);
        }
        if let Some(status) = self.positions_status.clone() {
            let sy = layout.row_pos_y + layout.row_pos_h - if layout.narrow { 24.0 } else { 21.0 };
            self.draw_body_label(
                pm,
                t,
                &status,
                ROW_SUB,
                pal.success,
                layout.inner_x,
                sy,
                layout.inner_w,
                1,
                scale,
                dy,
                clip,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_timing(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(
            pm,
            t,
            pal,
            "Timing and playback",
            layout.pad_x,
            layout.sec_timing_y,
            layout.card_w,
            scale,
            dy,
            clip,
        );
        draw_card(pm, layout.timing_card.scaled(scale, dy), scale, pal, mask);

        // Lyrics offset
        let offset_str = fmt_offset_ms(self.cfg.ui.offset_ms);
        if layout.narrow {
            self.draw_body_label(
                pm,
                t,
                "Lyrics offset",
                ROW_TITLE,
                pal.text_primary,
                layout.inner_x,
                layout.row_offset_y + 10.0,
                layout.inner_w - 90.0,
                1,
                scale,
                dy,
                clip,
            );
            let ro_lbl = self.labels.next(&offset_str);
            ro_lbl.layout(t, VALUE_TEXT, scale, 90.0 * scale, 1);
            let rx = (layout.inner_x + layout.inner_w) * scale - ro_lbl.width();
            let ry = (layout.row_offset_y + 10.0 + dy) * scale;
            t.draw(pm, ro_lbl, (rx.round(), ry.round()), pal.text_primary, clip, None);
            self.draw_body_label(
                pm,
                t,
                "Positive values show lines earlier",
                ROW_SUB,
                pal.text_secondary,
                layout.inner_x,
                layout.row_offset_y + 30.0,
                layout.inner_w,
                1,
                scale,
                dy,
                clip,
            );
        } else {
            self.draw_body_label(
                pm,
                t,
                "Lyrics offset",
                ROW_TITLE,
                pal.text_primary,
                layout.inner_x,
                layout.row_offset_y + 9.0,
                layout.inner_w - 170.0,
                1,
                scale,
                dy,
                clip,
            );
            self.draw_body_label(
                pm,
                t,
                "Positive values show lines earlier",
                ROW_SUB,
                pal.text_secondary,
                layout.inner_x,
                layout.row_offset_y + 28.0,
                layout.inner_w - 170.0,
                1,
                scale,
                dy,
                clip,
            );
            let ro_lbl = self.labels.next(&offset_str);
            ro_lbl.layout(t, VALUE_TEXT, scale, 110.0 * scale, 1);
            let rx = layout.offset_readout_pos.0 * scale - ro_lbl.width();
            let ry = (layout.offset_readout_pos.1 + dy) * scale;
            t.draw(pm, ro_lbl, (rx.round(), ry.round()), pal.text_primary, clip, None);
        }

        if let Some(cb) = layout.find(ControlId::OffsetReset) {
            self.draw_button(pm, t, pal, cb, "Reset", false, scale, dy, clip, mask);
        }
        for (id, label, muted) in [
            (ControlId::OffsetM250, "\u{2212}250 ms", self.cfg.ui.offset_ms <= -30_000),
            (ControlId::OffsetM50, "\u{2212}50 ms", self.cfg.ui.offset_ms <= -30_000),
            (ControlId::OffsetP50, "+50 ms", self.cfg.ui.offset_ms >= 30_000),
            (ControlId::OffsetP250, "+250 ms", self.cfg.ui.offset_ms >= 30_000),
        ] {
            if let Some(cb) = layout.find(id) {
                self.draw_button(pm, t, pal, cb, label, muted, scale, dy, clip, mask);
            }
        }
        draw_divider(pm, layout, layout.row_offset_y + layout.row_offset_h, scale, dy, pal, mask);

        // Media source
        let media_title_y = if layout.narrow { layout.row_media_y + 10.0 } else { layout.row_media_y + 16.0 };
        let media_title_w = if layout.narrow { layout.inner_w } else { layout.inner_w * 0.45 };
        self.draw_body_label(
            pm,
            t,
            "Media source",
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            media_title_y,
            media_title_w,
            1,
            scale,
            dy,
            clip,
        );
        let source_name = self.media_source_label();
        if let Some(cb) = layout.find(ControlId::MediaSource) {
            self.draw_selector_btn(pm, t, pal, cb, &source_name, scale, dy, clip, mask);
        }
        if let Some(note) = self.media_status.clone() {
            let ny = layout.row_media_y + layout.row_media_h - if layout.narrow { 30.0 } else { 21.0 };
            self.draw_body_label(
                pm,
                t,
                &note,
                ROW_SUB,
                pal.text_secondary,
                layout.inner_x,
                ny,
                layout.inner_w,
                2,
                scale,
                dy,
                clip,
            );
        }
        draw_divider(pm, layout, layout.row_media_y + layout.row_media_h, scale, dy, pal, mask);

        // Launch at login
        self.draw_toggle_row(
            pm,
            t,
            pal,
            layout,
            "Launch at login",
            layout.row_autostart_y,
            ControlId::ToggleAutostart,
            self.autostart,
            scale,
            dy,
            clip,
            mask,
        );
        if let Some(err) = self.autostart_error.clone() {
            let msg = prefix_error(&err);
            let ey = layout.row_autostart_y + layout.row_autostart_h - if layout.narrow { 34.0 } else { 24.0 };
            self.draw_body_label(
                pm,
                t,
                &msg,
                ROW_SUB,
                pal.error,
                layout.inner_x,
                ey,
                layout.inner_w,
                2,
                scale,
                dy,
                clip,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_players(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(pm, t, pal, "Players", layout.pad_x, layout.sec_players_y, layout.card_w, scale, dy, clip);
        draw_card(pm, layout.players_card.scaled(scale, dy), scale, pal, mask);
        let (x, w) = (layout.inner_x, layout.inner_w);
        self.draw_body_label(pm, t, PLAYERS_INTRO, ROW_SUB, pal.text_secondary, x, layout.players_intro_y, w, 3, scale, dy, clip);
        let first_row = layout.player_rows.first().map(|r| r.0);
        draw_divider(pm, layout, first_row.unwrap_or(layout.players_form_y) - 1.0, scale, dy, pal, mask);

        let title_w = (w - 96.0).max(80.0);
        for idx in 0..layout.player_rows.len() {
            let (ry, rh) = layout.player_rows[idx];
            let Some(entry) = self.cfg.players.get(idx).cloned() else { continue };
            let (sub, custom) = match players::builtin(&entry.name) {
                Some(b) if b.has_site() => ("App and website", false),
                Some(_) => ("App", false),
                None => ("Custom app", true),
            };
            let tw = if custom { title_w - 92.0 } else { title_w };
            self.draw_body_label(pm, t, &entry.name, ROW_TITLE, pal.text_primary, x, ry + 10.0, tw, 1, scale, dy, clip);
            self.draw_body_label(pm, t, sub, ROW_SUB, pal.text_secondary, x, ry + 30.0, tw, 1, scale, dy, clip);
            if let Some(cb) = layout.find(ControlId::RemovePlayer(idx)) {
                self.draw_button(pm, t, pal, cb, "Remove", false, scale, dy, clip, mask);
            }
            if let Some(cb) = layout.find(ControlId::TogglePlayer(idx)) {
                self.draw_switch(pm, t, pal, cb, entry.enabled, scale, dy, clip, mask);
            }
            draw_divider(pm, layout, ry + rh, scale, dy, pal, mask);
        }
        for &(i, ry, rh) in &layout.player_hint_rows {
            let name = self.players.get(i).map(|p| p.name.clone()).unwrap_or_default();
            self.draw_body_label(pm, t, &name, ROW_TITLE, pal.text_primary, x, ry + 10.0, title_w, 1, scale, dy, clip);
            self.draw_body_label(pm, t, PLAYER_HINT_SUB, ROW_SUB, pal.text_secondary, x, ry + 30.0, title_w, 1, scale, dy, clip);
            if let Some(cb) = layout.find(ControlId::AddPlayerHint(i)) {
                self.draw_button(pm, t, pal, cb, "Follow", false, scale, dy, clip, mask);
            }
            draw_divider(pm, layout, ry + rh, scale, dy, pal, mask);
        }

        let has_err = matches!(self.players_feedback, Some(Feedback::Error(_)));
        if let Some(cb) = layout.find(ControlId::PlayerInput) {
            self.draw_text_input(pm, t, pal, cb, self.player_input.clone(), PLAYER_PLACEHOLDER, has_err, scale, dy, clip, mask);
        }
        if let Some(cb) = layout.find(ControlId::AddPlayer) {
            self.draw_button(pm, t, pal, cb, "Add app", false, scale, dy, clip, mask);
        }
        if let (Some(fy), Some(fb)) = (layout.players_feedback_y, self.players_feedback.clone()) {
            let (msg, col) = match fb {
                Feedback::Status(s) => (s, pal.success),
                Feedback::Error(s) => (s, pal.error),
            };
            self.draw_body_label(pm, t, &msg, ROW_SUB, col, x, fy, w, 2, scale, dy, clip);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_lrc_dirs(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(
            pm,
            t,
            pal,
            "Lyrics folders (.lrc)",
            layout.pad_x,
            layout.sec_lrc_y,
            layout.card_w,
            scale,
            dy,
            clip,
        );
        draw_card(pm, layout.lrc_card.scaled(scale, dy), scale, pal, mask);

        if let Some(empty_r) = layout.lrc_empty_rect {
            self.draw_body_label(
                pm,
                t,
                LRC_EMPTY_STATE,
                ROW_SUB,
                pal.text_secondary,
                empty_r.x,
                empty_r.y,
                empty_r.w,
                4,
                scale,
                dy,
                clip,
            );
            draw_divider(pm, layout, layout.lrc_form_y - 1.0, scale, dy, pal, mask);
        } else {
            let dirs: Vec<String> =
                self.cfg.lrc_dirs.iter().map(|p| p.display().to_string()).collect();
            for (idx, path_str) in dirs.iter().enumerate() {
                let Some(&(ry, rh)) = layout.lrc_dir_rows.get(idx) else { continue };
                let path_y = ry + 15.0;
                let path_w = (layout.inner_w - 96.0).max(80.0);
                self.draw_body_label(
                    pm,
                    t,
                    path_str,
                    ROW_TITLE,
                    pal.text_primary,
                    layout.inner_x,
                    path_y,
                    path_w,
                    1,
                    scale,
                    dy,
                    clip,
                );
                if let Some(cb) = layout.find(ControlId::RemoveLrcDir(idx)) {
                    self.draw_button(pm, t, pal, cb, "Remove", false, scale, dy, clip, mask);
                }
                draw_divider(pm, layout, ry + rh, scale, dy, pal, mask);
            }
        }

        if let Some(inp_cb) = layout.find(ControlId::LrcInput) {
            let has_err = matches!(self.lrc_feedback, Some(Feedback::Error(_)));
            let value = self.folder_input.clone();
            self.draw_text_input(pm, t, pal, inp_cb, value, lrc_placeholder(), has_err, scale, dy, clip, mask);
        }
        if let Some(add_cb) = layout.find(ControlId::AddLrcDir) {
            self.draw_button(pm, t, pal, add_cb, "Add folder", false, scale, dy, clip, mask);
        }

        if let (Some(fy), Some(fb)) = (layout.lrc_feedback_y, self.lrc_feedback.clone()) {
            let (msg, col) = match fb {
                Feedback::Status(s) => (s, pal.success),
                Feedback::Error(s) => (s, pal.error),
            };
            self.draw_body_label(
                pm,
                t,
                &msg,
                ROW_SUB,
                col,
                layout.inner_x,
                fy,
                layout.inner_w,
                2,
                scale,
                dy,
                clip,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_hotkeys(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(
            pm,
            t,
            pal,
            "Keyboard shortcuts",
            layout.pad_x,
            layout.sec_hotkeys_y,
            layout.card_w,
            scale,
            dy,
            clip,
        );
        draw_card(pm, layout.hotkeys_card.scaled(scale, dy), scale, pal, mask);

        let bindings: [String; HOTKEY_LABELS.len()] = [
            self.cfg.hotkeys.toggle_island.clone(),
            self.cfg.hotkeys.toggle_click_through.clone(),
            self.cfg.hotkeys.play_pause.clone(),
            self.cfg.hotkeys.offset_earlier.clone(),
            self.cfg.hotkeys.offset_later.clone(),
            self.cfg.hotkeys.offset_reset.clone(),
            self.cfg.hotkeys.reset_placement.clone(),
        ];

        for idx in 0..HOTKEY_LABELS.len() {
            let (ry, rh) = layout.hotkey_rows[idx];
            let is_rec = self.recording_hotkey == Some(idx);
            let stacked = layout.narrow || is_rec;
            let title_y = if stacked { ry + 10.0 } else { ry + 15.0 };
            let title_w = if stacked { layout.inner_w } else { (layout.inner_w - 180.0).max(80.0) };
            self.draw_body_label(
                pm,
                t,
                HOTKEY_LABELS[idx],
                ROW_TITLE,
                pal.text_primary,
                layout.inner_x,
                title_y,
                title_w,
                1,
                scale,
                dy,
                clip,
            );

            if let Some(cb) = layout.find(ControlId::Hotkey(idx)) {
                self.draw_hotkey_btn(pm, t, pal, cb, &bindings[idx], is_rec, scale, dy, clip, mask);
            }

            if let Some(reason) = self.hotkey_error_for(idx).map(str::to_owned) {
                let err_msg = prefix_error(&reason);
                let ey = ry + rh - if layout.narrow { 30.0 } else { 22.0 };
                self.draw_body_label(
                    pm,
                    t,
                    &err_msg,
                    ROW_SUB,
                    pal.error,
                    layout.inner_x,
                    ey,
                    layout.inner_w,
                    2,
                    scale,
                    dy,
                    clip,
                );
            }
            draw_divider(pm, layout, ry + rh, scale, dy, pal, mask);
        }

        if let Some(cb) = layout.find(ControlId::RestoreHotkeys) {
            self.draw_button(
                pm,
                t,
                pal,
                cb,
                "Restore default shortcuts",
                false,
                scale,
                dy,
                clip,
                mask,
            );
        }
        if let Some(status) = self.hotkey_status.clone() {
            let sy = layout.restore_row_y + 50.0;
            self.draw_body_label(
                pm,
                t,
                &status,
                ROW_SUB,
                pal.success,
                layout.inner_x,
                sy,
                layout.inner_w,
                1,
                scale,
                dy,
                clip,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_about(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        self.draw_section_heading(pm, t, pal, "About", layout.pad_x, layout.sec_about_y, layout.card_w, scale, dy, clip);
        draw_card(pm, layout.about_card.scaled(scale, dy), scale, pal, mask);
        let (x, w) = (layout.inner_x, layout.inner_w);
        let btn = layout.find(ControlId::OpenUpdate).copied();
        for (i, ((ry, rh), (title, sub, lines))) in layout.about_rows.into_iter().zip(ABOUT_ROWS).enumerate() {
            // Text stops short of an inline Download button on the version row.
            let tw = match &btn {
                Some(_) if i == 0 && !layout.narrow => w - 180.0,
                _ => w,
            };
            let failed = matches!(self.update_phase, Some(popup::Phase::Failed(_)));
            let update_sub = match (&self.update, &self.update_phase, i) {
                (Some(_), Some(p), 0) if !matches!(p, popup::Phase::Ready) => Some(p.status(true)),
                (Some(v), _, 0) => Some(format!("{sub} · {v} available")),
                _ => None,
            };
            self.draw_body_label(pm, t, title, ROW_TITLE, pal.text_primary, x, ry + 10.0, tw, 1, scale, dy, clip);
            let sy = ry + 12.0 + ROW_TITLE.line;
            let (sub, ink) = match &update_sub {
                Some(s) => (s.as_str(), if failed { pal.error } else { pal.success }),
                None => (sub, pal.text_secondary),
            };
            self.draw_body_label(pm, t, sub, ROW_SUB, ink, x, sy, tw, lines, scale, dy, clip);
            if let (Some(cb), 0) = (&btn, i) {
                let (label, muted) = match &self.update_phase {
                    Some(popup::Phase::Downloading(..)) => ("Cancel", false),
                    Some(popup::Phase::Installing) => ("Installing…", true),
                    Some(popup::Phase::Failed(_)) => ("Try again", false),
                    _ => ("Download update", false),
                };
                self.draw_button(pm, t, pal, cb, label, muted, scale, dy, clip, mask);
                // Progress runs along the bottom of the button while it downloads and installs.
                if let Some(f) = self.update_phase.as_ref().and_then(popup::Phase::fill) {
                    let v = cb.vis;
                    let track = RectL::new(v.x + 14.0, v.y + v.h - 7.0, v.w - 28.0, 3.0).scaled(scale, dy);
                    fill_rrect(pm, track, 1.5 * scale, pal.seg_track, mask);
                    if f > 0.0 {
                        fill_rrect(pm, RectL { w: (track.w * f).max(track.h), ..track }, 1.5 * scale, pal.accent, mask);
                    }
                }
            }
            if i + 1 < ABOUT_ROWS.len() {
                draw_divider(pm, layout, ry + rh, scale, dy, pal, mask);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_section_heading(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        title: &str,
        x: f32,
        y: f32,
        max_w: f32,
        scale: f32,
        dy: f32,
        clip: Clip,
    ) {
        // iOS grouped-list heading: small, secondary, aligned with the card's row text.
        self.draw_body_label(pm, t, title, SECTION_HEAD, pal.text_secondary, x + 16.0, y + 6.0, max_w - 32.0, 1, scale, dy, clip);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_body_label(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        text: &str,
        st: Style,
        color: Rgba,
        x: f32,
        y: f32,
        max_w: f32,
        lines: usize,
        scale: f32,
        dy: f32,
        clip: Clip,
    ) {
        let py = (y + dy) * scale;
        let est_h = st.line * (lines.max(1) as f32) * scale;
        if py + est_h < clip.1 || py > clip.3 {
            return;
        }
        let lbl = self.labels.next(text);
        lbl.layout(t, st, scale, (max_w * scale).max(1.0), lines);
        let px = (x * scale).round();
        let item_clip = (clip.0.max(px), clip.1, clip.2.min(px + max_w * scale), clip.3);
        t.draw(pm, lbl, (px, py.round()), color, item_clip, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_toggle_row(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        title: &str,
        row_y: f32,
        id: ControlId,
        on: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let title_y = row_y + 15.0;
        let title_w = (layout.inner_w - 94.0).max(80.0);
        self.draw_body_label(
            pm,
            t,
            title,
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            title_y,
            title_w,
            1,
            scale,
            dy,
            clip,
        );
        if let Some(cb) = layout.find(id) {
            self.draw_switch(pm, t, pal, cb, on, scale, dy, clip, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_switch(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        on: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let vr = cb.vis.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        let hovered = self.hover == Some(cb.id);
        let (tw, th) = (48.0, 28.0);
        let track_l = RectL::new(cb.vis.x + cb.vis.w - tw, cb.vis.y + (cb.vis.h - th) / 2.0, tw, th);
        let track = track_l.scaled(scale, dy);
        fill_rrect(pm, track, track.h / 2.0, if on { pal.accent } else { pal.switch_off_bg }, mask);
        if hovered {
            fill_rrect(pm, track, track.h / 2.0, pal.text_primary.alpha(0.1), mask);
        }
        let knob_r = 12.0 * scale;
        let knob_cx = if on { track.x + track.w - 14.0 * scale } else { track.x + 14.0 * scale };
        let knob_cy = track.y + track.h / 2.0;
        // Very soft knob shadow, two faint offset halos instead of a hard drop shadow.
        for (grow, a) in [(2.0, 0.05), (1.0, 0.08)] {
            if let Some(halo) = PathBuilder::from_circle(knob_cx, knob_cy + scale, knob_r + grow * scale) {
                fill_path(pm, &halo, Rgba(0.0, 0.0, 0.0, a), mask);
            }
        }
        if let Some(circle) = PathBuilder::from_circle(knob_cx, knob_cy, knob_r) {
            fill_path(pm, &circle, WHITE, mask);
        }

        // Pair color with an explicit On/Off text state so status is never color-only.
        let lbl = self.labels.next(if on { "On" } else { "Off" });
        lbl.layout(t, CTRL_TEXT, scale, 32.0 * scale, 1);
        let lx = track.x - 10.0 * scale - lbl.width();
        let ly = vr.y + (vr.h - CTRL_TEXT.line * scale) / 2.0;
        t.draw(pm, lbl, (lx.round(), ly.round()), pal.text_secondary, clip, None);

        if self.focus == Some(cb.id) {
            draw_focus_ring(pm, track_l, scale, dy, th / 2.0, pal.accent, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_stepper_row(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        layout: &Layout,
        title: &str,
        row_y: f32,
        val_rect: RectL,
        val_text: &str,
        dec_id: ControlId,
        inc_id: ControlId,
        at_min: bool,
        at_max: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let title_y = if layout.narrow { row_y + 10.0 } else { row_y + 15.0 };
        let title_w = if layout.narrow { layout.inner_w } else { (layout.inner_w - 180.0).max(80.0) };
        self.draw_body_label(
            pm,
            t,
            title,
            ROW_TITLE,
            pal.text_primary,
            layout.inner_x,
            title_y,
            title_w,
            1,
            scale,
            dy,
            clip,
        );
        let (Some(dec), Some(inc)) = (layout.find(dec_id).copied(), layout.find(inc_id).copied()) else {
            return;
        };
        let outer = RectL::new(dec.vis.x, dec.vis.y, inc.vis.x + inc.vis.w - dec.vis.x, dec.vis.h);
        let vr = outer.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        ctrl_surface(pm, vr, R_PILL * scale, scale, pal.ctrl_rgba, pal, mask);
        for (cb, plus, muted) in [(dec, false, at_min), (inc, true, at_max)] {
            let br = cb.vis.scaled(scale, dy);
            if self.hover == Some(cb.id) && !muted {
                fill_rrect(pm, br.inflate(-4.0 * scale), R_PILL * scale, pal.hover_rgba, mask);
            }
            let ink = if muted { pal.text_secondary.alpha(0.5) } else { pal.text_primary };
            draw_sign(pm, br.x + br.w / 2.0, br.y + br.h / 2.0, plus, scale, ink, mask);
            if self.focus == Some(cb.id) {
                draw_focus_ring(pm, cb.vis, scale, dy, R_PILL, pal.accent, mask);
            }
        }
        let val = val_rect.scaled(scale, dy);
        let lbl = self.labels.next(val_text);
        lbl.layout(t, VALUE_TEXT, scale, val.w.max(1.0), 1);
        let tx = val.x + ((val.w - lbl.width()) / 2.0).max(0.0);
        let ty = val.y + (val.h - VALUE_TEXT.line * scale) / 2.0;
        t.draw(pm, lbl, (tx.round(), ty.round()), pal.text_primary, clip, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_segment_btn(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        label: &str,
        active: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let vr = cb.vis.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        let r = vr.h / 2.0;
        if active {
            ctrl_surface(pm, vr, r, scale, pal.seg_active, pal, mask);
        } else if self.hover == Some(cb.id) {
            fill_rrect(pm, vr, r, pal.hover_rgba, mask);
        }
        let ink = if active { pal.accent_text } else { pal.text_secondary };
        let lbl = self.labels.next(label);
        lbl.layout(t, CTRL_TEXT, scale, (vr.w - 10.0 * scale).max(1.0), 1);
        let tx = vr.x + ((vr.w - lbl.width()) / 2.0).max(4.0 * scale);
        let ty = vr.y + (vr.h - CTRL_TEXT.line * scale) / 2.0;
        t.draw(pm, lbl, (tx.round(), ty.round()), ink, clip, None);

        if self.focus == Some(cb.id) {
            draw_focus_ring(pm, cb.vis, scale, dy, cb.vis.h / 2.0, pal.accent, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_button(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        label: &str,
        muted: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let ink = if muted { pal.text_secondary.alpha(0.5) } else { pal.text_primary };
        let hovered = self.hover == Some(cb.id) && !muted;
        self.draw_labeled_ctrl(pm, t, pal, cb, label, ink, hovered, None, scale, dy, clip, mask);
    }

    /// Shared look of buttons and shortcut fields: pill glass surface, optional outline, centered label.
    #[allow(clippy::too_many_arguments)]
    fn draw_labeled_ctrl(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        label: &str,
        ink: Rgba,
        hovered: bool,
        border: Option<Rgba>,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let vr = cb.vis.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        let fill = if hovered { pal.hover_rgba } else { pal.ctrl_rgba };
        ctrl_surface(pm, vr, R_PILL * scale, scale, fill, pal, mask);
        if let Some(c) = border {
            outline(pm, vr, R_PILL * scale, scale, c, mask);
        }

        let pad = 14.0 * scale;
        let lbl = self.labels.next(label);
        lbl.layout(t, CTRL_TEXT, scale, (vr.w - 2.0 * pad).max(1.0), 1);
        let tx = vr.x + ((vr.w - lbl.width()) / 2.0).max(pad);
        let ty = vr.y + (vr.h - CTRL_TEXT.line * scale) / 2.0;
        let btn_clip = (clip.0.max(vr.x + 4.0 * scale), clip.1, clip.2.min(vr.x + vr.w - 4.0 * scale), clip.3);
        t.draw(pm, lbl, (tx.round(), ty.round()), ink, btn_clip, None);

        if self.focus == Some(cb.id) && self.recording_hotkey.is_none_or(|i| cb.id != ControlId::Hotkey(i)) {
            draw_focus_ring(pm, cb.vis, scale, dy, R_PILL, pal.accent, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_selector_btn(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        value: &str,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let vr = cb.vis.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        let fill = if self.hover == Some(cb.id) { pal.hover_rgba } else { pal.ctrl_rgba };
        ctrl_surface(pm, vr, R_PILL * scale, scale, fill, pal, mask);

        let pad_l = 16.0 * scale;
        let chevron_space = 26.0 * scale;
        let avail_w = (vr.w - pad_l - chevron_space).max(1.0);
        let lbl = self.labels.next(value);
        lbl.layout(t, CTRL_TEXT, scale, avail_w, 1);
        let ty = vr.y + (vr.h - CTRL_TEXT.line * scale) / 2.0;
        let btn_clip = (clip.0.max(vr.x + pad_l), clip.1, clip.2.min(vr.x + vr.w - chevron_space), clip.3);
        t.draw(pm, lbl, ((vr.x + pad_l).round(), ty.round()), pal.text_primary, btn_clip, None);

        draw_selector_arrows(pm, vr.x + vr.w - 14.0 * scale, vr.y + vr.h / 2.0, scale, pal.text_secondary, mask);

        if self.focus == Some(cb.id) {
            draw_focus_ring(pm, cb.vis, scale, dy, R_PILL, pal.accent, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_hotkey_btn(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        accel: &str,
        recording: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let trimmed = accel.trim();
        let (text, ink) = if recording {
            // The accent outline marks recording; the prompt keeps primary ink for AA on hovered glass.
            (CAPTURE_PROMPT, pal.text_primary)
        } else if trimmed.is_empty() {
            ("Disabled", pal.text_secondary)
        } else {
            (trimmed, pal.text_primary)
        };
        let hovered = recording || self.hover == Some(cb.id);
        let border = recording.then_some(pal.accent);
        self.draw_labeled_ctrl(pm, t, pal, cb, text, ink, hovered, border, scale, dy, clip, mask);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_input(
        &mut self,
        pm: &mut Pixmap,
        t: &mut Text,
        pal: &Palette,
        cb: &ControlBox,
        value: String,
        placeholder: &str,
        has_err: bool,
        scale: f32,
        dy: f32,
        clip: Clip,
        mask: Option<&Mask>,
    ) {
        let vr = cb.vis.scaled(scale, dy);
        if vr.y + vr.h < clip.1 || vr.y > clip.3 {
            return;
        }
        let focused = self.focus == Some(cb.id);
        let hovered = self.hover == Some(cb.id);

        ctrl_surface(pm, vr, R_INPUT * scale, scale, pal.input_rgba, pal, mask);
        if has_err {
            outline(pm, vr, R_INPUT * scale, scale, pal.error, mask);
        } else if hovered && !focused {
            outline(pm, vr, R_INPUT * scale, scale, pal.text_secondary, mask);
        }
        if focused {
            draw_focus_ring(pm, cb.vis, scale, dy, R_INPUT, pal.accent, mask);
        }

        let inner_x0 = vr.x + 12.0 * scale;
        let inner_x1 = (vr.x + vr.w - 12.0 * scale).max(inner_x0 + 1.0);
        let avail = inner_x1 - inner_x0;
        let inp_clip: Clip = (clip.0.max(inner_x0), clip.1, clip.2.min(inner_x1), clip.3);
        let ty = vr.y + (vr.h - INPUT_TEXT.line * scale) / 2.0;
        let caret = |pm: &mut Pixmap, x: f32| {
            let h = INPUT_TEXT.line * scale;
            fill_rect_px(pm, x.round(), ty.round(), (1.5 * scale).max(1.0), h, pal.accent, mask);
        };

        if value.is_empty() {
            let caret_offset = if focused { 4.0 * scale } else { 0.0 };
            let lbl = self.labels.next(placeholder);
            lbl.layout(t, INPUT_TEXT, scale, (avail - caret_offset).max(1.0), 1);
            t.draw(pm, lbl, ((inner_x0 + caret_offset).round(), ty.round()), pal.text_secondary, inp_clip, None);
            if focused {
                caret(pm, inner_x0);
            }
        } else {
            let lbl = self.labels.next(&value);
            if focused {
                // Keep the end of long paths and the caret visible while typing.
                lbl.layout(t, INPUT_TEXT, scale, 4096.0 * scale, 1);
                let w = lbl.width();
                let tx = if w + 4.0 * scale <= avail { inner_x0 } else { inner_x1 - w - 4.0 * scale };
                t.draw(pm, lbl, (tx.round(), ty.round()), pal.text_primary, inp_clip, None);
                caret(pm, (tx + w + 1.5 * scale).min(inner_x1 - 2.0 * scale));
            } else {
                lbl.layout(t, INPUT_TEXT, scale, avail, 1);
                t.draw(pm, lbl, (inner_x0.round(), ty.round()), pal.text_primary, inp_clip, None);
            }
        }
    }
}

fn sanitize_w(win_w: f32) -> f32 {
    if win_w.is_finite() && win_w > 0.0 {
        win_w
    } else {
        DEFAULT_W
    }
}

fn close_hit_rect(win_w: f32) -> RectL {
    // Centred on the 36px glass close button (see compute_layout), 44x44 target.
    let pad_x = if win_w < NARROW_W { 16.0 } else { 24.0 };
    RectL::new((win_w - pad_x - 40.0).max(0.0), 14.0, 44.0, 44.0)
}

fn push_toggle_control(
    controls: &mut Vec<ControlBox>,
    id: ControlId,
    inner_x: f32,
    inner_w: f32,
    toggle_w: f32,
    row_y: f32,
) {
    let (vx, vy) = (inner_x + inner_w - toggle_w, row_y + 6.0);
    controls.push(ControlBox {
        id,
        in_header: false,
        vis: RectL::new(vx, vy, toggle_w, 36.0),
        hit: RectL::new(vx, vy - 4.0, toggle_w, 44.0),
    });
}

fn push_stepper_controls(
    controls: &mut Vec<ControlBox>,
    dec_id: ControlId,
    inc_id: ControlId,
    narrow: bool,
    inner_x: f32,
    inner_w: f32,
    row_y: f32,
) -> RectL {
    // Joined control: [− value +] share one outline, so no gaps between the parts.
    let btn_w = 44.0;
    let val_w = 72.0;
    let gap = 0.0;
    let total_w = 2.0 * btn_w + val_w + 2.0 * gap;
    let (sx, sy) = if narrow {
        (inner_x, row_y + 34.0)
    } else {
        (inner_x + inner_w - total_w, row_y + 6.0)
    };
    controls.push(ControlBox {
        id: dec_id,
        in_header: false,
        vis: RectL::new(sx, sy, btn_w, 36.0),
        hit: RectL::new(sx, sy - 4.0, btn_w, 44.0),
    });
    let val_rect = RectL::new(sx + btn_w + gap, sy, val_w, 36.0);
    let ix = sx + btn_w + gap + val_w + gap;
    controls.push(ControlBox {
        id: inc_id,
        in_header: false,
        vis: RectL::new(ix, sy, btn_w, 36.0),
        hit: RectL::new(ix, sy - 4.0, btn_w, 44.0),
    });
    val_rect
}

/// Right-aligned button of a list row of height `rh`.
fn push_row_button(controls: &mut Vec<ControlBox>, id: ControlId, inner_x: f32, inner_w: f32, ry: f32, rh: f32) {
    let (bx, by, bw) = (inner_x + inner_w - 84.0, ry + (rh - 36.0) / 2.0, 84.0);
    controls.push(ControlBox {
        id,
        in_header: false,
        vis: RectL::new(bx, by, bw, 36.0),
        hit: RectL::new(bx, by - 4.0, bw, 44.0),
    });
}

/// Text input with its Add button; returns the form's height.
fn push_input_form(
    controls: &mut Vec<ControlBox>,
    input_id: ControlId,
    add_id: ControlId,
    narrow: bool,
    inner_x: f32,
    inner_w: f32,
    y: f32,
) -> f32 {
    let iy = y + 12.0;
    let (inp_w, add, h) = if narrow {
        (inner_w, RectL::new(inner_x, iy + 44.0, inner_w, 36.0), 104.0)
    } else {
        let add_w = 108.0;
        let inp_w = (inner_w - add_w - 8.0).max(120.0);
        (inp_w, RectL::new(inner_x + inp_w + 8.0, iy, add_w, 36.0), 60.0)
    };
    controls.push(ControlBox {
        id: input_id,
        in_header: false,
        vis: RectL::new(inner_x, iy, inp_w, 36.0),
        hit: RectL::new(inner_x, iy - 4.0, inp_w, 44.0),
    });
    controls.push(ControlBox {
        id: add_id,
        in_header: false,
        vis: add,
        hit: RectL::new(add.x, add.y - 4.0, add.w, 44.0),
    });
    h
}

fn fmt_offset_ms(ms: i64) -> String {
    if ms < 0 {
        format!("\u{2212}{} ms", ms.unsigned_abs())
    } else {
        format!("+{ms} ms")
    }
}

fn prefix_error(msg: &str) -> String {
    let trimmed = msg.trim();
    if trimmed.len() >= 6 && trimmed[..6].eq_ignore_ascii_case("error:") {
        trimmed.to_owned()
    } else {
        format!("Error: {trimmed}")
    }
}

fn color_of(c: Rgba) -> Color {
    Color::from_rgba(c.0, c.1, c.2, c.3.clamp(0.0, 1.0)).unwrap_or(Color::WHITE)
}

fn paint_of(c: Rgba) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(color_of(c));
    paint
}

/// Vertical gradient from `top` at physical y0 to `bottom` at y1.
fn vgrad_paint(top: Rgba, bottom: Rgba, y0: f32, y1: f32) -> Paint<'static> {
    let shader = LinearGradient::new(
        Point::from_xy(0.0, y0),
        Point::from_xy(0.0, y1.max(y0 + 1.0)),
        vec![GradientStop::new(0.0, color_of(top)), GradientStop::new(1.0, color_of(bottom))],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or(Shader::SolidColor(color_of(top)));
    Paint { shader, ..Paint::default() }
}

fn fill_path(pm: &mut Pixmap, path: &tiny_skia::Path, c: Rgba, mask: Option<&Mask>) {
    let paint = paint_of(c);
    pm.fill_path(path, &paint, FillRule::Winding, Transform::identity(), mask);
}

fn fill_rrect(pm: &mut Pixmap, r: RectL, radius: f32, c: Rgba, mask: Option<&Mask>) {
    if let Some(path) = rrect(r.x, r.y, r.w, r.h, radius) {
        fill_path(pm, &path, c, mask);
    }
}

fn stroke_rrect(pm: &mut Pixmap, r: RectL, radius: f32, width: f32, c: Rgba, mask: Option<&Mask>) {
    let Some(path) = rrect(r.x, r.y, r.w, r.h, radius) else { return };
    let paint = paint_of(c);
    let stroke = Stroke { width: width.max(1.0), ..Stroke::default() };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), mask);
}

fn fill_rect_px(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: Rgba, mask: Option<&Mask>) {
    let Some(rect) = Rect::from_xywh(x, y, w, h) else { return };
    let paint = paint_of(c);
    pm.fill_rect(rect, &paint, Transform::identity(), mask);
}

/// Window glass (physical px): base gradient, soft top-left light bloom, specular sheen on the top 45%.
fn paint_window_glass(pm: &mut Pixmap, pal: &Palette, pw: f32, ph: f32) {
    let Some(full) = Rect::from_xywh(0.0, 0.0, pw, ph) else { return };
    pm.fill_rect(full, &vgrad_paint(pal.bg_top, pal.bg_bottom, 0.0, ph), Transform::identity(), None);
    let c = Point::from_xy(pw * 0.08, ph * 0.02);
    if let Some(shader) = RadialGradient::new(
        c,
        0.0,
        c,
        pw * 1.1,
        vec![GradientStop::new(0.0, color_of(pal.bloom)), GradientStop::new(1.0, color_of(pal.bloom.alpha(0.0)))],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let paint = Paint { shader, ..Paint::default() };
        pm.fill_rect(full, &paint, Transform::identity(), None);
    }
    let sheen = vgrad_paint(pal.specular, pal.specular.alpha(0.0), 0.0, ph * 0.45);
    pm.fill_rect(full, &sheen, Transform::identity(), None);
}

/// Liquid-glass edge (physical px): separating hairline on the edge, top-lit gradient rim just inside it.
fn glass_rim(pm: &mut Pixmap, r: RectL, radius: f32, scale: f32, pal: &Palette, strength: f32, mask: Option<&Mask>) {
    let w = scale.max(1.0);
    outline(pm, r, radius, scale, pal.hairline, mask);
    let inner = r.inflate(-1.5 * w);
    let Some(path) = rrect(inner.x, inner.y, inner.w, inner.h, (radius - 1.5 * w).max(0.0)) else { return };
    let paint = vgrad_paint(pal.rim_top.alpha(strength), pal.rim_bottom.alpha(strength), r.y, r.y + r.h);
    pm.stroke_path(&path, &paint, &Stroke { width: w, ..Stroke::default() }, Transform::identity(), mask);
}

/// Crisp 1px line just inside a rounded rect's edge (physical px).
fn outline(pm: &mut Pixmap, r: RectL, radius: f32, scale: f32, c: Rgba, mask: Option<&Mask>) {
    let w = scale.max(1.0);
    stroke_rrect(pm, r.inflate(-w / 2.0), (radius - w / 2.0).max(0.0), w, c, mask);
}

fn draw_card(pm: &mut Pixmap, r: RectL, scale: f32, pal: &Palette, mask: Option<&Mask>) {
    fill_rrect(pm, r, R_CARD * scale, pal.card_rgba, mask);
    glass_rim(pm, r, R_CARD * scale, scale, pal, 1.0, mask);
}

/// Glass control: translucent fill with the rim at half strength (`r` and `radius` in physical px).
fn ctrl_surface(pm: &mut Pixmap, r: RectL, radius: f32, scale: f32, fill: Rgba, pal: &Palette, mask: Option<&Mask>) {
    fill_rrect(pm, r, radius, fill, mask);
    glass_rim(pm, r, radius, scale, pal, 0.5, mask);
}

/// Vector minus / plus for steppers, so the glyphs don't depend on the font's math signs.
fn draw_sign(pm: &mut Pixmap, cx: f32, cy: f32, plus: bool, scale: f32, c: Rgba, mask: Option<&Mask>) {
    let d = 5.5 * scale;
    let mut pb = PathBuilder::new();
    pb.move_to(cx - d, cy);
    pb.line_to(cx + d, cy);
    if plus {
        pb.move_to(cx, cy - d);
        pb.line_to(cx, cy + d);
    }
    let Some(path) = pb.finish() else { return };
    let stroke = Stroke { width: (1.6 * scale).max(1.0), line_cap: LineCap::Round, ..Stroke::default() };
    pm.stroke_path(&path, &paint_of(c), &stroke, Transform::identity(), mask);
}

fn draw_divider(
    pm: &mut Pixmap,
    layout: &Layout,
    y_logical: f32,
    scale: f32,
    dy: f32,
    pal: &Palette,
    mask: Option<&Mask>,
) {
    // iOS-style: inset from the left (row text), running to the card's right edge.
    let x = (layout.inner_x * scale).round();
    fill_rect_px(
        pm,
        x,
        ((y_logical + dy) * scale).round(),
        ((layout.pad_x + layout.card_w) * scale).round() - x,
        scale.max(1.0),
        pal.divider,
        mask,
    );
}

fn draw_focus_ring(
    pm: &mut Pixmap,
    vis_logical: RectL,
    scale: f32,
    dy: f32,
    base_radius: f32,
    accent: Rgba,
    mask: Option<&Mask>,
) {
    // Inflate outside the control edge so the 2px ring stays distinct even on active accent fills.
    let outer = vis_logical.inflate(2.5).scaled(scale, dy);
    stroke_rrect(pm, outer, (base_radius + 2.5) * scale, 2.0 * scale, accent, mask);
}

fn draw_close_icon(pm: &mut Pixmap, cx: f32, cy: f32, scale: f32, c: Rgba) {
    let d = 5.0 * scale;
    let mut pb = PathBuilder::new();
    pb.move_to(cx - d, cy - d);
    pb.line_to(cx + d, cy + d);
    pb.move_to(cx + d, cy - d);
    pb.line_to(cx - d, cy + d);
    let Some(path) = pb.finish() else { return };
    let paint = paint_of(c);
    let stroke = Stroke { width: (1.6 * scale).max(1.2), line_cap: LineCap::Round, ..Stroke::default() };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
}

fn draw_selector_arrows(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    c: Rgba,
    mask: Option<&Mask>,
) {
    let dx = 3.2 * scale;
    let dy_step = 2.6 * scale;
    let gap = 2.2 * scale;
    let mut pb = PathBuilder::new();
    // Up chevron
    pb.move_to(cx - dx, cy - gap);
    pb.line_to(cx, cy - gap - dy_step);
    pb.line_to(cx + dx, cy - gap);
    // Down chevron
    pb.move_to(cx - dx, cy + gap);
    pb.line_to(cx, cy + gap + dy_step);
    pb.line_to(cx + dx, cy + gap);
    let Some(path) = pb.finish() else { return };
    let paint = paint_of(c);
    let stroke = Stroke { width: (1.5 * scale).max(1.0), line_cap: LineCap::Round, ..Stroke::default() };
    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), mask);
}

fn read_clipboard_text() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            if let Some(s) = run_paste_cmd("wl-paste", &["--no-newline"]) {
                return Some(s);
            }
        }
        run_paste_cmd("xclip", &["-selection", "clipboard", "-o"])
            .or_else(|| run_paste_cmd("xsel", &["-ob"]))
    }
    #[cfg(target_os = "macos")]
    {
        run_paste_cmd("pbpaste", &[])
    }
    #[cfg(windows)]
    {
        run_paste_cmd("powershell", &["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard"])
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        None
    }
}

fn run_paste_cmd(program: &str, args: &[&str]) -> Option<String> {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8(out.stdout).ok()?;
    let clean: String = raw
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn press_named(
        s: &mut Settings,
        named: NamedKey,
        mods: ModifiersState,
        win_h: f32,
    ) -> (Vec<UiAction>, bool, bool) {
        let code = match named {
            NamedKey::Tab => KeyCode::Tab,
            NamedKey::Escape => KeyCode::Escape,
            NamedKey::Enter => KeyCode::Enter,
            NamedKey::Space => KeyCode::Space,
            NamedKey::Backspace => KeyCode::Backspace,
            NamedKey::Delete => KeyCode::Delete,
            NamedKey::ArrowLeft => KeyCode::ArrowLeft,
            NamedKey::ArrowRight => KeyCode::ArrowRight,
            NamedKey::ArrowUp => KeyCode::ArrowUp,
            NamedKey::ArrowDown => KeyCode::ArrowDown,
            NamedKey::PageUp => KeyCode::PageUp,
            NamedKey::PageDown => KeyCode::PageDown,
            NamedKey::Home => KeyCode::Home,
            NamedKey::End => KeyCode::End,
            _ => KeyCode::F24,
        };
        s.handle_key(ElementState::Pressed, &Key::Named(named), PhysicalKey::Code(code), None, mods, win_h)
    }

    fn click_control(
        s: &mut Settings,
        id: ControlId,
        win_w: f32,
        win_h: f32,
    ) -> (Vec<UiAction>, bool, bool) {
        let layout = s.compute_layout(win_w);
        let ctrl = layout.find(id).expect("control exists in layout");
        if ctrl.in_header {
            let cx = ctrl.hit.x + ctrl.hit.w / 2.0;
            let cy = ctrl.hit.y + ctrl.hit.h / 2.0;
            return s.on_mouse_down(cx, cy, win_w, win_h);
        }
        // Scroll the target control into the visible body viewport before clicking its center.
        let body_h = win_h - HEADER_H;
        s.scroll_y = (ctrl.vis.y - body_h / 2.0).clamp(0.0, layout.max_scroll(win_h));
        let cx = ctrl.hit.x + ctrl.hit.w / 2.0;
        let cy = HEADER_H + (ctrl.hit.y - s.scroll_y) + ctrl.hit.h / 2.0;
        s.on_mouse_down(cx, cy, win_w, win_h)
    }

    /// Review aid: `cargo test render_settings_png -- --ignored` writes /tmp/lyrics-settings-{dark,light}.png
    /// (full content height) and /tmp/lyrics-settings-states.png (narrow, hover/focus/error states).
    #[test]
    #[ignore]
    fn render_settings_png() {
        let mut cfg = Config::default();
        cfg.lrc_dirs.push(PathBuf::from("/music/lyrics"));
        cfg.players[1].enabled = false;
        cfg.players.push(PlayerEntry { name: "Deezer".into(), enabled: true });
        let mut s = Settings::new(&cfg, true);
        let vlc = PlayerChoice { id: "org.mpris.MediaPlayer2.vlc".into(), name: "VLC media player".into(), followed: false };
        s.set_players(vec![vlc]);
        s.set_status_line("Spotify · Daft Punk - Digital Love");
        s.update = Some("0.3.0".into());
        let mut t = Text::new();
        for (name, light) in [("dark", false), ("light", true)] {
            let h = HEADER_H + s.compute_layout(DEFAULT_W).content_h;
            let mut pm = Pixmap::new(DEFAULT_W as u32, h as u32).unwrap();
            s.render(&mut pm, &mut t, 1.0, light);
            pm.save_png(format!("/tmp/lyrics-settings-{name}.png")).unwrap();
        }
        s.hover = Some(ControlId::ToggleKaraoke);
        s.focus = Some(ControlId::MaxWidthInc);
        s.players_feedback = Some(Feedback::Error("Error: Spotify is already in the list".into()));
        let h = HEADER_H + s.compute_layout(380.0).content_h;
        let mut pm = Pixmap::new(760, (h * 2.0) as u32).unwrap();
        s.render(&mut pm, &mut t, 2.0, false);
        pm.save_png("/tmp/lyrics-settings-states.png").unwrap();
    }

    #[test]
    fn responsive_narrow_and_wide_layouts_have_no_overflow_or_overlap() {
        let mut cfg = Config::default();
        cfg.ui.offset_ms = 250;
        cfg.lrc_dirs.push(PathBuf::from("/music/lyrics"));
        let mut s = Settings::new(&cfg, false);
        s.set_hotkey_errors(vec![(2, "Shortcut already in use".into())]);
        s.set_autostart_error(Some("Desktop entry write denied".into()));

        let narrow = s.compute_layout(380.0);
        let wide = s.compute_layout(520.0);
        assert!(narrow.narrow);
        assert!(!wide.narrow);
        assert!(narrow.content_h > wide.content_h, "stacked narrow layout grows vertically");

        let narrow_island = narrow.find(ControlId::ToggleIsland).unwrap();
        assert!(narrow_island.vis.x > narrow.inner_x + 150.0, "switches stay inline even when narrow");
        let narrow_step = narrow.find(ControlId::MaxWidthDec).unwrap();
        let wide_step = wide.find(ControlId::MaxWidthDec).unwrap();
        assert_eq!(narrow_step.vis.x, narrow.inner_x, "narrow stepper stacks beneath label");
        assert!(wide_step.vis.x > wide.inner_x + 200.0, "wide stepper aligns to right column");

        for (w, layout) in [(MIN_W, s.compute_layout(MIN_W)), (380.0, narrow), (520.0, wide)] {
            for c in &layout.controls {
                assert!(c.vis.x >= 0.0 && c.vis.x + c.vis.w <= w, "vis overflow on {:?} at {w}", c.id);
                assert!(c.hit.x >= 0.0 && c.hit.x + c.hit.w <= w, "hit overflow on {:?} at {w}", c.id);
                assert!(c.vis.h >= 36.0, "visual height >= 36px on {:?}", c.id);
                assert!(c.hit.h >= 44.0 && c.hit.w >= 44.0, "44x44 tap target on {:?}", c.id);
            }
            let body_ctrls: Vec<&ControlBox> =
                layout.controls.iter().filter(|c| !c.in_header).collect();
            for i in 0..body_ctrls.len() {
                for j in (i + 1)..body_ctrls.len() {
                    assert!(
                        !body_ctrls[i].hit.intersects(&body_ctrls[j].hit),
                        "hit boxes {:?} and {:?} overlap at width {w}",
                        body_ctrls[i].id,
                        body_ctrls[j].id,
                    );
                }
            }
        }

        // Render smoke test across both themes and responsive widths.
        let mut text = Text::new();
        for (w, light) in [(380u32, false), (380u32, true), (520u32, false), (520u32, true)] {
            let mut pm = Pixmap::new(w, DEFAULT_H as u32).unwrap();
            s.render(&mut pm, &mut text, 1.0, light);
        }
    }

    #[test]
    fn keyboard_tab_traversal_and_escape_behavior() {
        let cfg = Config::default();
        let mut s = Settings::new(&cfg, false);
        let win_h = DEFAULT_H;
        let expected_order: Vec<ControlId> =
            s.compute_layout(DEFAULT_W).controls.iter().map(|c| c.id).collect();
        assert!(expected_order.len() >= 24);

        for &expected in &expected_order {
            let (actions, close, redraw) = press_named(&mut s, NamedKey::Tab, ModifiersState::empty(), win_h);
            assert!(actions.is_empty());
            assert!(!close);
            assert!(redraw);
            assert_eq!(s.focus, Some(expected));

            let layout = s.compute_layout(DEFAULT_W);
            let ctrl = layout.find(expected).unwrap();
            if !ctrl.in_header {
                let body_h = win_h - HEADER_H;
                assert!(ctrl.vis.y >= s.scroll_y, "{expected:?} scrolled above top");
                assert!(ctrl.vis.y + ctrl.vis.h <= s.scroll_y + body_h, "{expected:?} below viewport");
            }
        }
        assert!(s.scroll_y > 0.0, "Tab down to bottom controls auto-scrolls panel");

        // Next Tab wraps back to the first control; Shift+Tab steps back to the last control.
        press_named(&mut s, NamedKey::Tab, ModifiersState::empty(), win_h);
        assert_eq!(s.focus, Some(expected_order[0]));
        press_named(&mut s, NamedKey::Tab, ModifiersState::SHIFT, win_h);
        assert_eq!(s.focus, Some(*expected_order.last().unwrap()));

        // 1. Escape while recording a hotkey cancels recording without closing.
        s.focus = Some(ControlId::Hotkey(0));
        press_named(&mut s, NamedKey::Enter, ModifiersState::empty(), win_h);
        assert!(s.is_recording_hotkey());
        let (_, close, redraw) = press_named(&mut s, NamedKey::Escape, ModifiersState::empty(), win_h);
        assert!(!s.is_recording_hotkey());
        assert!(!close);
        assert!(redraw);

        // Capturing a valid shortcut emits SetHotkeys; Backspace disables it.
        press_named(&mut s, NamedKey::Space, ModifiersState::empty(), win_h);
        assert!(s.is_recording_hotkey());
        let (actions, close, _) = s.handle_key(
            ElementState::Pressed,
            &Key::Character("k".into()),
            PhysicalKey::Code(KeyCode::KeyK),
            Some("k"),
            ModifiersState::CONTROL | ModifiersState::ALT,
            win_h,
        );
        assert!(!close);
        assert!(!s.is_recording_hotkey());
        assert_eq!(actions.len(), 1);
        assert!(matches!(&actions[0], UiAction::SetHotkeys(hk) if hk.toggle_island == "Ctrl+Alt+K"));

        press_named(&mut s, NamedKey::Enter, ModifiersState::empty(), win_h);
        let (actions, _, _) = press_named(&mut s, NamedKey::Backspace, ModifiersState::empty(), win_h);
        assert!(matches!(&actions[0], UiAction::SetHotkeys(hk) if hk.toggle_island.is_empty()));

        // 2. Escape while folder input is focused clears focus first without closing.
        s.focus = Some(ControlId::LrcInput);
        let (_, close, redraw) = press_named(&mut s, NamedKey::Escape, ModifiersState::empty(), win_h);
        assert_eq!(s.focus, None);
        assert!(!close);
        assert!(redraw);

        // 3. Escape when idle requests window close.
        let (_, close, _) = press_named(&mut s, NamedKey::Escape, ModifiersState::empty(), win_h);
        assert!(close);
    }

    #[test]
    fn lrc_folder_validation_and_addition() {
        let cfg = Config::default();
        let mut s = Settings::new(&cfg, false);
        let win_h = DEFAULT_H;

        // Focus LrcInput, type a non-existent folder path, and submit with Enter.
        let _ = click_control(&mut s, ControlId::LrcInput, DEFAULT_W, win_h);
        let missing = "/nonexistent/lyrics-island-missing-folder-test";
        s.handle_key(
            ElementState::Pressed,
            &Key::Character(missing.into()),
            PhysicalKey::Code(KeyCode::Slash),
            Some(missing),
            ModifiersState::empty(),
            win_h,
        );
        let (actions, close, redraw) = press_named(&mut s, NamedKey::Enter, ModifiersState::empty(), win_h);
        assert!(actions.is_empty());
        assert!(!close);
        assert!(redraw);
        assert!(
            matches!(&s.lrc_feedback, Some(Feedback::Error(msg)) if msg.starts_with("Error: folder not found")),
            "expected text-first folder error, got {:?}",
            s.lrc_feedback
        );

        // Clear input and add a real temporary directory.
        press_named(&mut s, NamedKey::Delete, ModifiersState::empty(), win_h);
        let dir = std::env::temp_dir().join(format!("lyrics-island-lrc-ui-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let dir_str = dir.to_string_lossy().into_owned();

        s.handle_key(
            ElementState::Pressed,
            &Key::Character(dir_str.as_str().into()),
            PhysicalKey::Code(KeyCode::Slash),
            Some(&dir_str),
            ModifiersState::empty(),
            win_h,
        );
        let (actions, close, _) = click_control(&mut s, ControlId::AddLrcDir, DEFAULT_W, win_h);
        assert!(!close);
        assert_eq!(actions, vec![UiAction::SetLrcDirs(vec![dir.clone()])]);
        assert_eq!(s.lrc_feedback, Some(Feedback::Status("Status: Folder added".into())));

        // Remove the configured folder via its Remove button.
        let (actions, _, _) = click_control(&mut s, ControlId::RemoveLrcDir(0), DEFAULT_W, win_h);
        assert_eq!(actions, vec![UiAction::SetLrcDirs(Vec::new())]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn players_rows_switch_remove_add_and_follow() {
        let cfg = Config::default();
        let mut s = Settings::new(&cfg, false);
        let (w, h) = (DEFAULT_W, DEFAULT_H);
        let layout = s.compute_layout(w);
        assert!(layout.find(ControlId::RemovePlayer(0)).is_none(), "built-ins can't be removed");

        let (actions, _, _) = click_control(&mut s, ControlId::TogglePlayer(2), w, h);
        let mut want = cfg.players.clone();
        want[2].enabled = false;
        assert_eq!(actions, vec![UiAction::SetPlayers(want.clone())]);

        // A running app no entry covers gets a Follow row; browsers don't.
        s.set_players(vec![
            PlayerChoice { id: "org.mpris.MediaPlayer2.vlc".into(), name: "VLC".into(), followed: false },
            PlayerChoice { id: "org.mpris.MediaPlayer2.chromium.instance9".into(), name: "Chromium".into(), followed: false },
        ]);
        assert_eq!(s.player_hints().collect::<Vec<_>>(), [0]);
        let (actions, _, _) = click_control(&mut s, ControlId::AddPlayerHint(0), w, h);
        want.push(PlayerEntry { name: "VLC".into(), enabled: true });
        assert_eq!(actions, vec![UiAction::SetPlayers(want.clone())]);
        assert_eq!(s.player_hints().count(), 0);

        // Typing an existing but switched-off name turns it back on; custom rows can be removed.
        s.player_input = "spotify".into();
        let (actions, _, _) = click_control(&mut s, ControlId::AddPlayer, w, h);
        want[2].enabled = true;
        assert_eq!(actions, vec![UiAction::SetPlayers(want.clone())]);
        let (actions, _, _) = click_control(&mut s, ControlId::RemovePlayer(6), w, h);
        want.pop();
        assert_eq!(actions, vec![UiAction::SetPlayers(want)]);
    }

    #[test]
    fn theme_steppers_and_reset_positions_emit_exact_actions() {
        let cfg = Config::default();
        let mut s = Settings::new(&cfg, false);
        s.set_players(vec![
            PlayerChoice { id: "spotify".into(), name: "Spotify".into(), followed: true },
            PlayerChoice { id: "vlc".into(), name: "VLC".into(), followed: false },
        ]);

        // Header drag vs Close button hit areas.
        assert!(s.is_drag_header(24.0, 24.0, DEFAULT_W));
        assert!(!s.is_drag_header(DEFAULT_W - 20.0, 24.0, DEFAULT_W));
        assert!(!s.is_drag_header(24.0, HEADER_H + 10.0, DEFAULT_W));

        // Theme segmented control.
        let (actions, close, _) = click_control(&mut s, ControlId::ThemeDark, DEFAULT_W, DEFAULT_H);
        assert!(!close);
        let mut expected_ui = cfg.ui.clone();
        expected_ui.theme = Theme::Dark;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui.clone())]);

        // ArrowRight on focused ThemeDark advances to ThemeLight.
        let (actions, _, _) = press_named(&mut s, NamedKey::ArrowRight, ModifiersState::empty(), DEFAULT_H);
        expected_ui.theme = Theme::Light;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui.clone())]);

        // Steppers: max compact width (+25), compact font (+1), offset (+250).
        let (actions, _, _) = click_control(&mut s, ControlId::MaxWidthInc, DEFAULT_W, DEFAULT_H);
        expected_ui.island_max_width = 875.0;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui.clone())]);

        let (actions, _, _) = click_control(&mut s, ControlId::CompactFontInc, DEFAULT_W, DEFAULT_H);
        expected_ui.island_font_pt = 12.0;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui.clone())]);

        let (actions, _, _) = click_control(&mut s, ControlId::OffsetP250, DEFAULT_W, DEFAULT_H);
        expected_ui.offset_ms = 250;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui.clone())]);

        let (actions, _, _) = click_control(&mut s, ControlId::OffsetReset, DEFAULT_W, DEFAULT_H);
        expected_ui.offset_ms = 0;
        assert_eq!(actions, vec![UiAction::SetUiConfig(expected_ui)]);

        // Window placement reset.
        let (actions, _, _) = click_control(&mut s, ControlId::ResetPositions, DEFAULT_W, DEFAULT_H);
        assert_eq!(actions, vec![UiAction::ResetPositions]);
        assert_eq!(s.positions_status.as_deref(), Some(POS_RESET_STATUS));

        // Download update appears only once the update check found a newer release.
        assert!(s.compute_layout(DEFAULT_W).find(ControlId::OpenUpdate).is_none());
        s.update = Some("9.9.9".into());
        let (actions, _, _) = click_control(&mut s, ControlId::OpenUpdate, DEFAULT_W, DEFAULT_H);
        assert_eq!(actions, vec![UiAction::UpdateNow], "Settings downloads in place, no popup");
        s.update_phase = Some(popup::Phase::Downloading(1, 2));
        let (actions, _, _) = click_control(&mut s, ControlId::OpenUpdate, DEFAULT_W, DEFAULT_H);
        assert_eq!(actions, vec![UiAction::UpdateCancel], "the button cancels while downloading");
        s.update_phase = Some(popup::Phase::Installing);
        let (actions, _, _) = click_control(&mut s, ControlId::OpenUpdate, DEFAULT_W, DEFAULT_H);
        assert!(actions.is_empty(), "nothing to press while installing");
        s.update_phase = None;
        s.update = None;

        // Media source cycling and autostart toggle.
        let (actions, _, _) = click_control(&mut s, ControlId::MediaSource, DEFAULT_W, DEFAULT_H);
        assert_eq!(actions, vec![UiAction::SelectPlayer(Some("spotify".into()))]);
        let (actions, _, _) = click_control(&mut s, ControlId::ToggleAutostart, DEFAULT_W, DEFAULT_H);
        assert_eq!(actions, vec![UiAction::SetAutostart(true)]);

        // Close button requests window close.
        let (actions, close, _) = click_control(&mut s, ControlId::Close, DEFAULT_W, DEFAULT_H);
        assert!(actions.is_empty());
        assert!(close);

        // Copy hygiene: zero em dashes in any constant string.
        for s_lit in HOTKEY_LABELS
            .into_iter()
            .chain([LRC_EMPTY_STATE, CAPTURE_PROMPT, POS_RESET_STATUS, lrc_placeholder()])
        {
            assert!(!s_lit.contains('\u{2014}'), "em dash forbidden in UI copy: {s_lit}");
        }
    }

    /// Every text colour keeps WCAG AA (4.5:1) on every glass surface, whatever desktop shows through
    /// the translucent window and wherever the bloom and specular sheen land.
    #[test]
    fn glass_text_keeps_wcag_aa_over_any_desktop() {
        fn over(fg: Rgba, bg: [f32; 3]) -> [f32; 3] {
            std::array::from_fn(|i| [fg.0, fg.1, fg.2][i] * fg.3 + bg[i] * (1.0 - fg.3))
        }
        fn lum(c: [f32; 3]) -> f32 {
            let l = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
            0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]
        }
        let ratio = |fg: Rgba, bg: [f32; 3]| {
            let (a, b) = (lum(over(fg, bg)), lum(bg));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for light in [false, true] {
            let p = if light { Palette::light() } else { Palette::dark() };
            for desk in [[0.0; 3], [1.0; 3]] {
                for base in [p.bg_top, p.bg_bottom] {
                    for (bloom, sheen) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        let win = over(p.specular.alpha(sheen), over(p.bloom.alpha(bloom), over(base, desk)));
                        let card = over(p.card_rgba, win);
                        let track = over(p.seg_track, card);
                        let cases = [
                            ("primary/window", p.text_primary, win),
                            ("secondary/window", p.text_secondary, win),
                            ("primary/card", p.text_primary, card),
                            ("secondary/card", p.text_secondary, card),
                            ("error/card", p.error, card),
                            ("success/card", p.success, card),
                            ("primary/button", p.text_primary, over(p.hover_rgba, card)),
                            ("secondary/input", p.text_secondary, over(p.input_rgba, card)),
                            ("secondary/segments", p.text_secondary, track),
                            ("accent/selected segment", p.accent_text, over(p.seg_active, track)),
                        ];
                        for (what, fg, bg) in cases {
                            let r = ratio(fg, bg);
                            assert!(r >= 4.5, "{what} {r:.2}:1 (light={light}, desk={desk:?}, bloom={bloom}, sheen={sheen})");
                        }
                    }
                }
            }
        }
    }
}
