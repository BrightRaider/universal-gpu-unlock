//! Places a view on the window and paints it. Text with GDI, shapes and the logo with GDI+.
use crate::app::{Button, CardView, Line, Look, Strip, Tone, View};
use crate::texts::Lang;
use gpu_unlock::qr;
use gpu_unlock::win32::to_wide_null;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::UI::Shell::SHCreateMemStream;

pub const WINDOW: u32 = 0x121212;
const CARD: u32 = 0x1e1e1e;
const EDGE: u32 = 0x2e2e2e;
const PLAIN: u32 = 0x2a2a2a;
const TRACK: u32 = 0x2b2b2b;
const GREEN: u32 = 0x00c853;
const BLUE: u32 = 0x1565c0;
const ERASE: u32 = 0xb3261e;
const TEXT: u32 = 0xf2f2f2;
const SOFT: u32 = 0xc4c4c4;
const DIM: u32 = 0xa0a0a0;
const GOOD_TEXT: u32 = 0x00e676;
const WARN_TEXT: u32 = 0xffc95c;
const BAD_TEXT: u32 = 0xffab91;
const LINK: u32 = 0x90b8ff;
const FOCUS: u32 = 0xffffff;
const STRIP: u32 = 0x17202e;
const STRIP_EDGE: u32 = 0x2b4468;
const FRAME: u32 = 0x5b8fd6;
const FRAME_TEXT: u32 = 0xa9c8ff;
const STRIP_INSET: f32 = 14.0;
const STRIP_LOGO: f32 = 36.0;

/// Inner size of the window at 100 % scaling.
pub const WIDTH: f32 = 760.0;
pub const MIN_HEIGHT: f32 = 600.0;
const PAD: f32 = 28.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn right(&self) -> i32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }

    fn shrink(&self, by: i32) -> Rect {
        Rect { x: self.x + by, y: self.y + by, w: self.w - 2 * by, h: self.h - 2 * by }
    }

    fn gdi(&self) -> RECT {
        RECT { left: self.x, top: self.y, right: self.right(), bottom: self.bottom() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Font {
    /// Tenths of a logical pixel.
    size: u32,
    bold: bool,
}

const fn font(size: u32) -> Font {
    Font { size: size * 10, bold: false }
}

const fn bold(size: u32) -> Font {
    Font { size: size * 10, bold: true }
}

const NORMAL: Font = font(15);
const SMALL: Font = font(13);
const HEAD: Font = bold(27);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone)]
enum Shape {
    Fill(Rect, u32),
    Box(Rect),
    Text { rect: Rect, text: String, font: Font, color: u32, align: Align },
    Logo(Rect),
    Qr(Rect, qr::Grid),
}

#[derive(Debug, Clone)]
pub struct Placed {
    pub rect: Rect,
    pub button: Button,
    back: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub width: i32,
    pub height: i32,
    pub buttons: Vec<Placed>,
    shapes: Vec<Shape>,
    /// The bar that moves while something runs, and how much of it is full.
    pub progress: Option<(Rect, Option<f32>)>,
}

thread_local! {
    static FONTS: RefCell<HashMap<(i32, bool, bool), HFONT>> = RefCell::new(HashMap::new());
    static LOGO: *mut GpImage = load_logo();
}

fn load_logo() -> *mut GpImage {
    static PNG: &[u8] = include_bytes!("../../../../docs/images/brightraider-logo.png");
    let mut image = null_mut();
    unsafe {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: 0,
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        GdiplusStartup(&mut token, &input, null_mut());
        // Both stay until the program ends.
        let stream = SHCreateMemStream(PNG.as_ptr(), PNG.len() as u32);
        GdipLoadImageFromStream(stream, &mut image);
    }
    image
}

fn rgb(color: u32) -> u32 {
    ((color & 0xff) << 16) | (color & 0xff00) | (color >> 16)
}

/// Knows the scaling and the language, and measures text.
struct Pen {
    hdc: HDC,
    scale: f32,
    lang: Lang,
}

impl Pen {
    fn px(&self, v: f32) -> i32 {
        (v * self.scale).round() as i32
    }

