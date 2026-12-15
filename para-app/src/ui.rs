//! وضعیت برنامه، شیشه‌ها، پنل تنظیم و منطق لمس. مستقل از سیستم‌عامل.
use crate::bg;
use crate::core::fa;
use crate::pages::{self, ic, Doc, Page, Sample, Th};
use crate::paint::{blur, rgb, rgba, Align::*, Canvas, Type, W};
use liquid_rust::{Color as Lc, Glass, GlassId, Material, Rect, Scene, Shadow, Shape, Tone, Vec2};
use std::path::PathBuf;
use tiny_skia::Pixmap;

/// (کلید ذخیره، نام نمایشی، کمینه، بیشینه، پیش‌فرض)
pub const PARAMS: [(&str, &str, f32, f32, f32); 34] = [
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
    ("tint_all", "رنگ بقیه‌ی شیشه‌ها", 0.0, 1.0, 0.0),
    ("tint_r", "رنگ: قرمز", 0.0, 1.0, 0.0),
    ("tint_g", "رنگ: سبز", 0.0, 1.0, 0.28),
    ("tint_b", "رنگ: آبی", 0.0, 1.0, 0.55),
    ("roundness", "گردی گوشه‌ها", 0.0, 1.0, 1.0),
    ("smoothing", "نرمی انحنای گوشه", 0.0, 1.0, 0.6),
    ("merge", "چسبیدن شیشه‌ها به هم", 0.0, 40.0, 0.0),
    ("dim", "تیرگی پشت", 0.0, 1.0, 0.0),
    ("lift", "بالا بردن روشنی", 0.0, 0.5, 0.02),
    ("luminance", "روشنایی هدف", 0.0, 1.0, 0.96),
    ("luminance_mix", "شدت روشنایی هدف", 0.0, 1.0, 0.1),
    ("lighten", "سفیدی", 0.0, 1.0, 0.14),
    ("darken", "تیره کردن", 0.0, 1.0, 0.0),
    ("darken_to", "خاکستریِ تیره‌کردن", 0.0, 1.0, 1.0),
    ("dark_mix", "تیرگی شیشه در حالت تیره", 0.0, 1.0, 0.45),
    ("transparency", "لغزنده‌ی کلی شفافیت", 0.0, 1.0, 0.5),
    ("adaptive", "تطبیق با پشت", 0.0, 1.0, 0.0),
    ("increase_contrast", "کنتراست بیشتر", 0.0, 1.0, 0.0),
    ("reduce_transparency", "کاهش شفافیت", 0.0, 1.0, 0.0),
    ("reduce_motion", "کاهش حرکت", 0.0, 1.0, 0.0),
];
/// از این شماره به بعد کلید روشن/خاموش‌اند.
const FIRST_FLAG: usize = 30;

pub const ELEMENTS: [&str; 5] = ["نوار پایین", "دکمه‌ی ثبت", "دکمه‌ی تحلیل", "دکمه‌ی جستجو", "کارت خرج روزانه"];
const SHORT: [&str; 5] = ["نوار", "ثبت", "تحلیل", "جستجو", "کارت"];
const NAV: usize = 0;
const CTA: usize = 1;
const CHART: usize = 2;
const SEARCH: usize = 3;
const CARD: usize = 4;
const ROW: f32 = 54.0;
/// جابه‌جایی افقی، عمودی، پهنا و بلندی
const LAYOUT: [(&str, f32, f32); 4] = [("افقی (+ راست)", -180.0, 180.0), ("عمودی (+ پایین)", -650.0, 120.0), ("پهنا", -100.0, 100.0), ("بلندی", -30.0, 60.0)];

pub struct Settings {
    pub p: [f32; PARAMS.len()],
    pub glass: [bool; ELEMENTS.len()],
    pub off: [[f32; 4]; ELEMENTS.len()],
    pub bg: usize,
    pub intensity: f32,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { p: std::array::from_fn(|i| PARAMS[i].4), glass: [true, true, true, true, false], off: [[0.0; 4]; 5], bg: 0, intensity: 1.0, dark: false }
    }
}

