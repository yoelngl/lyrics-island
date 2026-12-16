//! The update popup: a newer version is out, then its download and install with live progress.

use tiny_skia::{FillRule, LineCap, Mask, PathBuilder, Pixmap, Stroke, Transform};
use winit::keyboard::{Key, NamedKey};

use super::{
    ctrl_surface, fill_rrect, glass_rim, paint_of, paint_window_glass, rrect, style, Label, Palette, RectL, Style,
    Text, CTRL_TEXT, ROW_SUB, R_PILL,
};

/// Window size in logical px, without the release notes.
pub const W: f32 = 380.0;
pub const H: f32 = 196.0;
/// The "What's new" row under the body text, which opens and closes the release notes.
const NOTES_Y: f32 = 86.0;
const NOTES_ROW: f32 = 30.0;
const NOTE_INDENT: f32 = 14.0;
const NOTE_GAP: f32 = 4.0;
const PAD: f32 = 24.0;
const R_WINDOW: f32 = 22.0;
const BTN_W: f32 = 132.0;
const BTN_H: f32 = 36.0;
const BTN_GAP: f32 = 10.0;
const TITLE: Style = style(19.0, 24.0, 700);

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Ready,
    /// Downloaded and total bytes.
    Downloading(u64, u64),
    Installing,
    /// The macOS disk image is open; the user drags the app from there.
    Opened,
    Failed(String),
}

impl Phase {
    /// Status line under the popup's text and on Settings' version row; `direct` = installs from here.
    pub fn status(&self, direct: bool) -> String {
        let mb = |b: u64| b as f64 / 1_000_000.0;
        match self {
            Phase::Ready if direct => "Downloads from GitHub, installs, then restarts.".into(),
            Phase::Ready => "Opens the release page to download it.".into(),
            Phase::Downloading(_, 0) => "Starting download…".into(),
            Phase::Downloading(got, total) => {
                format!("Downloading {:.1} of {:.1} MB · {}%", mb(*got), mb(*total), got * 100 / total)
            }
            Phase::Installing => "Installing…".into(),
            Phase::Opened => "The disk image is open: drag Lyrics Island into Applications.".into(),
            Phase::Failed(e) => e.clone(),
        }
    }