    fn select(&self, f: Font) {
        let zh = self.lang == Lang::Zh;
        let height = (f.size as f32 / 10.0 * self.scale).round() as i32;
        let handle = FONTS.with_borrow_mut(|fonts| {
            *fonts.entry((height, f.bold, zh)).or_insert_with(|| {
                let (face, weight) = match (zh, f.bold) {
                    (true, b) => ("Microsoft YaHei UI", if b { 700 } else { 400 }),
                    (false, true) => ("Segoe UI Semibold", 600),
                    (false, false) => ("Segoe UI", 400),
                };
                let face = to_wide_null(face);
                unsafe { CreateFontW(-height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, face.as_ptr()) }
            })
        });
        unsafe { SelectObject(self.hdc, handle) };
    }

    fn measure(&self, text: &str, f: Font, max_width: i32) -> SIZE {
        self.select(f);
        let wide = to_wide_null(text);
        let mut rect = RECT { left: 0, top: 0, right: max_width.max(1), bottom: 0 };
        unsafe { DrawTextW(self.hdc, wide.as_ptr(), -1, &mut rect, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX) };
        SIZE { cx: rect.right, cy: rect.bottom }
    }

    fn width(&self, text: &str, f: Font) -> i32 {
        self.measure(text, f, 100_000).cx
    }

    /// What is left for text in the strip, next to the logo and the button.
    fn strip_room(&self, width: i32, button: i32) -> i32 {
        width - 4 * self.px(STRIP_INSET) - self.px(STRIP_LOGO) - button
    }

    fn draw(&self, text: &str, rect: Rect, f: Font, color: u32, align: Align, middle: bool) {
        self.select(f);
        let wide = to_wide_null(text);
        let align = match align {
            Align::Left => DT_LEFT,
            Align::Right => DT_RIGHT,
            Align::Center => DT_CENTER,
        };
        let lines = if middle { DT_SINGLELINE | DT_VCENTER } else { DT_WORDBREAK };
        unsafe {
            SetBkMode(self.hdc, TRANSPARENT as i32);
            SetTextColor(self.hdc, rgb(color));
            DrawTextW(self.hdc, wide.as_ptr(), -1, &mut rect.gdi(), align | lines | DT_NOPREFIX | DT_NOCLIP);
        }
    }

    fn fill(&self, rect: Rect, color: u32) {
        unsafe {
            let brush = CreateSolidBrush(rgb(color));
            FillRect(self.hdc, &rect.gdi(), brush);
            DeleteObject(brush);
        }
    }

    fn outline(&self, rect: Rect, color: u32, thick: i32) {
        let Rect { x, y, w, h } = rect;
        for line in [
            Rect { x, y, w, h: thick },
            Rect { x, y: rect.bottom() - thick, w, h: thick },
            Rect { x, y, w: thick, h },
            Rect { x: rect.right() - thick, y, w: thick, h },
        ] {
            self.fill(line, color);
        }
    }

    /// Smooth round shapes: circles, given as x, y, diameter, and a bar between two of them.
    fn round(&self, circles: &[(f32, f32, f32, u32)], bar: Option<(Rect, u32)>) {
        unsafe {
            let mut g = null_mut();
            GdipCreateFromHDC(self.hdc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            let brush = |color: u32| {
                let mut b: *mut GpSolidFill = null_mut();
                GdipCreateSolidFill(0xff00_0000 | color, &mut b);
                b as *mut GpBrush
            };
            if let Some((r, color)) = bar {
                let b = brush(color);
                let (x, y, w, h) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
                GdipFillEllipse(g, b, x, y, h, h);
                GdipFillEllipse(g, b, x + w - h, y, h, h);
                GdipFillRectangle(g, b, x + h / 2.0, y, w - h, h);
                GdipDeleteBrush(b);
            }
            for &(x, y, d, color) in circles {
                let b = brush(color);
                GdipFillEllipse(g, b, x, y, d, d);
                GdipDeleteBrush(b);
            }
            GdipDeleteGraphics(g);
        }
    }

    fn logo(&self, r: Rect) {
        self.round(&[(r.x as f32, r.y as f32, r.w as f32, 0)], None);
        unsafe {
            let mut g = null_mut();
            GdipCreateFromHDC(self.hdc, &mut g);
            GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            LOGO.with(|&image| GdipDrawImageRectI(g, image, r.x, r.y, r.w, r.h));
            GdipDeleteGraphics(g);
        }
    }
}

struct Builder<'a> {
    pen: &'a Pen,
    out: Layout,
    y: i32,
}