impl Settings {
    fn load(path: &PathBuf) -> Self {
        let mut s = Self::default();
        for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let Ok(v) = v.parse::<f32>() else { continue };
            if !v.is_finite() {
                continue;
            }
            if let Some(i) = PARAMS.iter().position(|p| p.0 == k) {
                s.p[i] = v.clamp(PARAMS[i].2, PARAMS[i].3);
            } else if let Some(i) = k.strip_prefix("glass").and_then(|n| n.parse::<usize>().ok()) {
                if i < s.glass.len() {
                    s.glass[i] = v != 0.0;
                }
            } else if let Some(n) = k.strip_prefix("off").and_then(|n| n.parse::<usize>().ok()) {
                if n < 20 {
                    s.off[n / 4][n % 4] = v.clamp(LAYOUT[n % 4].1, LAYOUT[n % 4].2);
                }
            } else if k == "bg" {
                s.bg = (v as usize).min(bg::NAMES.len() - 1);
            } else if k == "intensity" {
                s.intensity = v.clamp(0.0, 2.0);
            } else if k == "dark" {
                s.dark = v != 0.0;
            }
        }
        s
    }
    fn save(&self, path: &PathBuf) {
        let mut out = format!("bg={}\nintensity={}\ndark={}\n", self.bg, self.intensity, self.dark as u8);
        for (i, p) in PARAMS.iter().enumerate() {
            out += &format!("{}={}\n", p.0, self.p[i]);
        }
        for (i, g) in self.glass.iter().enumerate() {
            out += &format!("glass{i}={}\n", *g as u8);
        }
        for (i, v) in self.off.iter().flatten().enumerate() {
            out += &format!("off{i}={v}\n");
        }
        let _ = std::fs::write(path, out);
    }
    fn get(&self, key: &str) -> f32 {
        self.p[PARAMS.iter().position(|p| p.0 == key).expect("param")]
    }
    fn material(&self, primary: bool) -> Material {
        let g = |k| self.get(k);
        let light = Tone { lift: g("lift"), luminance: g("luminance"), luminance_mix: g("luminance_mix"), lighten: g("lighten"), darken_to: g("darken_to"), darken: g("darken") };
        let dark = Tone { luminance: 0.1, luminance_mix: g("dark_mix"), lighten: 0.0, ..light };
        let color = |a| Some(Lc { r: g("tint_r"), g: g("tint_g"), b: g("tint_b"), a });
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
            light_tone: light,
            dark_tone: dark,
            adaptive: g("adaptive") > 0.5,
            tint: if g("tint_all") > 0.0 { color(g("tint_all")) } else { None },
            dim: g("dim"),
        };
        if primary {
            // دکمه‌ی اصلی سفید نمی‌شود تا نوشته‌ی سفیدش خوانا بماند.
            let deep = Tone { luminance_mix: 0.0, lighten: 0.0, darken_to: 0.35, darken: 0.35, ..light };
            let night = Tone { darken_to: 1.0, darken: 0.0, ..deep };
            (m.light_tone, m.dark_tone) = (deep, night);
            m.tint = color(g("tint"));
            // روی زمینه‌ی تیره همان رنگ تقریباً سیاه دیده می‌شود؛ روشن‌ترش می‌کنیم.
            if self.dark {
                m.tint = m.tint.map(|c| Lc { r: (c.r * 1.9).min(1.0), g: (c.g * 1.9).min(1.0), b: (c.b * 1.6).min(1.0), ..c });
                m.dark_tone = Tone { lift: 0.18, ..night };
            }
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
    Layout(usize),
    Pick(usize),
    ResetLayout,
    Intensity,
    Toggle(usize),
    Bg(usize),
    Theme(usize),
    Reset,
    Panel,
    Back,
    Soon,
    Key(u8),
    Kind(usize),
    Cat(usize),
    Importance(usize),
    Range(usize),
    Filter(usize),
}

impl Action {
    fn is_slider(self) -> bool {
        matches!(self, Action::Slider(_) | Action::Layout(_) | Action::Intensity)
    }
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
    pub page: Page,
    pub sample: Sample,
    ids: [Option<GlassId>; ELEMENTS.len()],
    path: Option<PathBuf>,
    scale: f32,
    height: f32,
    top: f32,
    bottom: f32,
    background: Pixmap,
    blurred: Pixmap,
    pub content: Pixmap,
    pub overlay: Pixmap,
    panel: bool,
    panel_low: bool,
    tab: usize,
    scroll: usize,
    picked: usize,
    hits: Vec<(Rect, Action)>,
    panel_hits: Vec<(Rect, Action)>,
    press: Option<Press>,
    toast: Option<&'static str>,
    bg_dirty: bool,
    content_dirty: bool,
    scene_dirty: bool,
    overlay_dirty: bool,
    /// هنوز به GPU فرستاده نشده‌اند.
    content_stale: bool,
    overlay_stale: bool,
}

