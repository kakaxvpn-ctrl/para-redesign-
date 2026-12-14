//! صفحه‌ی «دفتر مالی»، پنل تنظیم شیشه و منطق لمس. مستقل از سیستم‌عامل.
use crate::core::{fa, money};
use crate::paint::{blur, rgb, rgba, Align::*, Canvas, Type, W};
use crate::bg;
use liquid_rust::{Color as Lc, Glass, GlassId, Material, Rect, Scene, Shadow, Shape, Tone, Vec2};
use std::path::PathBuf;
use tiny_skia::Pixmap;

const INK: u32 = 0x0c2436;
const MUTED: u32 = 0x5a7182;
const TURQ: u32 = 0x0bb5c2;
const DEEP: u32 = 0x047783;
const BLUE: u32 = 0x1470d8;
const GAIN: u32 = 0x08794c;

macro_rules! ic {
    ($n:literal) => {
        include_str!(concat!("../assets/icons/", $n, ".svg"))
    };
}

/// (کلید ذخیره، نام نمایشی، کمینه، بیشینه، پیش‌فرض)
pub const PARAMS: [(&str, &str, f32, f32, f32); 22] = [
    ("refraction", "شکست نور", 0.0, 1.0, 1.0),
    ("depth", "پهنای لبه", 0.0, 60.0, 30.0),
    ("dispersion", "تجزیه‌ی رنگ", 0.0, 1.0, 0.6),
    ("frost", "ماتی", 0.0, 24.0, 3.0),
    ("specular", "برق لبه", 0.0, 1.0, 0.8),
    ("splay", "پخش نور", 0.0, 1.0, 0.4),
    ("rim", "روشنی داخل لبه", 0.0, 1.0, 0.35),
    ("rim_shade", "سایه‌ی زیر لبه", 0.0, 0.5, 0.1),
    ("hairline", "خط داخلی", 0.0, 1.0, 0.2),
    ("edge", "خط بیرونی", 0.0, 1.0, 0.18),
    ("shadow_opacity", "پررنگی سایه", 0.0, 0.6, 0.14),
    ("shadow_blur", "نرمی سایه", 0.0, 50.0, 22.0),
    ("shadow_y", "فاصله‌ی سایه", 0.0, 30.0, 8.0),
    ("tint", "رنگ دکمه‌ی ثبت", 0.0, 1.0, 0.85),
    ("dim", "تیرگی پشت", 0.0, 1.0, 0.0),
    ("lift", "بالا بردن روشنی", 0.0, 0.5, 0.02),
    ("luminance", "روشنایی هدف", 0.0, 1.0, 0.96),
    ("luminance_mix", "شدت روشنایی هدف", 0.0, 1.0, 0.1),
    ("lighten", "سفیدی", 0.0, 1.0, 0.14),
    ("darken", "تیره کردن", 0.0, 1.0, 0.0),
    ("darken_to", "خاکستریِ تیره‌کردن", 0.0, 1.0, 1.0),
    ("transparency", "لغزنده‌ی کلی شفافیت", 0.0, 1.0, 0.5),
];
pub const ELEMENTS: [&str; 5] = ["نوار پایین", "دکمه‌ی ثبت تراکنش", "دکمه‌ی تحلیل", "دکمه‌ی جستجو", "کارت خرج روزانه"];
const NAV: usize = 0;
const CTA: usize = 1;
const CHART: usize = 2;
const SEARCH: usize = 3;
const CARD: usize = 4;
const ROW: f32 = 54.0;

pub struct Settings {
    pub p: [f32; PARAMS.len()],
    pub glass: [bool; ELEMENTS.len()],
    pub bg: usize,
    pub intensity: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { p: std::array::from_fn(|i| PARAMS[i].4), glass: [true, true, true, true, false], bg: 0, intensity: 1.0 }
    }
}