impl Builder<'_> {
    fn px(&self, v: f32) -> i32 {
        self.pen.px(v)
    }

    /// Writes text at the current height and returns how tall it is.
    fn text(&mut self, x: i32, width: i32, text: &str, f: Font, color: u32) -> i32 {
        let h = self.pen.measure(text, f, width).cy;
        let rect = Rect { x, y: self.y, w: width, h };
        self.out.shapes.push(Shape::Text { rect, text: text.into(), font: f, color, align: Align::Left });
        h
    }

    fn button_size(&self, b: &Button) -> (i32, i32) {
        let p = |v| self.pen.px(v);
        match b.look {
            Look::Main => (self.pen.width(&b.text, bold(18)) + p(64.0), p(52.0)),
            Look::Link => (self.pen.width(&b.text, NORMAL) + p(12.0), p(40.0)),
            Look::Language(_) => (self.pen.width(&b.text, SMALL) + p(22.0), p(28.0)),
            Look::Switch(_) => (p(106.0), p(34.0)),
            Look::Tile(_) => ((self.out.width - 2 * p(PAD) - p(8.0)) / 2, p(58.0)),
            Look::Framed => (self.pen.width(&b.text, font(14)) + p(26.0), p(34.0)),
            Look::Project(true) => (self.pen.width(&b.text, SMALL) + self.pen.width(&b.small, SMALL) + p(16.0), p(28.0)),
            Look::Project(false) => {
                let w = self.pen.width(&b.text, bold(15)).max(self.pen.width(&b.small, SMALL));
                (w + p(12.0), p(46.0))
            }
            _ => (self.pen.width(&b.text, NORMAL) + p(26.0), p(40.0)),
        }
    }

    fn place(&mut self, rect: Rect, button: &Button, back: u32) {
        self.out.buttons.push(Placed { rect, button: button.clone(), back });
    }

    /// Buttons next to each other, wrapped to a new row where needed.
    fn flow(&mut self, x: i32, width: i32, buttons: &[&Button], back: u32) {
        let gap = self.px(8.0);
        let mut left = x;
        let mut row = self.out.buttons.len();
        for b in buttons {
            let (w, h) = self.button_size(b);
            let w = w.min(width);
            if left > x && left + w > x + width {
                self.end_row(row);
                self.y += gap;
                (left, row) = (x, self.out.buttons.len());
            }
            self.place(Rect { x: left, y: self.y, w, h }, b, back);
            left += w + gap;
        }
        self.end_row(row);
    }

    /// Centers the buttons of a row, because the main button is taller.
    fn end_row(&mut self, first: usize) {
        let tall = self.out.buttons[first..].iter().map(|p| p.rect.h).max().unwrap_or(0);
        for p in &mut self.out.buttons[first..] {
            p.rect.y += (tall - p.rect.h) / 2;
        }
        self.y += tall;
    }

    fn header(&mut self, view: &View) {
        let (pad, logo) = (self.px(PAD), self.px(76.0));
        let top = self.px(24.0);
        self.out.shapes.push(Shape::Logo(Rect { x: pad, y: top, w: logo, h: logo }));
        let left = pad + logo + self.px(18.0);
        let mut right = self.out.width - pad;
        for b in view.languages.iter().rev() {
            let (w, h) = self.button_size(b);
            right -= w;
            self.place(Rect { x: right, y: top, w, h }, b, WINDOW);
            right -= self.px(4.0);
        }
        let (w, h) = self.button_size(&view.help);
        right -= self.px(10.0) + w;
        self.place(Rect { x: right, y: top, w, h }, &view.help, WINDOW);
        self.y = top + self.px(12.0);
        self.y += self.text(left, right - left, "Universal GPU Unlock", bold(23), TEXT);
        self.text(left, right - left, &view.by, NORMAL, DIM);
        self.y = top + logo + self.px(20.0);
    }

    fn card(&mut self, card: &CardView) {
        let (pad, inset) = (self.px(PAD), self.px(22.0));
        let (x, width) = (pad + inset, self.out.width - 2 * (pad + inset));
        let top = self.y;
        let frame = self.out.shapes.len();
        self.y += self.px(18.0);

        // The phone code stands at the right of the text.
        let mut text_width = width;
        let mut below = self.y;
        if let Some(grid) = card.qr.as_deref().and_then(qr::encode) {
            let size = self.px(150.0);
            self.out.shapes.push(Shape::Qr(Rect { x: x + width - size, y: self.y, w: size, h: size }, grid));
            text_width -= size + inset;
            below += size;
        }
        if !card.kicker.is_empty() {
            self.y += self.text(x, text_width, &card.kicker, NORMAL, DIM);
        }
        let color = match card.tone {
            Tone::Plain => TEXT,
            Tone::Good => GOOD_TEXT,
            Tone::Warn => WARN_TEXT,
            Tone::Bad => BAD_TEXT,
        };
        let mut head_width = text_width;
        if let Some(b) = &card.beside {
            let (w, h) = self.button_size(b);
            self.place(Rect { x: x + width - w, y: self.y, w, h }, b, CARD);
            head_width -= w + inset;
        }
        self.y += self.text(x, head_width, &card.head, HEAD, color) + self.px(2.0);
        for (kind, line) in &card.lines {
            let color = match kind {
                Line::Normal => SOFT,
                Line::Dim => DIM,
                Line::Warn => WARN_TEXT,
            };
            self.y += self.px(4.0);
            self.y += self.text(x, text_width, line, NORMAL, color);
        }
        self.y = self.y.max(below);

        if let Some(percent) = card.progress {
            self.y += self.px(16.0);
            let bar = Rect { x, y: self.y, w: width, h: self.px(8.0) };
            self.out.progress = Some((bar, percent));
            self.y += bar.h;
        }
        self.bars(card, x, width);
        for row in &card.rows {
            self.y += self.px(8.0);
            let rect = Rect { x, y: self.y, w: width, h: self.px(44.0) };
            self.place(rect, row, CARD);
            self.y += rect.h;
        }
        if !card.buttons.is_empty() {
            self.y += self.px(18.0);
            self.card_buttons(card, x, width);
        }
        self.y += self.px(20.0);
        let rect = Rect { x: pad, y: top, w: self.out.width - 2 * pad, h: self.y - top };
        self.out.shapes.insert(frame, Shape::Box(rect));
        self.y += self.px(14.0);
    }

    fn bars(&mut self, card: &CardView, x: i32, width: i32) {
        let largest = card.bars.iter().map(|b| b.value).fold(1.0, f64::max);
        let label = card.bars.iter().map(|b| self.pen.width(&b.label, NORMAL)).max().unwrap_or(0).max(self.px(72.0));
        let (value, gap) = (self.px(100.0), self.px(14.0));
        for bar in &card.bars {
            self.y += self.px(12.0);
            let h = self.px(20.0);
            let row = |x: i32, w: i32| Rect { x, y: self.y, w, h };
            let track = Rect { x: x + label + gap, y: self.y + self.px(2.0), w: width - label - value - 2 * gap, h: self.px(16.0) };
            let full = Rect { w: (track.w as f64 * bar.value / largest) as i32, ..track };
            let text = |rect, text: String, font, align| Shape::Text { rect, text, font, color: TEXT, align };
            let shapes = [
                text(row(x, label), bar.label.clone(), NORMAL, Align::Left),
                Shape::Fill(track, TRACK),
                Shape::Fill(full, if bar.good { GREEN } else { 0x757575 }),
                text(row(x + width - value, value), format!("{:.0} TFLOPS", bar.value), if bar.good { bold(15) } else { NORMAL }, Align::Right),
            ];
            self.out.shapes.extend(shapes);
            self.y += h;
        }
    }

    fn card_buttons(&mut self, card: &CardView, x: i32, width: i32) {
        let gap = self.px(20.0);
        let all: Vec<&Button> = card.buttons.iter().collect();
        let used: i32 = all.iter().map(|b| self.button_size(b).0 + self.px(8.0)).sum();
        let (y, row) = (self.y, all.iter().map(|b| self.button_size(b).1).max().unwrap_or(0));
        if card.note.is_empty() || used + gap + self.pen.width(&card.note, NORMAL) <= width {
            self.flow(x, width, &all, CARD);
            if !card.note.is_empty() {
                let rect = Rect { x: x + used + gap / 2, y, w: width - used - gap / 2, h: row };
                self.note(rect, &card.note);
            }
            return;
        }
        // A long note stands next to the main button, everything else below.
        let (w, h) = self.button_size(all[0]);
        self.place(Rect { x, y, w, h }, all[0], CARD);
        let rect = Rect { x: x + w + gap, y, w: width - w - gap, h };
        let tall = self.note(rect, &card.note);
        self.y = y + h.max(tall);
        if all.len() > 1 {
            self.y += self.px(10.0);
            self.flow(x, width, &all[1..], CARD);
        }
    }

    /// Text in the middle of the height. Returns how tall it is.
    fn note(&mut self, rect: Rect, note: &str) -> i32 {
        let tall = self.pen.measure(note, NORMAL, rect.w).cy;
        let rect = Rect { y: rect.y + ((rect.h - tall) / 2).max(0), h: tall, ..rect };
        self.out.shapes.push(Shape::Text { rect, text: note.into(), font: NORMAL, color: DIM, align: Align::Left });
        tall
    }

    fn switches(&mut self, view: &View) {
        if view.switches.is_empty() {
            return;
        }
        let (pad, inset) = (self.px(PAD), self.px(22.0));
        let (x, width) = (pad + inset, self.out.width - 2 * (pad + inset));
        let top = self.y;
        let frame = self.out.shapes.len();
        self.y += self.px(12.0);
        for (i, s) in view.switches.iter().enumerate() {
            if i > 0 {
                self.out.shapes.push(Shape::Fill(Rect { x, y: self.y, w: width, h: 1 }, 0x2c2c2c));
            }
            let start = self.y;
            self.y += self.px(8.0);
            let (w, h) = self.button_size(&s.button);
            let text_width = width - w - inset;
            self.y += self.text(x, text_width, &s.title, NORMAL, TEXT);
            self.y += self.text(x, text_width, &s.why, SMALL, DIM);
            self.y += self.px(8.0);
            let middle = start + (self.y - start - h) / 2;
            self.place(Rect { x: x + width - w, y: middle, w, h }, &s.button, CARD);
        }
        self.y += self.px(12.0);
        let rect = Rect { x: pad, y: top, w: self.out.width - 2 * pad, h: self.y - top };
        self.out.shapes.insert(frame, Shape::Box(rect));
        self.y += self.px(14.0);
    }

    fn bottom(&mut self, view: &View, min_height: i32) {
        let pad = self.px(PAD);
        let (x, width) = (pad, self.out.width - 2 * pad);
        if !view.tools.is_empty() {
            let tools: Vec<&Button> = view.tools.iter().collect();
            self.flow(x, width, &tools, WINDOW);
            self.y += self.px(12.0);
        }
        if !view.footer.is_empty() {
            let h = self.text(x, width, &view.footer, SMALL, DIM);
            if let Some(b) = &view.footer_button {
                let (w, bh) = self.button_size(b);
                self.place(Rect { x: x + width - w, y: self.y + (h - bh) / 2, w, h: bh }, b, WINDOW);
            }
            self.y += h + self.px(14.0);
        }
        // The projects always stand at the bottom.
        let end = self.px(12.0);
        let (row, label_font, gap) = if let Some(strip) = &view.strip {
            let row = self.px(28.0);
            self.y = self.y.max(min_height - row - end - self.px(68.0));
            self.strip(strip, x, width);
            self.y += self.px(8.0);
            (row, SMALL, self.px(20.0))
        } else {
            let row = self.px(46.0);
            self.y = self.y.max(min_height - row - end - self.px(12.0));
            self.out.shapes.push(Shape::Fill(Rect { x, y: self.y, w: width, h: 1 }, 0x2c2c2c));
            self.y += self.px(12.0);
            (row, NORMAL, self.px(34.0))
        };
        let label = self.pen.measure(&view.more, label_font, width);
        let rect = Rect { x, y: self.y + (row - label.cy) / 2, w: label.cx, h: label.cy };
        self.out.shapes.push(Shape::Text { rect, text: view.more.clone(), font: label_font, color: DIM, align: Align::Left });
        let mut left = rect.right() + gap;
        for b in &view.projects {
            let (w, h) = self.button_size(b);
            self.place(Rect { x: left, y: self.y, w, h }, b, WINDOW);
            left += w + gap.min(self.px(30.0));
        }
        self.y += row + end;
        self.out.height = self.y;
    }

    /// Logo, two short lines and one button. Flat, because the page is about the unlock.
    fn strip(&mut self, strip: &Strip, x: i32, width: i32) {
        let (inset, gap, logo) = (self.px(STRIP_INSET), self.px(STRIP_INSET), self.px(STRIP_LOGO));
        let (w, h) = self.button_size(&strip.button);
        let left = x + inset + logo + gap;
        let (top, frame) = (self.y, self.out.shapes.len());
        self.y += self.px(10.0);
        let text_width = self.pen.strip_room(width, w);
        self.y += self.text(left, text_width, &strip.head, bold(15), TEXT);
        self.y += self.text(left, text_width, &strip.what, SMALL, DIM);
        self.y += self.px(11.0);
        let rect = Rect { x, y: top, w: width, h: self.y - top };
        let middle = |h: i32| top + (rect.h - h) / 2;
        self.place(Rect { x: rect.right() - inset - w, y: middle(h), w, h }, &strip.button, STRIP);
        let shapes = [Shape::Fill(rect, STRIP_EDGE), Shape::Fill(rect.shrink(1), STRIP), Shape::Logo(Rect { x: x + inset, y: middle(logo), w: logo, h: logo })];
        self.out.shapes.splice(frame..frame, shapes);
    }
}