impl Ui {
    pub fn new(path: Option<PathBuf>) -> Self {
        let settings = path.as_ref().map(Settings::load).unwrap_or_default();
        let one = Pixmap::new(1, 1).unwrap();
        Self {
            ty: Type::new(),
            settings,
            scene: Scene::new(),
            page: Page::Book,
            sample: Sample::default(),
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
            picked: CTA,
            hits: Vec::new(),
            panel_hits: Vec::new(),
            press: None,
            toast: None,
            bg_dirty: true,
            content_dirty: true,
            scene_dirty: true,
            overlay_dirty: true,
            content_stale: true,
            overlay_stale: true,
        }
    }

    /// اندازه بر حسب پیکسل؛ `top` و `bottom` حاشیه‌ی امن سیستم.
    pub fn resize(&mut self, w: u32, h: u32, top: u32, bottom: u32) {
        let scale = w as f32 / W;
        // بعضی گوشی‌ها ارتفاع نوار عنوان را هم در حاشیه‌ی بالا می‌شمارند؛ محدودش می‌کنیم.
        let (height, top, bottom) = (h as f32 / scale, (top as f32 / scale).min(34.0), bottom as f32 / scale);
        if (self.content.width(), self.content.height()) == (w, h) && self.top == top && self.bottom == bottom {
            return;
        }
        (self.scale, self.height, self.top, self.bottom) = (scale, height, top, bottom);
        self.content = Pixmap::new(w, h).unwrap();
        self.overlay = Pixmap::new(w, h).unwrap();
        self.invalidate();
    }

    pub fn invalidate(&mut self) {
        (self.bg_dirty, self.content_dirty, self.scene_dirty, self.overlay_dirty) = (true, true, true, true);
    }

    pub fn overlay_dirty(&self) -> bool {
        self.overlay_dirty
    }

    pub fn dirty(&self) -> bool {
        self.bg_dirty || self.content_dirty || self.scene_dirty || self.overlay_dirty
    }

    fn header_cy(&self) -> f32 {
        self.top + 30.0
    }
    fn nav_y(&self) -> f32 {
        self.height - self.bottom - 16.0 - 63.0
    }

    fn visible(&self, i: usize) -> bool {
        match self.page {
            Page::Book => true,
            Page::Debts => i == NAV || i == CTA,
            Page::Record => i == CTA,
            Page::Insights | Page::Settings => i == NAV,
        }
    }

    /// جای پیش‌فرض.
    fn base_rect(&self, i: usize) -> Rect {
        let cy = self.header_cy();
        match i {
            NAV => Rect::new(34.0, self.nav_y(), 322.0, 63.0),
            CTA if self.page == Page::Record => Rect::new(24.0, self.height - self.bottom - 12.0 - 54.0, 342.0, 54.0),
            CTA => Rect::new(24.0, self.nav_y() - 70.0, 342.0, 54.0),
            CHART => Rect::new(76.0, cy - 22.0, 44.0, 44.0),
            SEARCH => Rect::new(128.0, cy - 22.0, 44.0, 44.0),
            _ => Rect::new(16.0, cy - 56.0 + 240.0, 358.0, 128.0),
        }
    }

    /// جای پیش‌فرض به‌اضافه‌ی تنظیم کاربر، بدون بیرون زدن از صفحه.
    fn element_rect(&self, i: usize) -> Rect {
        let b = self.base_rect(i);
        let [dx, dy, dw, dh] = self.settings.off[i];
        let w = (b.width + dw).clamp(36.0, W);
        let h = (b.height + dh).max(36.0);
        let x = (b.x + dx - (w - b.width) / 2.0).clamp(0.0, W - w);
        let y = (b.y + dy - (h - b.height) / 2.0).clamp(self.top, (self.height - h).max(self.top));
        Rect::new(x, y, w, h)
    }

    fn panel_rect(&self) -> Rect {
        let h = 430.0f32.min(self.height - self.top - self.bottom - 190.0);
        let y = if self.panel_low { self.height - self.bottom - h - 10.0 } else { self.top + 8.0 };
        Rect::new(10.0, y, 370.0, h)
    }