impl Settings {
    fn load(path: &PathBuf) -> Self {
        let mut s = Self::default();
        for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let Ok(v) = v.parse::<f32>() else { continue };
            if let Some(i) = PARAMS.iter().position(|p| p.0 == k) {
                s.p[i] = v.clamp(PARAMS[i].2, PARAMS[i].3);
            } else if let Some(i) = k.strip_prefix("glass").and_then(|n| n.parse::<usize>().ok()) {
                if i < s.glass.len() {
                    s.glass[i] = v != 0.0;
                }
            } else if k == "bg" {
                s.bg = (v as usize).min(2);
            } else if k == "intensity" {
                s.intensity = v.clamp(0.0, 2.0);
            }
        }
        s
    }
    fn save(&self, path: &PathBuf) {
        let mut out = format!("bg={}\nintensity={}\n", self.bg, self.intensity);
        for (i, p) in PARAMS.iter().enumerate() {
            out += &format!("{}={}\n", p.0, self.p[i]);
        }
        for (i, g) in self.glass.iter().enumerate() {
            out += &format!("glass{i}={}\n", *g as u8);
        }
        let _ = std::fs::write(path, out);
    }
    fn get(&self, key: &str) -> f32 {
        self.p[PARAMS.iter().position(|p| p.0 == key).expect("param")]
    }
    fn material(&self, primary: bool) -> Material {
        let g = |k| self.get(k);
        let tone = Tone { lift: g("lift"), luminance: g("luminance"), luminance_mix: g("luminance_mix"), lighten: g("lighten"), darken_to: g("darken_to"), darken: g("darken") };
        let mut m = Material {
            refraction: g("refraction"),
            depth: g("depth"),
            dispersion: g("dispersion"),
            frost: g("frost"),
            splay: g("splay"),
            specular: g("specular"),
            rim: g("rim"),
            rim_shade: g("rim_shade"),
            hairline: g("hairline"),
            edge: g("edge"),
            shadow: Shadow { offset_y: g("shadow_y"), blur: g("shadow_blur"), opacity: g("shadow_opacity") },
            light_tone: tone,
            dark_tone: tone,
            adaptive: false,
            tint: None,
            dim: g("dim"),
        };
        if primary {
            // دکمه‌ی اصلی سفید نمی‌شود تا نوشته‌ی سفیدش خوانا بماند.
            let deep = Tone { luminance_mix: 0.0, lighten: 0.0, darken_to: 0.35, darken: 0.35, ..tone };
            (m.light_tone, m.dark_tone) = (deep, deep);
            m.tint = Some(Lc { r: 0.0, g: 0.28, b: 0.55, a: g("tint") });
        }
        m
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Element(usize),
    Tune,
    Close,
    Move,
    Tab(usize),
    Slider(usize),
    Intensity,
    Toggle(usize),
    Bg(usize),
    Reset,
    Panel,
}

struct Press {
    action: Option<Action>,
    start: (f32, f32),
    scrolled: bool,
}

pub struct Ui {
    pub ty: Type,
    pub settings: Settings,
    pub scene: Scene,
    ids: [Option<GlassId>; ELEMENTS.len()],
    path: Option<PathBuf>,
    scale: f32,
    pub height: f32,
    top: f32,
    bottom: f32,
    background: Pixmap,
    blurred: Pixmap,
    pub content: Pixmap,
    pub overlay: Pixmap,
    pub panel: bool,
    panel_low: bool,
    tab: usize,
    scroll: usize,
    hits: Vec<(Rect, Action)>,
    press: Option<Press>,
    toast: bool,
    bg_dirty: bool,
    pub content_dirty: bool,
    content_refresh: bool,
    pub overlay_dirty: bool,
}

impl Ui {
    pub fn new(path: Option<PathBuf>) -> Self {
        let settings = path.as_ref().map(Settings::load).unwrap_or_default();
        let one = Pixmap::new(1, 1).unwrap();
        Self {
            ty: Type::new(),
            settings,
            scene: Scene::new(),
            ids: [None; 5],
            path,
            scale: 1.0,
            height: 844.0,
            top: 0.0,
            bottom: 0.0,
            background: one.clone(),
            blurred: one.clone(),
            content: one.clone(),
            overlay: one,
            panel: false,
            panel_low: false,
            tab: 0,
            scroll: 0,
            hits: Vec::new(),
            press: None,
            toast: false,
            bg_dirty: true,
            content_dirty: true,
            content_refresh: false,
            overlay_dirty: true,
        }
    }

    /// اندازه بر حسب پیکسل؛ `top` و `bottom` حاشیه‌ی امن سیستم.
    pub fn resize(&mut self, w: u32, h: u32, top: u32, bottom: u32) {
        let scale = w as f32 / W;
        let (height, top, bottom) = (h as f32 / scale, top as f32 / scale, bottom as f32 / scale);
        if (self.content.width(), self.content.height()) == (w, h) && self.top == top && self.bottom == bottom {
            return;
        }
        (self.scale, self.height, self.top, self.bottom) = (scale, height, top, bottom);
        self.content = Pixmap::new(w, h).unwrap();
        self.overlay = Pixmap::new(w, h).unwrap();
        self.bg_dirty = true;
        self.content_dirty = true;
    }