pub fn layout(hdc: HDC, view: &View, lang: Lang, scale: f32, min_height: i32) -> Layout {
    let pen = Pen { hdc, scale, lang };
    let mut b = Builder { pen: &pen, y: 0, out: Layout { width: pen.px(WIDTH), ..Layout::default() } };
    b.header(view);
    b.card(&view.card);
    b.switches(view);
    b.bottom(view, min_height);
    // The Tab key follows the order of the view.
    let order: Vec<&Button> = view.buttons().collect();
    b.out.buttons.sort_by_key(|p| order.iter().position(|o| **o == p.button));
    b.out
}

pub fn paint(hdc: HDC, layout: &Layout, lang: Lang, scale: f32, tick: u32) {
    let pen = Pen { hdc, scale, lang };
    pen.fill(Rect { x: 0, y: 0, w: layout.width, h: layout.height }, WINDOW);
    for shape in &layout.shapes {
        match shape {
            Shape::Fill(rect, color) => pen.fill(*rect, *color),
            Shape::Box(rect) => {
                pen.fill(*rect, CARD);
                pen.outline(*rect, EDGE, 1);
            }
            Shape::Text { rect, text, font, color, align } => pen.draw(text, *rect, *font, *color, *align, false),
            Shape::Logo(rect) => pen.logo(*rect),
            Shape::Qr(rect, grid) => {
                pen.fill(*rect, 0xffffff);
                let cells = grid.len() as i32 + 4;
                let cell = rect.w / cells;
                let offset = (rect.w - cell * grid.len() as i32) / 2;
                for (row, line) in grid.iter().enumerate() {
                    for (col, _) in line.iter().enumerate().filter(|(_, on)| **on) {
                        let (x, y) = (rect.x + offset + col as i32 * cell, rect.y + offset + row as i32 * cell);
                        pen.fill(Rect { x, y, w: cell, h: cell }, 0);
                    }
                }
            }
        }
    }
    if layout.progress.is_some() {
        paint_progress(hdc, layout, tick);
    }
}