    fn rebuild_scene(&mut self) {
        let s = &self.settings;
        let mut scene = Scene::new();
        scene.appearance.dark = s.dark;
        scene.appearance.adapt_to_content = s.get("adaptive") > 0.5;
        scene.appearance.transparency = s.get("transparency");
        scene.appearance.increase_contrast = s.get("increase_contrast") > 0.5;
        scene.appearance.reduce_transparency = s.get("reduce_transparency") > 0.5;
        scene.appearance.reduce_motion = s.get("reduce_motion") > 0.5;
        let merge = s.get("merge");
        let container = (merge > 0.0).then(|| scene.add_container(merge, 0));
        let (round, smoothing) = (s.get("roundness"), s.get("smoothing"));
        let mut ids = [None; 5];
        for i in 0..ELEMENTS.len() {
            if !self.visible(i) || !s.glass[i] {
                continue;
            }
            let rect = self.element_rect(i);
            let shape = match (i, round >= 0.999) {
                (CARD, true) => Shape::Rounded(28.0),
                (CARD, false) => Shape::Smooth { radius: 28.0 * round, smoothing },
                (_, true) => Shape::Capsule,
                (_, false) => Shape::Smooth { radius: rect.width.min(rect.height) / 2.0 * round, smoothing },
            };
            let mut glass = Glass::new(rect).shape(shape).material(s.material(i == CTA));
            if i != CARD {
                glass = glass.interactive();
            }
            if let Some(c) = container {
                glass = glass.container(c);
            }
            ids[i] = Some(scene.add(glass));
        }
        while scene.update(1.0 / 120.0) {}
        self.scene = scene;
        self.ids = ids;
    }

    pub fn take_stale(&mut self) -> (bool, bool) {
        (std::mem::take(&mut self.content_stale), std::mem::take(&mut self.overlay_stale))
    }

    /// آن‌چه تغییر کرده را دوباره می‌سازد.
    pub fn prepare(&mut self) {
        if std::mem::take(&mut self.bg_dirty) {
            let (w, h) = (self.content.width(), self.content.height());
            let mut back = Pixmap::new(w, h).unwrap();
            bg::draw(&mut Canvas { px: &mut back, ty: &mut self.ty, scale: self.scale, dark: self.settings.dark }, self.settings.bg, self.height, self.settings.intensity);
            let mut soft = back.clone();
            blur(&mut soft, (7.0 * self.scale) as usize);
            (self.background, self.blurred) = (back, soft);
            self.content_dirty = true;
        }
        let changed = std::mem::take(&mut self.content_dirty);
        if changed {
            self.draw_content();
            (self.content_stale, self.overlay_dirty) = (true, true);
        }
        if std::mem::take(&mut self.scene_dirty) {
            self.rebuild_scene();
            self.overlay_dirty = true;
        }
    }

    fn draw_content(&mut self) {
        let mut content = std::mem::replace(&mut self.content, Pixmap::new(1, 1).unwrap());
        content.data_mut().copy_from_slice(self.background.data());
        let th = Th::of(self.settings.dark);
        let dark = self.settings.dark;
        let cta_base = self.base_rect(CTA).y;
        let cta_y = self.element_rect(CTA).y;
        let cy = self.header_cy();
        let plain: Vec<(usize, Rect)> = (0..ELEMENTS.len()).filter(|&i| self.visible(i) && !self.settings.glass[i]).map(|i| (i, self.element_rect(i))).collect();
        let round = self.settings.get("roundness");
        let mut hits = Vec::new();
        let mut doc = Doc { c: Canvas { px: &mut content, ty: &mut self.ty, scale: self.scale, dark }, back: &self.blurred, hits: &mut hits, th, cy, floor: cta_base };
        match self.page {
            Page::Book => doc.book(),
            Page::Record => doc.record(&self.sample, cta_y),
            Page::Insights => doc.insights(&self.sample),
            Page::Debts => doc.debts(&self.sample),
            Page::Settings => doc.settings(dark),
        }
        doc.round(46.0, ic!("paintbrush_fill"), Action::Tune);

        // عنصرهایی که شیشه نیستند همین‌جا با بلور مات کشیده می‌شوند.
        for (i, f) in plain {
            let r = if i == CARD { 28.0 } else { f.width.min(f.height) / 2.0 } * round;
            if i == CTA {
                doc.c.shadow(f.x, f.y, f.width, f.height, r, 0.28);
                doc.c.grad(f.x, f.y, f.width, f.height, r, 0x1066c4, 0x057b86);
            } else {
                doc.c.frost(&self.blurred, f.x, f.y, f.width, f.height, r, 0.68);
            }
            label(&mut doc.c, i, f, false, self.page, self.sample.kind, th);
        }
        self.hits = hits;
        self.content = content;
    }