    fn header_cy(&self) -> f32 {
        self.top + 40.0
    }
    fn nav_y(&self) -> f32 {
        self.height - self.bottom - 16.0 - 63.0
    }
    fn element_rect(&self, i: usize) -> (Rect, f32) {
        let cy = self.header_cy();
        let o = cy - 56.0;
        match i {
            NAV => (Rect::new(34.0, self.nav_y(), 322.0, 63.0), 31.5),
            CTA => (Rect::new(24.0, self.nav_y() - 70.0, 342.0, 54.0), 27.0),
            CHART => (Rect::new(76.0, cy - 22.0, 44.0, 44.0), 22.0),
            SEARCH => (Rect::new(128.0, cy - 22.0, 44.0, 44.0), 22.0),
            _ => (Rect::new(16.0, o + 240.0, 358.0, 128.0), 28.0),
        }
    }
    fn panel_rect(&self) -> Rect {
        let h = 430.0f32.min(self.height - self.top - self.bottom - 190.0);
        let y = if self.panel_low { self.height - self.bottom - h - 10.0 } else { self.top + 8.0 };
        Rect::new(10.0, y, 370.0, h)
    }
    fn is_glass(&self, i: usize) -> bool {
        if !self.settings.glass[i] {
            return false;
        }
        if !self.panel {
            return true;
        }
        let (a, p) = (self.element_rect(i).0, self.panel_rect());
        a.y + a.height <= p.y || a.y >= p.y + p.height
    }

    fn rebuild_scene(&mut self) {
        let mut scene = Scene::new();
        scene.appearance.adapt_to_content = false;
        scene.appearance.transparency = self.settings.get("transparency");
        self.ids = [None; 5];
        for i in 0..ELEMENTS.len() {
            if !self.is_glass(i) {
                continue;
            }
            let (rect, r) = self.element_rect(i);
            let shape = if i == CARD { Shape::Rounded(r) } else { Shape::Capsule };
            let mut glass = Glass::new(rect).shape(shape).material(self.settings.material(i == CTA));
            if i != CARD {
                glass = glass.interactive();
            }
            self.ids[i] = Some(scene.add(glass));
        }
        while scene.update(1.0 / 120.0) {}
        self.scene = scene;
    }

    /// آن‌چه تغییر کرده را دوباره می‌کشد.
    pub fn draw(&mut self) {
        if self.bg_dirty {
            let (w, h) = (self.content.width(), self.content.height());
            let mut back = Pixmap::new(w, h).unwrap();
            bg::draw(&mut Canvas { px: &mut back, ty: &mut self.ty, scale: self.scale }, self.settings.bg, self.height, self.settings.intensity);
            let mut soft = back.clone();
            blur(&mut soft, (7.0 * self.scale) as usize);
            (self.background, self.blurred) = (back, soft);
            self.bg_dirty = false;
            self.content_dirty = true;
        }
        if self.content_dirty {
            self.rebuild_scene();
            self.draw_content();
            self.content_dirty = false;
            self.overlay_dirty = true;
        }
    }

    pub fn draw_overlay(&mut self) {
        let mut overlay = std::mem::replace(&mut self.overlay, Pixmap::new(1, 1).unwrap());
        overlay.fill(tiny_skia::Color::TRANSPARENT);
        let mut c = Canvas { px: &mut overlay, ty: &mut self.ty, scale: self.scale };
        for i in 0..ELEMENTS.len() {
            if let Some(f) = self.ids[i].and_then(|id| self.scene.current_frame(id)) {
                c.border(f.x, f.y, f.width, f.height, if i == CARD { 28.0 } else { f.height / 2.0 }, rgba(0xffffff, 0.9));
                element_label(&mut c, i, f, true);
            }
        }
        self.overlay = overlay;
        self.overlay_dirty = false;
    }