/// Only the bar, because it moves many times per second.
pub fn paint_progress(hdc: HDC, layout: &Layout, tick: u32) {
    let Some((bar, percent)) = layout.progress else { return };
    let pen = Pen { hdc, scale: 1.0, lang: Lang::En };
    pen.fill(bar, TRACK);
    let part = match percent {
        Some(p) => Rect { w: (bar.w as f32 * p.clamp(0.0, 1.0)) as i32, ..bar },
        None => {
            let w = bar.w / 4;
            let x = bar.x + (tick as i32 * bar.w / 60) % (bar.w + w) - w;
            let left = x.max(bar.x);
            Rect { x: left, w: (x + w).min(bar.right()) - left, ..bar }
        }
    };
    pen.fill(part, GREEN);
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonState {
    pub hot: bool,
    pub down: bool,
    pub focus: bool,
}

/// Paints a button into its own area, which starts at 0, 0.
pub fn paint_button(hdc: HDC, placed: &Placed, lang: Lang, scale: f32, state: ButtonState) {
    let pen = Pen { hdc, scale, lang };
    let b = &placed.button;
    let area = Rect { x: 0, y: 0, ..placed.rect };
    let lighter = |color: u32, by: u32| {
        let part = |shift: u32| (((color >> shift) & 0xff) + by).min(255) << shift;
        part(16) | part(8) | part(0)
    };
    let shade = |color| if state.down { color } else if state.hot { lighter(color, 22) } else { color };
    match b.look {
        Look::Switch(on) => {
            pen.fill(area, placed.back);
            let (w, h) = (pen.px(44.0), pen.px(22.0));
            let track = Rect { x: pen.px(4.0), y: (area.h - h) / 2, w, h };
            let knob = pen.px(16.0) as f32;
            let inset = (h as f32 - knob) / 2.0;
            let x = if on { (track.right() as f32) - inset - knob } else { track.x as f32 + inset };
            pen.round(&[(x, track.y as f32 + inset, knob, 0xffffff)], Some((track, shade(if on { GREEN } else { 0x4a4a4a }))));
            let text = Rect { w: area.w - pen.px(4.0), ..area };
            pen.draw(&b.small, text, NORMAL, SOFT, Align::Right, true);
        }
        Look::Tile(takes_away) => {
            pen.fill(area, shade(PLAIN));
            let x = pen.px(14.0);
            let line = |y: f32, h: f32| Rect { x, y: pen.px(y), w: area.w - 2 * x, h: pen.px(h) };
            pen.draw(&b.text, line(8.0, 22.0), NORMAL, if takes_away { BAD_TEXT } else { TEXT }, Align::Left, true);
            pen.draw(&b.small, line(30.0, 19.0), SMALL, DIM, Align::Left, true);
        }
        Look::Framed => {
            pen.fill(area, shade(placed.back));
            pen.outline(area, FRAME, pen.px(1.0).max(1));
            pen.draw(&b.text, area, font(14), FRAME_TEXT, Align::Center, true);
        }
        Look::Project(true) => {
            pen.fill(area, placed.back);
            let x = pen.px(6.0);
            let name = pen.width(&b.text, SMALL);
            pen.draw(&b.text, Rect { x, w: name, ..area }, SMALL, if state.hot { TEXT } else { LINK }, Align::Left, true);
            pen.draw(&b.small, Rect { x: x + name + pen.px(4.0), w: area.w, ..area }, SMALL, DIM, Align::Left, true);
        }
        Look::Project(false) => {
            pen.fill(area, placed.back);
            let color = if state.hot { TEXT } else { LINK };
            let half = area.h / 2;
            let x = pen.px(6.0);
            pen.draw(&b.text, Rect { x, y: 0, w: area.w - x, h: half }, bold(15), color, Align::Left, true);
            pen.draw(&b.small, Rect { x, y: half, w: area.w - x, h: half }, SMALL, DIM, Align::Left, true);
        }
        look => {
            let (back, color, f) = match look {
                Look::Main => (shade(GREEN), 0x04210f, bold(18)),
                Look::Blue => (shade(BLUE), 0xffffff, NORMAL),
                Look::Danger => (shade(ERASE), 0xffffff, NORMAL),
                Look::Link => (placed.back, if state.hot { TEXT } else { LINK }, NORMAL),
                Look::Language(true) => (shade(0x1976d2), 0xffffff, SMALL),
                Look::Language(false) => (shade(0x262626), 0xbbbbbb, SMALL),
                _ => (shade(PLAIN), TEXT, NORMAL),
            };
            pen.fill(area, back);
            if look == Look::Row {
                let x = pen.px(14.0);
                pen.draw(&b.text, Rect { x, w: area.w - 2 * x, ..area }, f, color, Align::Left, true);
            } else {
                pen.draw(&b.text, area, f, color, Align::Center, true);
            }
        }
    }
    if state.focus {
        pen.outline(area.shrink(1), FOCUS, pen.px(2.0).max(1));
    }
}

/// Paints into memory first, so nothing flickers.
pub fn buffered(target: HDC, width: i32, height: i32, draw: impl FnOnce(HDC)) {
    unsafe {
        let memory = CreateCompatibleDC(target);
        let bitmap = CreateCompatibleBitmap(target, width, height);
        let old = SelectObject(memory, bitmap);
        draw(memory);
        BitBlt(target, 0, 0, width, height, memory, 0, 0, SRCCOPY);
        SelectObject(memory, old);
        DeleteObject(bitmap);
        DeleteDC(memory);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::{text, T};

    #[test]
    fn the_strip_fits_in_one_line_next_to_its_button() {
        let hdc = unsafe { CreateCompatibleDC(null_mut()) };
        let mut failed = Vec::new();
        for lang in Lang::ALL {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 3.0] {
                let pen = Pen { hdc, scale, lang };
                let button = pen.width(text(T::StripButton, lang), font(14)) + pen.px(26.0);
                let room = pen.strip_room(pen.px(WIDTH) - 2 * pen.px(PAD), button);
                let used = pen.width(text(T::StripWhat, lang), SMALL);
                if used > room {
                    failed.push(format!("{} at {scale}: {used} of {room}", lang.code()));
                }
            }
        }
        unsafe { DeleteDC(hdc) };
        assert!(failed.is_empty(), "{failed:#?}");
    }
}

/// The whole window as a picture, to look at every page without clicking through them.
#[cfg(test)]
pub fn save_png(view: &View, lang: Lang, scale: f32, path: &std::path::Path) {    use std::ptr::null;

    LOGO.with(|_| ());
    unsafe {
        let screen = GetDC(null_mut());
        let memory = CreateCompatibleDC(screen);
        let l = layout(memory, view, lang, scale, (MIN_HEIGHT * scale) as i32);
        for p in &l.buttons {
            assert!(p.rect.x >= 0 && p.rect.right() <= l.width && p.rect.bottom() <= l.height, "{p:?}");
        }
        let bitmap = CreateCompatibleBitmap(screen, l.width, l.height);
        let old = SelectObject(memory, bitmap);
        paint(memory, &l, lang, scale, 20);
        for p in &l.buttons {
            SetViewportOrgEx(memory, p.rect.x, p.rect.y, null_mut());
            paint_button(memory, p, lang, scale, ButtonState::default());
        }
        SetViewportOrgEx(memory, 0, 0, null_mut());
        SelectObject(memory, old);
        let mut image = null_mut();
        GdipCreateBitmapFromHBITMAP(bitmap, null_mut(), &mut image);
        let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
        let file = to_wide_null(&path.display().to_string());
        assert_eq!(GdipSaveImageToFile(image as *mut GpImage, file.as_ptr(), &png, null()), 0);
        GdipDisposeImage(image as *mut GpImage);
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(null_mut(), screen);
    }
}