    /// لایه‌ی روی شیشه: نوشته‌ی دکمه‌ها، پیام کوتاه و پنل تنظیم.
    pub fn draw_overlay(&mut self) {
        let mut overlay = std::mem::replace(&mut self.overlay, Pixmap::new(1, 1).unwrap());
        overlay.fill(tiny_skia::Color::TRANSPARENT);
        let dark = self.settings.dark;
        let th = Th::of(dark);
        let mut c = Canvas { px: &mut overlay, ty: &mut self.ty, scale: self.scale, dark };
        for i in 0..ELEMENTS.len() {
            if let Some(f) = self.ids[i].and_then(|id| self.scene.current_frame(id)) {
                label(&mut c, i, f, true, self.page, self.sample.kind, th);
            }
        }
        if let Some(message) = self.toast.filter(|_| !self.panel) {
            let y = self.height - self.bottom - 195.0;
            c.rect(50.0, y, 290.0, 36.0, 18.0, rgba(0x0c2436, 0.93));
            c.text(message, 195.0, y + 18.0, 12.0, 600, rgb(0xffffff), Center);
        }
        self.panel_hits.clear();
        if self.panel {
            self.draw_panel(&mut overlay);
        }
        self.overlay = overlay;
        self.overlay_dirty = false;
        self.overlay_stale = true;
    }