    fn draw_content(&mut self) {
        let mut content = std::mem::replace(&mut self.content, Pixmap::new(1, 1).unwrap());
        content.data_mut().copy_from_slice(self.background.data());
        let cy = self.header_cy();
        let o = cy - 56.0;
        self.hits.clear();
        let glass: [bool; 5] = std::array::from_fn(|i| self.is_glass(i));
        let rects: [(Rect, f32); 5] = std::array::from_fn(|i| self.element_rect(i));
        let back = &self.blurred;
        let mut c = Canvas { px: &mut content, ty: &mut self.ty, scale: self.scale };

        c.text("آذر ۱۴۰۵", 366.0, cy, 22.0, 800, rgb(INK), Right);
        c.frost(back, 24.0, cy - 22.0, 44.0, 44.0, 22.0, 0.75);
        c.icon(ic!("paintbrush_fill"), 46.0, cy, 20.0, rgb(DEEP));
        self.hits.push((Rect::new(24.0, cy - 22.0, 44.0, 44.0), Action::Tune));

        c.text("تراز ماه", 366.0, o + 110.0, 13.0, 600, rgb(MUTED), Right);
        let n = c.text(&money(15_520_000), 366.0, o + 146.0, 44.0, 800, rgb(INK), Right);
        c.text("تومان", 356.0 - n, o + 152.0, 14.0, 500, rgb(MUTED), Right);
        for (right, svg, label, amount, col) in [(366.0, ic!("arrow_down_left"), "درآمد", 28_000_000u64, GAIN), (188.0, ic!("arrow_up_right"), "هزینه", 12_480_000, BLUE)] {
            badge(&mut c, right - 17.0, o + 204.0, 34.0, svg, col);
            c.text(label, right - 42.0, o + 194.0, 11.0, 500, rgb(MUTED), Right);
            c.text(&money(amount), right - 42.0, o + 214.0, 15.0, 800, rgb(INK), Right);
        }

        let groups = [
            ("امروز", ic!("cart_fill"), "خوراک", "خرید روزانه · ضروری", "−", 245_000u64, BLUE),
            ("دیروز", ic!("briefcase_fill"), "حقوق", "واریز به حساب ملت", "+", 28_000_000, GAIN),
            ("۱۸ آذر", ic!("car_fill"), "حمل‌ونقل", "تاکسی · نیمه‌ضروری", "−", 85_000, DEEP),
        ];
        for (i, (date, svg, name, sub, sign, amount, hue)) in groups.into_iter().enumerate() {
            let y = o + 386.0 + i as f32 * 98.0;
            if y + 90.0 > rects[CTA].0.y - 4.0 {
                break;
            }
            c.text(date, 366.0, y + 10.0, 13.0, 800, rgb(MUTED), Right);
            c.frost(back, 16.0, y + 24.0, 358.0, 66.0, 22.0, 0.72);
            badge(&mut c, 341.0, y + 57.0, 42.0, svg, hue);
            c.text(name, 310.0, y + 46.0, 15.0, 700, rgb(INK), Right);
            c.text(sub, 310.0, y + 69.0, 11.0, 500, rgb(MUTED), Right);
            c.text(&format!("{sign} {}", money(amount)), 32.0, y + 57.0, 15.0, 800, rgb(if sign == "+" { GAIN } else { INK }), Left);
        }

        // عنصرهای انتخابی: اگر شیشه نیستند، همین‌جا با بلور مات کشیده می‌شوند.
        for i in 0..ELEMENTS.len() {
            let (f, r) = rects[i];
            if !glass[i] {
                if i == CTA {
                    c.shadow(f.x, f.y, f.width, f.height, r, 0.28);
                    c.grad(f.x, f.y, f.width, f.height, r, 0x1066c4, 0x057b86);
                } else {
                    c.frost(back, f.x, f.y, f.width, f.height, r, 0.68);
                }
                element_label(&mut c, i, f, false);
            }
            if i != CARD {
                self.hits.push((f, Action::Element(i)));
            }
        }

        if self.toast && !self.panel {
            let y = rects[CTA].0.y - 46.0;
            c.rect(60.0, y, 270.0, 36.0, 18.0, rgba(INK, 0.9));
            c.text("این بخش در نسخه‌ی بعدی فعال می‌شود", 195.0, y + 18.0, 12.0, 600, rgb(0xffffff), Center);
        }
        if self.panel {
            self.draw_panel(&mut content);
        }
        self.content = content;
    }