    /// Progress bar fill, while there is one to show.
    pub fn fill(&self) -> Option<f32> {
        match *self {
            Phase::Downloading(got, total) if total > 0 => Some((got as f32 / total as f32).min(1.0)),
            Phase::Downloading(..) => Some(0.0),
            Phase::Installing => Some(1.0),
            _ => None,
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self, Phase::Downloading(..) | Phase::Installing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Btn {
    Later,
    Update,
    Cancel,
    Close,
}

pub struct Popup {
    pub version: String,
    /// The release file installs from here; otherwise Update opens the release page.
    pub direct: bool,
    pub phase: Phase,
    /// What changed, one plain-language line each; shown under "What's new" once opened.
    notes: Vec<String>,
    pub notes_open: bool,
    /// Height of the opened notes list in logical px, from the last `layout_notes`.
    notes_h: f32,
    /// Title, body, status, "What's new", then one per button.
    labels: [Label; 6],
    note_labels: Vec<Label>,
}

impl Popup {
    pub fn new(version: &str, direct: bool, notes: &[String]) -> Self {
        Self {
            version: version.to_owned(),
            direct,
            phase: Phase::Ready,
            notes: notes.to_vec(),
            notes_open: false,
            notes_h: 0.0,
            labels: std::array::from_fn(|_| Label::new()),
            note_labels: notes.iter().map(|_| Label::new()).collect(),
        }
    }

    pub fn busy(&self) -> bool {
        self.phase.busy()
    }

    /// Window height in logical px: grows by the "What's new" row and, opened, by the notes.
    pub fn height(&self) -> f32 {
        if self.notes.is_empty() {
            return H;
        }
        H + NOTES_ROW + if self.notes_open { self.notes_h } else { 0.0 }
    }

    /// Whether logical `(x, y)` is on the "What's new" row.
    pub fn notes_toggle_at(&self, x: f32, y: f32) -> bool {
        !self.notes.is_empty() && RectL::new(PAD - 6.0, NOTES_Y, 150.0, NOTES_ROW - 2.0).contains(x, y)
    }

    /// Wraps the notes at `scale` so `height` is right before the window is sized and drawn.
    pub fn layout_notes(&mut self, t: &mut Text, scale: f32) {
        if !self.notes_open {
            return;
        }
        let w = (W - 2.0 * PAD - NOTE_INDENT) * scale;
        self.notes_h = NOTE_GAP;
        for (l, note) in self.note_labels.iter_mut().zip(&self.notes) {
            l.set(note);
            l.layout(t, ROW_SUB, scale, w, 0);
            self.notes_h += l.lines() as f32 * ROW_SUB.line + NOTE_GAP;
        }
    }

    /// Bottom-right buttons, the primary one last.
    fn buttons(&self) -> &'static [(Btn, &'static str)] {
        match (&self.phase, self.direct) {
            (Phase::Ready, true) => &[(Btn::Later, "Later"), (Btn::Update, "Update now")],
            (Phase::Ready, false) => &[(Btn::Later, "Later"), (Btn::Update, "Open download page")],
            (Phase::Downloading(..), _) => &[(Btn::Cancel, "Cancel")],
            (Phase::Installing, _) => &[],
            (Phase::Opened, _) => &[(Btn::Close, "Close")],
            (Phase::Failed(_), _) => &[(Btn::Later, "Later"), (Btn::Update, "Try again")],
        }
    }

    fn button_rects(&self) -> impl Iterator<Item = (Btn, &'static str, RectL)> {
        let b = self.buttons();
        let n = b.len() as f32;
        let x0 = W - PAD - n * BTN_W - (n - 1.0).max(0.0) * BTN_GAP;
        let y = self.height() - PAD - BTN_H;
        b.iter().enumerate().map(move |(i, &(id, label))| {
            (id, label, RectL::new(x0 + i as f32 * (BTN_W + BTN_GAP), y, BTN_W, BTN_H))
        })
    }

    /// Button under logical `(x, y)`.
    pub fn button_at(&self, x: f32, y: f32) -> Option<Btn> {
        self.button_rects().find(|(_, _, r)| r.contains(x, y)).map(|(id, _, _)| id)
    }

    /// Enter presses the primary button, Escape the first one.
    pub fn key_button(&self, key: &Key) -> Option<Btn> {
        let b = self.buttons();
        match key {
            Key::Named(NamedKey::Enter) => b.last().map(|b| b.0),
            Key::Named(NamedKey::Escape) => b.first().map(|b| b.0),
            _ => None,
        }
    }

    pub fn render(&mut self, pm: &mut Pixmap, t: &mut Text, scale: f32, light: bool) {
        let pal = if light { Palette::light() } else { Palette::dark() };
        let (pw, ph) = (pm.width() as f32, pm.height() as f32);
        paint_window_glass(pm, &pal, pw, ph);
        let clip = (0.0, 0.0, pw, ph);
        let text_w = (W - 2.0 * PAD) * scale;

        let body = format!("Lyrics Island {} is ready. You have {}.", self.version, env!("CARGO_PKG_VERSION"));
        let status = self.phase.status(self.direct);
        let rects: Vec<_> = self.button_rects().collect();
        let [title_l, body_l, status_l, notes_l, b0, b1] = &mut self.labels;
        title_l.set("Update available");
        title_l.layout(t, TITLE, scale, text_w, 1);
        t.draw(pm, title_l, (PAD * scale, 22.0 * scale), pal.text_primary, clip, None);
        body_l.set(&body);
        body_l.layout(t, ROW_SUB, scale, text_w, 2);
        t.draw(pm, body_l, (PAD * scale, 54.0 * scale), pal.text_secondary, clip, None);

        // Everything below the body moves down by the "What's new" row and the opened notes.
        let mut dy = 0.0;
        if !self.notes.is_empty() {
            notes_l.set("What's new");
            notes_l.layout(t, CTRL_TEXT, scale, text_w, 1);
            let ty = NOTES_Y + (NOTES_ROW - CTRL_TEXT.line) / 2.0;
            t.draw(pm, notes_l, (PAD * scale, (ty * scale).round()), pal.text_primary, clip, None);
            let (cx, cy) = (PAD * scale + notes_l.width() + 10.0 * scale, (NOTES_Y + NOTES_ROW / 2.0) * scale);
            draw_chevron(pm, cx, cy, scale, self.notes_open, &pal);
            dy = NOTES_ROW;
            if self.notes_open {
                let mut y = NOTES_Y + NOTES_ROW + NOTE_GAP;
                for l in &self.note_labels {
                    let dot = RectL::new(PAD + 2.0, y + ROW_SUB.line / 2.0 - 2.0, 4.0, 4.0).scaled(scale, 0.0);
                    fill_rrect(pm, dot, 2.0 * scale, pal.text_secondary, None);
                    t.draw(pm, l, ((PAD + NOTE_INDENT) * scale, (y * scale).round()), pal.text_primary, clip, None);
                    y += l.lines() as f32 * ROW_SUB.line + NOTE_GAP;
                }
                dy += self.notes_h;
            }
        }

        let mut status_y = 96.0 + dy;
        if let Some(f) = self.phase.fill() {
            let track = RectL::new(PAD, 98.0 + dy, W - 2.0 * PAD, 6.0).scaled(scale, 0.0);
            fill_rrect(pm, track, 3.0 * scale, pal.seg_track, None);
            if f > 0.0 {
                let done = RectL { w: (track.w * f).max(track.h), ..track };
                fill_rrect(pm, done, 3.0 * scale, pal.accent, None);
            }
            status_y = 112.0 + dy;
        }
        let ink = if matches!(self.phase, Phase::Failed(_)) { pal.error } else { pal.text_secondary };
        status_l.set(&status);
        status_l.layout(t, ROW_SUB, scale, text_w, 2);
        t.draw(pm, status_l, (PAD * scale, status_y * scale), ink, clip, None);

        let primary = rects.len().saturating_sub(1);
        for (i, ((_, label, r), l)) in rects.into_iter().zip([b0, b1]).enumerate() {
            let vr = r.scaled(scale, 0.0);
            let fill = if i == primary { pal.seg_active } else { pal.ctrl_rgba };
            ctrl_surface(pm, vr, R_PILL * scale, scale, fill, &pal, None);
            l.set(label);
            l.layout(t, CTRL_TEXT, scale, vr.w - 16.0 * scale, 1);
            let pos = (vr.x + (vr.w - l.width()) / 2.0, vr.y + (vr.h - CTRL_TEXT.line * scale) / 2.0);
            t.draw(pm, l, (pos.0.round(), pos.1.round()), pal.text_primary, clip, None);
        }

        let win_r = R_WINDOW * scale;
        glass_rim(pm, RectL::new(0.0, 0.0, pw, ph), win_r, scale, &pal, 1.0, None);
        // Undecorated transparent window: everything outside the rounded glass stays transparent.
        if let (Some(path), Some(mut m)) = (rrect(0.0, 0.0, pw, ph, win_r), Mask::new(pm.width(), pm.height())) {
            m.fill_path(&path, FillRule::Winding, true, Transform::identity());
            pm.apply_mask(&m);
        }
    }
}

/// A small chevron after "What's new": pointing right while closed, down while open.
fn draw_chevron(pm: &mut Pixmap, cx: f32, cy: f32, scale: f32, open: bool, pal: &Palette) {
    let (a, b) = (3.0 * scale, 5.5 * scale);
    let mut pb = PathBuilder::new();
    if open {
        pb.move_to(cx - b / 2.0 - 1.0 * scale, cy - a / 2.0);
        pb.line_to(cx, cy + a / 2.0 + 1.0 * scale);
        pb.line_to(cx + b / 2.0 + 1.0 * scale, cy - a / 2.0);
    } else {
        pb.move_to(cx - a / 2.0, cy - b / 2.0 - 1.0 * scale);
        pb.line_to(cx + a / 2.0 + 1.0 * scale, cy);
        pb.line_to(cx - a / 2.0, cy + b / 2.0 + 1.0 * scale);
    }
    let Some(path) = pb.finish() else { return };
    let stroke = Stroke { width: (1.7 * scale).max(1.0), line_cap: LineCap::Round, ..Stroke::default() };
    pm.stroke_path(&path, &paint_of(pal.text_primary), &stroke, Transform::identity(), None);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn centre(p: &Popup, b: Btn) -> (f32, f32) {
        let (_, _, r) = p.button_rects().find(|(id, _, _)| *id == b).expect("button shown");
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    #[test]
    fn buttons_follow_the_phase() {
        let mut p = Popup::new("9.9.9", true, &[]);
        let (x, y) = centre(&p, Btn::Update);
        assert_eq!(p.button_at(x, y), Some(Btn::Update));
        assert_eq!(p.button_at(centre(&p, Btn::Later).0, y), Some(Btn::Later));
        assert_eq!(p.button_at(PAD, 60.0), None, "text isn't a button");
        assert_eq!(p.key_button(&Key::Named(NamedKey::Enter)), Some(Btn::Update));
        assert_eq!(p.key_button(&Key::Named(NamedKey::Escape)), Some(Btn::Later));

        p.phase = Phase::Downloading(1, 2);
        assert!(p.busy());
        // The lone Cancel sits where Update was, and Escape cancels.
        assert_eq!(p.button_at(x, y), Some(Btn::Cancel));
        assert_eq!(p.key_button(&Key::Named(NamedKey::Escape)), Some(Btn::Cancel));

        p.phase = Phase::Installing;
        assert_eq!(p.button_at(x, y), None, "nothing to press while installing");
        assert_eq!(p.key_button(&Key::Named(NamedKey::Escape)), None);

        p.phase = Phase::Failed("Download failed".into());
        assert_eq!(p.button_at(x, y), Some(Btn::Update), "Try again");
    }

    #[test]
    fn notes_open_below_their_row_and_push_the_buttons_down() {
        let mut t = Text::new();
        let mut p = Popup::new("9.9.9", true, &["Clicks beside the island reach the app underneath.".into()]);
        assert!(!Popup::new("9.9.9", true, &[]).notes_toggle_at(PAD, NOTES_Y + 10.0), "no notes, no row");
        assert!(p.notes_toggle_at(PAD, NOTES_Y + 10.0));
        let closed = p.height();
        let (_, y) = centre(&p, Btn::Update);
        p.notes_open = true;
        p.layout_notes(&mut t, 1.0);
        assert!(p.height() > closed, "the list makes room for itself");
        let (_, y2) = centre(&p, Btn::Update);
        assert_eq!(y2 - y, p.height() - closed, "the buttons stay at the bottom");
    }
}