    fn draw_panel(&mut self, target: &mut Pixmap) {
        let r = self.panel_rect();
        let dark = self.settings.dark;
        let th = Th::of(dark);
        let mut hits = vec![(r, Action::Panel)];
        let mut c = Canvas { px: target, ty: &mut self.ty, scale: self.scale, dark };
        c.shadow(r.x, r.y, r.width, r.height, 28.0, 0.3);
        c.rect(r.x, r.y, r.width, r.height, 28.0, if dark { rgba(0x0f2536, 0.98) } else { rgba(0xffffff, 0.97) });

        let hy = r.y + 32.0;
        for (x, svg, action) in [(36.0, ic!("xmark"), Action::Close), (78.0, if self.panel_low { ic!("tray_arrow_up_fill") } else { ic!("tray_arrow_down_fill") }, Action::Move)] {
            c.rect(x - 18.0, hy - 18.0, 36.0, 36.0, 18.0, rgba(th.soft, 0.1));
            c.icon(svg, x, hy, 17.0, rgb(th.ink));
            hits.push((Rect::new(x - 20.0, hy - 20.0, 40.0, 40.0), action));
        }
        c.rect(104.0, hy - 19.0, 262.0, 38.0, 19.0, rgba(th.soft, 0.1));
        for (i, name) in ["شیشه", "دکمه‌ها", "چیدمان", "پس‌زمینه"].iter().enumerate() {
            let w = 256.0 / 4.0;
            let x = 363.0 - w * (i as f32 + 1.0);
            if i == self.tab {
                c.rect(x, hy - 16.0, w, 32.0, 16.0, rgb(th.solid));
            }
            c.text(name, x + w / 2.0, hy, 12.0, 700, rgb(if i == self.tab { 0xffffff } else { th.muted }), Center);
            hits.push((Rect::new(x, hy - 20.0, w, 40.0), Action::Tab(i)));
        }

        let top = r.y + 62.0;
        match self.tab {
            0 => {
                let visible = ((r.height - 70.0) / ROW) as usize;
                let total = PARAMS.len() + 1;
                self.scroll = self.scroll.min(total.saturating_sub(visible));
                for (row, i) in (self.scroll..total).take(visible).enumerate() {
                    let y = top + row as f32 * ROW;
                    if i == PARAMS.len() {
                        button(&mut c, &mut hits, Rect::new(80.0, y + 8.0, 230.0, 40.0), "بازگشت به پیش‌فرض", false, th, Action::Reset);
                        continue;
                    }
                    let (key, name, min, max, _) = PARAMS[i];
                    let v = self.settings.p[i];
                    let w = c.text(name, 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                    c.text(key, 354.0 - w, y + 14.0, 9.0, 500, rgb(th.muted), Right);
                    let shown = if i >= FIRST_FLAG {
                        if v > 0.5 { "روشن".to_string() } else { "خاموش".to_string() }
                    } else {
                        fa(if max > 2.0 { format!("{v:.0}") } else { format!("{v:.2}") }).replace('.', "٫")
                    };
                    c.text(&shown, 28.0, y + 13.0, 13.0, 800, rgb(th.deep), Left);
                    slider(&mut c, y + 36.0, (v - min) / (max - min), th);
                    hits.push((Rect::new(20.0, y + 22.0, 350.0, 30.0), Action::Slider(i)));
                }
                if total > visible {
                    let track = visible as f32 * ROW - 8.0;
                    let h = track * visible as f32 / total as f32;
                    c.rect(13.0, top + (track - h) * self.scroll as f32 / (total - visible) as f32, 3.0, h, 1.5, rgba(th.ink, 0.25));
                }
            }
            1 => {
                c.text("کدام‌ها لیکوئید گلس باشند؟", 362.0, top + 14.0, 12.0, 600, rgb(th.muted), Right);
                for (i, name) in ELEMENTS.iter().enumerate() {
                    let y = top + 32.0 + i as f32 * 50.0;
                    if y + 46.0 > r.y + r.height {
                        break;
                    }
                    let on = self.settings.glass[i];
                    c.text(name, 362.0, y + 22.0, 14.0, 700, rgb(th.ink), Right);
                    c.rect(28.0, y + 8.0, 52.0, 30.0, 15.0, if on { rgb(th.solid) } else { rgba(th.soft, 0.22) });
                    c.rect(if on { 31.0 } else { 53.0 }, y + 11.0, 24.0, 24.0, 12.0, rgb(0xffffff));
                    hits.push((Rect::new(20.0, y, 350.0, 46.0), Action::Toggle(i)));
                }
            }
            2 => {
                for (i, name) in SHORT.iter().enumerate() {
                    let rect = Rect::new(256.0 - (i % 3) as f32 * 116.0, top + (i / 3) as f32 * 40.0, 110.0, 34.0);
                    button(&mut c, &mut hits, rect, name, i == self.picked, th, Action::Pick(i));
                }
                for (k, (name, min, max)) in LAYOUT.iter().enumerate() {
                    let y = top + 86.0 + k as f32 * 50.0;
                    let v = self.settings.off[self.picked][k];
                    c.text(name, 362.0, y + 10.0, 13.0, 700, rgb(th.ink), Right);
                    c.text(&fa(format!("{v:.0}")), 28.0, y + 10.0, 13.0, 800, rgb(th.deep), Left);
                    slider(&mut c, y + 32.0, (v - min) / (max - min), th);
                    hits.push((Rect::new(20.0, y + 18.0, 350.0, 30.0), Action::Layout(k)));
                }
                let y = top + 292.0;
                if y + 36.0 <= r.y + r.height {
                    button(&mut c, &mut hits, Rect::new(80.0, y, 230.0, 36.0), "همه به جای اول", false, th, Action::ResetLayout);
                }
            }
            _ => {
                for (i, name) in bg::NAMES.iter().enumerate() {
                    let rect = Rect::new(198.0 - (i % 2) as f32 * 174.0, top + (i / 2) as f32 * 48.0, 168.0, 42.0);
                    button(&mut c, &mut hits, rect, name, i == self.settings.bg, th, Action::Bg(i));
                }
                let y = top + 156.0;
                c.text("حالت", 362.0, y + 18.0, 13.0, 700, rgb(th.ink), Right);
                for (i, name) in ["روشن", "تیره"].iter().enumerate() {
                    let rect = Rect::new(150.0 - i as f32 * 126.0, y, 120.0, 36.0);
                    button(&mut c, &mut hits, rect, name, (i == 1) == dark, th, Action::Theme(i));
                }
                let y = top + 208.0;
                c.text("پررنگی پس‌زمینه", 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                slider(&mut c, y + 40.0, self.settings.intensity / 2.0, th);
                hits.push((Rect::new(20.0, y + 24.0, 350.0, 32.0), Action::Intensity));
            }
        }
        self.panel_hits = hits;
    }

    fn hit(&self, x: f32, y: f32) -> Option<Action> {
        let inside = |r: &Rect| x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height;
        if let Some(h) = self.panel_hits.iter().rev().find(|h| inside(&h.0)) {
            return Some(h.1);
        }
        let element = [CTA, NAV, CHART, SEARCH].into_iter().find(|&i| self.visible(i) && inside(&self.element_rect(i)));
        element.map(Action::Element).or_else(|| self.hits.iter().rev().find(|h| inside(&h.0)).map(|h| h.1))
    }

    /// لغزنده راست‌به‌چپ است: کمینه سمت راست.
    fn slide(&mut self, action: Action, x: f32) {
        let t = ((350.0 - x) / 310.0).clamp(0.0, 1.0);
        match action {
            Action::Slider(i) => {
                let (_, _, min, max, _) = PARAMS[i];
                let v = min + (max - min) * t;
                let v = if i >= FIRST_FLAG { v.round() } else { v };
                if v != self.settings.p[i] {
                    self.settings.p[i] = v;
                    (self.scene_dirty, self.overlay_dirty) = (true, true);
                }
            }
            Action::Layout(k) => {
                let (_, min, max) = LAYOUT[k];
                let v = (min + (max - min) * t).round();
                let cell = &mut self.settings.off[self.picked][k];
                if v != *cell {
                    *cell = v;
                    (self.scene_dirty, self.overlay_dirty) = (true, true);
                }
            }
            // پس‌زمینه سنگین است؛ بعد از برداشتن انگشت کشیده می‌شود.
            Action::Intensity => {
                self.settings.intensity = t * 2.0;
                self.overlay_dirty = true;
            }
            _ => {}
        }
    }

    /// مرکز ناحیه‌ی لمس یک عمل بر حسب پیکسل؛ برای آزمون.
    pub fn center(&self, action: Action) -> Option<(f32, f32)> {
        let rect = match action {
            Action::Element(i) if self.visible(i) => Some(self.element_rect(i)),
            _ => self.panel_hits.iter().chain(&self.hits).rev().find(|h| h.1 == action).map(|h| h.0),
        };
        rect.map(|r| ((r.x + r.width / 2.0) * self.scale, (r.y + r.height / 2.0) * self.scale))
    }

    pub fn down(&mut self, px: f32, py: f32) {
        let (x, y) = (px / self.scale, py / self.scale);
        let action = self.hit(x, y);
        self.press = Some(Press { action, start: (x, y), scrolled: false });
        match action {
            Some(a) if a.is_slider() => self.slide(a, x),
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
        if let Some(a) = press.action.filter(|a| a.is_slider()) {
            // پیمایش فهرست از روی نام‌هاست، نه روی لغزنده.
            self.slide(a, x);
            return;
        }
        let dy = y - press.start.1;
        if self.panel && self.tab == 0 && dy.abs() > ROW * 0.5 {
            press.start = (x, y);
            press.scrolled = true;
            self.scroll = if dy < 0.0 { self.scroll + 1 } else { self.scroll.saturating_sub(1) };
            self.overlay_dirty = true;
        } else if (x - press.start.0).abs() > 12.0 || dy.abs() > 12.0 {
            press.scrolled = true;
        }
    }

    fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            (self.content_dirty, self.scene_dirty) = (true, true);
        }
    }

    fn set_dark(&mut self, dark: bool) {
        if self.settings.dark != dark {
            self.settings.dark = dark;
            self.invalidate();
        }
    }

    pub fn up(&mut self, px: f32, py: f32) {
        self.scene.pointer_up();
        let Some(press) = self.press.take() else { return };
        let (x, y) = (px / self.scale, py / self.scale);
        if matches!(press.action, Some(Action::Element(_))) {
            self.overlay_dirty = true;
        }
        if let Some(a) = press.action.filter(|a| a.is_slider()) {
            match a {
                Action::Intensity => self.bg_dirty = true,
                // عنصر غیرشیشه‌ای و صفحه‌کلید در محتوا کشیده می‌شوند.
                Action::Layout(_) if !self.settings.glass[self.picked] || self.page == Page::Record => self.content_dirty = true,
                Action::Slider(i) if PARAMS[i].0 == "roundness" && self.settings.glass.contains(&false) => self.content_dirty = true,
                _ => {}
            }
            self.save();
            return;
        }
        if press.scrolled || self.hit(x, y) != press.action {
            return;
        }
        if self.toast.take().is_some() {
            self.overlay_dirty = true;
        }
        let Some(action) = press.action else { return };
        match action {
            Action::Element(NAV) => {
                let f = self.element_rect(NAV);
                let cell = ((f.x + f.width - x) / (f.width / 3.0)) as usize;
                self.go([Page::Book, Page::Debts, Page::Settings][cell.min(2)]);
            }
            Action::Element(CHART) => self.go(Page::Insights),
            Action::Element(SEARCH) => self.say("جستجو هنوز ساخته نشده است"),
            Action::Element(_) if self.page == Page::Book => self.go(Page::Record),
            Action::Element(_) => self.say("نمونه است؛ چیزی ذخیره نمی‌شود"),
            Action::Soon => self.say("این بخش هنوز ساخته نشده است"),
            Action::Back => self.go(Page::Book),
            Action::Tune => {
                (self.panel, self.scroll) = (true, 0);
                self.overlay_dirty = true;
            }
            Action::Close => {
                self.panel = false;
                self.panel_hits.clear();
                self.overlay_dirty = true;
            }
            Action::Move => {
                self.panel_low = !self.panel_low;
                self.overlay_dirty = true;
            }
            Action::Tab(i) => {
                (self.tab, self.scroll) = (i, 0);
                self.overlay_dirty = true;
            }
            Action::Pick(i) => {
                self.picked = i;
                self.overlay_dirty = true;
            }
            Action::Toggle(i) => {
                self.settings.glass[i] = !self.settings.glass[i];
                (self.content_dirty, self.scene_dirty) = (true, true);
            }
            Action::Bg(i) => {
                self.settings.bg = i;
                self.bg_dirty = true;
            }
            Action::Theme(i) => self.set_dark(i == 1),
            Action::Reset => {
                self.settings.p = std::array::from_fn(|i| PARAMS[i].4);
                (self.content_dirty, self.scene_dirty) = (true, true);
            }
            Action::ResetLayout => {
                self.settings.off = [[0.0; 4]; 5];
                (self.content_dirty, self.scene_dirty) = (true, true);
            }
            Action::Key(k) => {
                let n = self.sample.amount;
                self.sample.amount = match k {
                    11 => n / 10,
                    10 if n < 100_000_000 => n * 1000,
                    d if d < 10 && n < 10_000_000_000 => n * 10 + u64::from(d),
                    _ => n,
                };
                self.content_dirty = true;
            }
            Action::Kind(i) => {
                self.sample.kind = i;
                (self.content_dirty, self.overlay_dirty) = (true, true);
            }
            Action::Cat(i) => (self.sample.cat, self.content_dirty) = (i, true),
            Action::Importance(i) => (self.sample.importance, self.content_dirty) = (i, true),
            Action::Range(i) => (self.sample.range, self.content_dirty) = (i, true),
            Action::Filter(i) => (self.sample.filter, self.content_dirty) = (i, true),
            _ => {}
        }
        if matches!(action, Action::Toggle(_) | Action::Bg(_) | Action::Theme(_) | Action::Reset | Action::ResetLayout) {
            self.save();
        }
    }

    fn say(&mut self, message: &'static str) {
        self.toast = Some(message);
        self.overlay_dirty = true;
    }

    fn save(&self) {
        if let Some(path) = &self.path {
            self.settings.save(path);
        }
    }
}

fn button(c: &mut Canvas, hits: &mut Vec<(Rect, Action)>, r: Rect, name: &str, on: bool, th: Th, action: Action) {
    c.rect(r.x, r.y, r.width, r.height, r.height / 2.0, if on { rgb(th.solid) } else { rgba(th.soft, 0.11) });
    c.text(name, r.x + r.width / 2.0, r.y + r.height / 2.0, 13.0, 800, rgb(if on { 0xffffff } else { th.ink }), Center);
    hits.push((r, action));
}

fn slider(c: &mut Canvas, y: f32, t: f32, th: Th) {
    let t = t.clamp(0.0, 1.0);
    let x = 350.0 - 310.0 * t;
    c.rect(40.0, y - 3.0, 310.0, 6.0, 3.0, rgba(th.soft, 0.16));
    c.rect(x, y - 3.0, 350.0 - x, 6.0, 3.0, rgb(th.turq));
    c.rect(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(0xffffff));
    c.border(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(th.turq));
}

/// نوشته و آیکون هر عنصر؛ روی شیشه یا روی بلور.
fn label(c: &mut Canvas, i: usize, f: Rect, glass: bool, page: Page, kind: usize, th: Th) {
    let (cx, cy) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
    match i {
        NAV => {
            let cell = (f.width - 12.0) / 3.0;
            let on = match page {
                Page::Debts => 1,
                Page::Settings => 2,
                _ => 0,
            };
            for (j, (name, svg)) in [("دفتر مالی", ic!("book_fill")), ("تعهدات", ic!("arrow_right_arrow_left")), ("تنظیمات", ic!("gear_alt"))].into_iter().enumerate() {
                let x = f.x + f.width - 6.0 - cell * (j as f32 + 0.5);
                let col = rgb(if j == on { th.deep } else { th.ink });
                c.icon(svg, x, cy - 8.5, 23.0, col);
                c.text(name, x, cy + 15.5, 11.0, if j == on { 800 } else { 600 }, col, Center);
            }
        }
        CTA => {
            let (text, plus) = match page {
                Page::Record => (if kind == 0 { "ثبت هزینه" } else { "ثبت درآمد" }, false),
                Page::Debts => ("ثبت تعهد جدید", true),
                _ => ("ثبت تراکنش", true),
            };
            let shift = if plus { 11.0 } else { 0.0 };
            let w = c.text(text, cx - shift, cy, 16.0, 800, rgb(0xffffff), Center);
            if plus {
                c.icon(ic!("plus"), cx + w / 2.0 + 14.0 - shift, cy, 17.0, rgb(0xffffff));
            }
        }
        CHART => c.icon(ic!("chart_bar_alt_fill"), cx, cy, 21.0, rgb(th.ink)),
        SEARCH => c.icon(ic!("search"), cx, cy, 21.0, rgb(th.ink)),
        _ => pages::card(c, f, th, glass),
    }
}