    fn draw_panel(&mut self, content: &mut Pixmap) {
        let r = self.panel_rect();
        let mut c = Canvas { px: content, ty: &mut self.ty, scale: self.scale };
        self.hits.push((r, Action::Panel));
        c.shadow(r.x, r.y, r.width, r.height, 28.0, 0.3);
        c.rect(r.x, r.y, r.width, r.height, 28.0, rgba(0xffffff, 0.97));

        // سربرگ: بستن، جابه‌جایی و سه زبانه
        let hy = r.y + 32.0;
        for (x, svg, action) in [(36.0, ic!("xmark"), Action::Close), (78.0, if self.panel_low { ic!("tray_arrow_up_fill") } else { ic!("tray_arrow_down_fill") }, Action::Move)] {
            c.rect(x - 18.0, hy - 18.0, 36.0, 36.0, 18.0, rgba(0x0b5c74, 0.08));
            c.icon(svg, x, hy, 17.0, rgb(INK));
            self.hits.push((Rect::new(x - 20.0, hy - 20.0, 40.0, 40.0), action));
        }
        c.rect(104.0, hy - 19.0, 262.0, 38.0, 19.0, rgba(0x0b5c74, 0.08));
        for (i, name) in ["شیشه", "دکمه‌ها", "پس‌زمینه"].iter().enumerate() {
            let w = 256.0 / 3.0;
            let x = 363.0 - w * (i as f32 + 1.0);
            if i == self.tab {
                c.rect(x, hy - 16.0, w, 32.0, 16.0, rgb(DEEP));
            }
            c.text(name, x + w / 2.0, hy, 13.0, 700, rgb(if i == self.tab { 0xffffff } else { MUTED }), Center);
            self.hits.push((Rect::new(x, hy - 20.0, w, 40.0), Action::Tab(i)));
        }

        let top = r.y + 62.0;
        let visible = ((r.height - 70.0) / ROW) as usize;
        match self.tab {
            0 => {
                let total = PARAMS.len() + 1;
                self.scroll = self.scroll.min(total.saturating_sub(visible));
                for (row, i) in (self.scroll..total).take(visible).enumerate() {
                    let y = top + row as f32 * ROW;
                    if i == PARAMS.len() {
                        c.rect(80.0, y + 8.0, 230.0, 40.0, 20.0, rgba(TURQ, 0.16));
                        c.text("بازگشت به پیش‌فرض", 195.0, y + 28.0, 13.0, 800, rgb(DEEP), Center);
                        self.hits.push((Rect::new(80.0, y + 8.0, 230.0, 40.0), Action::Reset));
                        continue;
                    }
                    let (key, label, min, max, _) = PARAMS[i];
                    let v = self.settings.p[i];
                    let w = c.text(label, 362.0, y + 13.0, 13.0, 700, rgb(INK), Right);
                    c.text(key, 354.0 - w, y + 14.0, 10.0, 500, rgb(MUTED), Right);
                    let shown = if max > 2.0 { format!("{v:.0}") } else { format!("{v:.2}") };
                    c.text(&fa(shown).replace('.', "٫"), 28.0, y + 13.0, 13.0, 800, rgb(DEEP), Left);
                    slider(&mut c, y + 36.0, (v - min) / (max - min));
                    self.hits.push((Rect::new(20.0, y + 22.0, 350.0, 30.0), Action::Slider(i)));
                }
                if total > visible {
                    let track = visible as f32 * ROW - 8.0;
                    let h = track * visible as f32 / total as f32;
                    c.rect(13.0, top + (track - h) * self.scroll as f32 / (total - visible) as f32, 3.0, h, 1.5, rgba(INK, 0.25));
                }
            }
            1 => {
                c.text("کدام‌ها لیکوئید گلس باشند؟", 362.0, top + 14.0, 12.0, 600, rgb(MUTED), Right);
                for (i, name) in ELEMENTS.iter().enumerate() {
                    let y = top + 32.0 + i as f32 * 52.0;
                    if y + 48.0 > r.y + r.height {
                        break;
                    }
                    let on = self.settings.glass[i];
                    c.text(name, 362.0, y + 22.0, 14.0, 700, rgb(INK), Right);
                    c.rect(28.0, y + 8.0, 52.0, 30.0, 15.0, if on { rgb(DEEP) } else { rgba(INK, 0.15) });
                    c.rect(if on { 31.0 } else { 53.0 }, y + 11.0, 24.0, 24.0, 12.0, rgb(0xffffff));
                    self.hits.push((Rect::new(20.0, y, 350.0, 46.0), Action::Toggle(i)));
                }
            }
            _ => {
                for (i, name) in bg::NAMES.iter().enumerate() {
                    let y = top + 4.0 + i as f32 * 58.0;
                    let on = i == self.settings.bg;
                    c.rect(24.0, y, 342.0, 50.0, 18.0, if on { rgb(DEEP) } else { rgba(0x0b5c74, 0.08) });
                    c.text(name, 346.0, y + 25.0, 15.0, 800, rgb(if on { 0xffffff } else { INK }), Right);
                    if on {
                        c.icon(ic!("checkmark_alt"), 50.0, y + 25.0, 18.0, rgb(0xffffff));
                    }
                    self.hits.push((Rect::new(24.0, y, 342.0, 50.0), Action::Bg(i)));
                }
                let y = top + 182.0;
                c.text("پررنگی پس‌زمینه", 362.0, y + 13.0, 13.0, 700, rgb(INK), Right);
                slider(&mut c, y + 40.0, self.settings.intensity / 2.0);
                self.hits.push((Rect::new(20.0, y + 24.0, 350.0, 32.0), Action::Intensity));
            }
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<Action> {
        self.hits.iter().rev().find(|(r, _)| x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height).map(|h| h.1)
    }

    /// لغزنده راست‌به‌چپ است: کمینه سمت راست.
    fn slide(&mut self, action: Action, x: f32) {
        let t = ((350.0 - x) / 310.0).clamp(0.0, 1.0);
        match action {
            Action::Slider(i) => {
                let (_, _, min, max, _) = PARAMS[i];
                self.settings.p[i] = min + (max - min) * t;
                self.content_dirty = true;
            }
            Action::Intensity => {
                self.settings.intensity = t * 2.0;
                self.bg_dirty = true;
            }
            _ => {}
        }
    }

    /// مرکز ناحیه‌ی لمس یک عمل بر حسب پیکسل؛ برای آزمون.
    pub fn center(&self, action: Action) -> Option<(f32, f32)> {
        self.hits.iter().rev().find(|h| h.1 == action).map(|(r, _)| ((r.x + r.width / 2.0) * self.scale, (r.y + r.height / 2.0) * self.scale))
    }

    pub fn down(&mut self, px: f32, py: f32) {
        let (x, y) = (px / self.scale, py / self.scale);
        let action = self.hit(x, y);
        self.press = Some(Press { action, start: (x, y), scrolled: false });
        match action {
            Some(a @ (Action::Slider(_) | Action::Intensity)) => self.slide(a, x),
            Some(Action::Element(_)) => {
                self.scene.pointer_down(Vec2::new(x, y));
                self.overlay_dirty = true;
            }
            _ => {}
        }
    }

    pub fn moved(&mut self, px: f32, py: f32) {
        let (x, y) = (px / self.scale, py / self.scale);
        let Some(press) = self.press.as_mut() else { return };
        if let Some(a @ (Action::Slider(_) | Action::Intensity)) = press.action {
            // کشیدن عمودی روی لغزنده هم مقدار را عوض می‌کند؛ پیمایش از روی نام‌هاست.
            self.slide(a, x);
            return;
        }
        let dy = y - press.start.1;
        if self.panel && self.tab == 0 && dy.abs() > ROW * 0.5 {
            press.start = (x, y);
            press.scrolled = true;
            self.scroll = if dy < 0.0 { self.scroll + 1 } else { self.scroll.saturating_sub(1) };
            self.content_dirty = true;
        } else if (x - press.start.0).abs() > 12.0 || dy.abs() > 12.0 {
            press.scrolled = true;
        }
    }

    pub fn up(&mut self, px: f32, py: f32) {
        self.scene.pointer_up();
        let Some(press) = self.press.take() else { return };
        self.overlay_dirty = true;
        let released = self.hit(px / self.scale, py / self.scale);
        let save = matches!(press.action, Some(Action::Slider(_) | Action::Intensity | Action::Toggle(_) | Action::Bg(_) | Action::Reset));
        if !press.scrolled && released == press.action {
            let had_toast = self.toast;
            self.toast = false;
            match press.action {
                Some(Action::Tune) => (self.panel, self.scroll) = (true, 0),
                Some(Action::Close) => self.panel = false,
                Some(Action::Move) => self.panel_low = !self.panel_low,
                Some(Action::Tab(i)) => (self.tab, self.scroll) = (i, 0),
                Some(Action::Toggle(i)) => self.settings.glass[i] = !self.settings.glass[i],
                Some(Action::Bg(i)) => {
                    self.settings.bg = i;
                    self.bg_dirty = true;
                }
                Some(Action::Reset) => self.settings.p = std::array::from_fn(|i| PARAMS[i].4),
                Some(Action::Element(_)) => self.toast = true,
                _ => {}
            }
            let pressed_element = matches!(press.action, Some(Action::Element(_)));
            let changed = !matches!(press.action, None | Some(Action::Panel));
            // با لمس دکمه، صحنه را از نو نمی‌سازیم تا حرکت فنری آن دیده شود.
            if pressed_element {
                if !had_toast {
                    self.redraw_content_only();
                }
            } else if changed || had_toast {
                self.content_dirty = true;
            }
        }
        if save {
            if let Some(path) = &self.path {
                self.settings.save(path);
            }
        }
    }

    pub fn take_content_refresh(&mut self) -> bool {
        std::mem::take(&mut self.content_refresh)
    }

    fn redraw_content_only(&mut self) {
        self.draw_content();
        self.content_refresh = true;
    }
}

fn badge(c: &mut Canvas, cx: f32, cy: f32, size: f32, svg: &'static str, hue: u32) {
    c.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.32, rgba(hue, 0.13));
    c.icon(svg, cx, cy, size * 0.52, rgb(hue));
}

fn slider(c: &mut Canvas, y: f32, t: f32) {
    let t = t.clamp(0.0, 1.0);
    let x = 350.0 - 310.0 * t;
    c.rect(40.0, y - 3.0, 310.0, 6.0, 3.0, rgba(INK, 0.1));
    c.rect(x, y - 3.0, 350.0 - x, 6.0, 3.0, rgb(TURQ));
    c.shadow(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, 0.3);
    c.rect(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(0xffffff));
    c.border(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(TURQ));
}

/// نوشته و آیکون هر عنصر؛ روی شیشه یا روی بلور.
fn element_label(c: &mut Canvas, i: usize, f: Rect, glass: bool) {
    let (cx, cy) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
    match i {
        NAV => {
            let cell = (f.width - 12.0) / 3.0;
            for (j, (name, svg)) in [("دفتر مالی", ic!("book_fill")), ("تعهدات", ic!("arrow_right_arrow_left")), ("تنظیمات", ic!("gear_alt"))].into_iter().enumerate() {
                let x = f.x + f.width - 6.0 - cell * (j as f32 + 0.5);
                let col = rgb(if j == 0 { DEEP } else { INK });
                c.icon(svg, x, f.y + 23.0, 23.0, col);
                c.text(name, x, f.y + 47.0, 11.0, if j == 0 { 800 } else { 600 }, col, Center);
            }
        }
        CTA => {
            let w = c.text("ثبت تراکنش", cx - 11.0, cy, 16.0, 800, rgb(0xffffff), Center);
            c.icon(ic!("plus"), cx + w / 2.0 + 3.0, cy, 17.0, rgb(0xffffff));
        }
        CHART => c.icon(ic!("chart_bar_alt_fill"), cx, cy, 21.0, rgb(INK)),
        SEARCH => c.icon(ic!("search"), cx, cy, 21.0, rgb(INK)),
        _ => {
            c.text("خرج روزانه", f.x + f.width - 20.0, f.y + 22.0, 13.0, 800, rgb(INK), Right);
            c.text("امروز ۲۴۵٬۰۰۰", f.x + 20.0, f.y + 22.0, 12.0, 700, rgb(DEEP), Left);
            for day in 1..=30usize {
                let x = f.x + f.width - 24.0 - (day - 1) as f32 * 10.9;
                let (h, col) = match bg::DAILY.get(day - 1) {
                    Some(v) => (8.0 + 46.0 * v, if day == 22 { rgb(DEEP) } else { rgba(TURQ, if glass { 0.8 } else { 0.55 }) }),
                    None => (5.0, rgba(0x0b5c74, 0.14)),
                };
                c.rect(x, f.y + 98.0 - h, 6.5, h, 3.25, col);
                if [1, 8, 15, 22, 30].contains(&day) {
                    c.text(&fa(day), x + 3.25, f.y + 113.0, 10.0, 600, rgb(MUTED), Center);
                }
            }
        }
    }
}
