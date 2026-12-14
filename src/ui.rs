//! صفحه‌ی «دفتر مالی»، پنل تنظیم شیشه و منطق لمس. مستقل از سیستم‌عامل.
use crate::bg;
use crate::core::{fa, money};
use crate::paint::{blur, rgb, rgba, Align::*, Canvas, Type, W};
use liquid_rust::{Color as Lc, Glass, GlassId, Material, Rect, Scene, Shadow, Shape, Tone, Vec2};
use std::path::PathBuf;
use tiny_skia::Pixmap;

/// رنگ‌های صفحه؛ روشن و تاریک.
#[derive(Clone, Copy)]
pub struct Theme {
    pub ink: u32,
    pub muted: u32,
    pub deep: u32,
    pub turq: u32,
    pub blue: u32,
    pub gain: u32,
    /// نوشته روی رنگ `deep`
    pub on_deep: u32,
    /// زمینه‌ی پنل
    pub sheet: u32,
    /// زمینه‌ی پیام کوتاه
    pub toast: u32,
    pub dark: bool,
}

pub const LIGHT: Theme = Theme { ink: 0x0c2436, muted: 0x5a7182, deep: 0x047783, turq: 0x0bb5c2, blue: 0x1470d8, gain: 0x08794c, on_deep: 0xffffff, sheet: 0xffffff, toast: 0x0c2436, dark: false };
pub const DARK: Theme = Theme { ink: 0xeaf4f8, muted: 0x9db3c0, deep: 0x5fd8e3, turq: 0x1cc4d1, blue: 0x6aa9ff, gain: 0x4fd6a0, on_deep: 0x06222a, sheet: 0x122330, toast: 0x2c4558, dark: true };

impl Theme {
    /// پس‌زمینه‌ی کم‌رنگ دکمه‌های کوچک پنل
    fn soft(&self) -> tiny_skia::Color {
        if self.dark {
            rgba(0xffffff, 0.10)
        } else {
            rgba(0x0b5c74, 0.08)
        }
    }
}

macro_rules! ic {
    ($n:literal) => {
        include_str!(concat!("../assets/icons/", $n, ".svg"))
    };
}

/// (کلید ذخیره، نام نمایشی، کمینه، بیشینه، پیش‌فرض)
pub const PARAMS: [(&str, &str, f32, f32, f32); 30] = [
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
    ("outline", "خط سفید دور شیشه‌ها", 0.0, 1.0, 0.9),
    ("shadow_opacity", "پررنگی سایه", 0.0, 0.6, 0.14),
    ("shadow_blur", "نرمی سایه", 0.0, 50.0, 22.0),
    ("shadow_y", "فاصله‌ی سایه", 0.0, 30.0, 8.0),
    ("tint", "غلظت رنگ دکمه‌ی ثبت", 0.0, 1.0, 0.85),
    ("tint_r", "دکمه‌ی ثبت: قرمز", 0.0, 1.0, 0.0),
    ("tint_g", "دکمه‌ی ثبت: سبز", 0.0, 1.0, 0.28),
    ("tint_b", "دکمه‌ی ثبت: آبی", 0.0, 1.0, 0.55),
    ("card_radius", "گردی گوشه‌ی کارت", 0.0, 60.0, 28.0),
    ("dim", "تیرگی پشت", 0.0, 1.0, 0.0),
    ("lift", "بالا بردن روشنی", 0.0, 0.5, 0.02),
    ("luminance", "روشنایی هدف", 0.0, 1.0, 0.96),
    ("luminance_mix", "شدت روشنایی هدف", 0.0, 1.0, 0.1),
    ("lighten", "سفیدی", 0.0, 1.0, 0.14),
    ("darken", "تیره کردن", 0.0, 1.0, 0.0),
    ("darken_to", "خاکستریِ تیره‌کردن", 0.0, 1.0, 1.0),
    ("dark_luminance", "حالت تاریک: روشنایی هدف", 0.0, 1.0, 0.16),
    ("dark_luminance_mix", "حالت تاریک: شدت روشنایی", 0.0, 1.0, 0.35),
    ("dark_lighten", "حالت تاریک: سفیدی", 0.0, 1.0, 0.03),
    ("transparency", "لغزنده‌ی کلی شفافیت", 0.0, 1.0, 0.5),
];
pub const ELEMENTS: [&str; 5] = ["نوار پایین", "دکمه‌ی ثبت تراکنش", "دکمه‌ی تحلیل", "دکمه‌ی جستجو", "کارت خرج روزانه"];
/// نام کوتاه برای انتخاب در زبانه‌ی چیدمان؛ آخری سربرگ است.
const PICK: [&str; 6] = ["نوار", "ثبت", "تحلیل", "جستجو", "کارت", "سربرگ"];
/// (کلید، نام، کمینه، بیشینه): جابه‌جایی و اندازه‌ی هر عنصر بر حسب نقطه
pub const GEO: [(&str, &str, f32, f32); 4] = [("dx", "جابه‌جایی افقی", -140.0, 140.0), ("dy", "جابه‌جایی عمودی", -300.0, 300.0), ("dw", "تغییر پهنا", -200.0, 200.0), ("dh", "تغییر ارتفاع", -40.0, 80.0)];
/// (کمینه، بیشینه، پیش‌فرض) ارتفاع سربرگ
const HEADER_DY: (f32, f32, f32) = (-40.0, 40.0, -14.0);
pub const PAGES: [&str; 3] = ["دفتر مالی", "تعهدات", "تنظیمات"];
const TITLES: [&str; 3] = ["آذر ۱۴۰۵", "تعهدات", "تنظیمات"];

const NAV: usize = 0;
const CTA: usize = 1;
const CHART: usize = 2;
const SEARCH: usize = 3;
const CARD: usize = 4;
const HEADER: usize = 5;
const ROW: f32 = 54.0;

pub struct Settings {
    pub p: [f32; PARAMS.len()],
    pub glass: [bool; ELEMENTS.len()],
    pub geo: [[f32; 4]; ELEMENTS.len()],
    pub header_dy: f32,
    pub bg: usize,
    pub intensity: f32,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { p: std::array::from_fn(|i| PARAMS[i].4), glass: [true, true, true, true, false], geo: Default::default(), header_dy: HEADER_DY.2, bg: 0, intensity: 1.0, dark: false }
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
            } else if let Some((i, key)) = k.strip_prefix("geo").and_then(|r| r.split_once('_')) {
                if let (Ok(i), Some(j)) = (i.parse::<usize>(), GEO.iter().position(|g| g.0 == key)) {
                    if i < s.geo.len() {
                        s.geo[i][j] = v.clamp(GEO[j].2, GEO[j].3);
                    }
                }
            } else if k == "header_dy" {
                s.header_dy = v.clamp(HEADER_DY.0, HEADER_DY.1);
            } else if k == "dark" {
                s.dark = v != 0.0;
            } else if k == "bg" {
                s.bg = (v as usize).min(bg::NAMES.len() - 1);
            } else if k == "intensity" {
                s.intensity = v.clamp(0.0, 2.0);
            }
        }
        s
    }
    fn save(&self, path: &PathBuf) {
        let mut out = format!("bg={}\nintensity={}\ndark={}\nheader_dy={}\n", self.bg, self.intensity, self.dark as u8, self.header_dy);
        for (i, p) in PARAMS.iter().enumerate() {
            out += &format!("{}={}\n", p.0, self.p[i]);
        }
        for (i, g) in self.glass.iter().enumerate() {
            out += &format!("glass{i}={}\n", *g as u8);
        }
        for (i, g) in self.geo.iter().enumerate() {
            for (j, v) in g.iter().enumerate() {
                out += &format!("geo{i}_{}={v}\n", GEO[j].0);
            }
        }
        let _ = std::fs::write(path, out);
    }
    fn get(&self, key: &str) -> f32 {
        self.p[PARAMS.iter().position(|p| p.0 == key).expect("param")]
    }
    fn material(&self, primary: bool) -> Material {
        let g = |k| self.get(k);
        let tone = Tone { lift: g("lift"), luminance: g("luminance"), luminance_mix: g("luminance_mix"), lighten: g("lighten"), darken_to: g("darken_to"), darken: g("darken") };
        let dark_tone = Tone { luminance: g("dark_luminance"), luminance_mix: g("dark_luminance_mix"), lighten: g("dark_lighten"), ..tone };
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
            dark_tone,
            adaptive: false,
            tint: None,
            dim: g("dim"),
        };
        if primary {
            // دکمه‌ی اصلی سفید نمی‌شود تا نوشته‌ی سفیدش خوانا بماند.
            let deep = Tone { luminance_mix: 0.0, lighten: 0.0, darken_to: 0.35, darken: 0.35, ..tone };
            (m.light_tone, m.dark_tone) = (deep, deep);
            m.tint = Some(Lc { r: g("tint_r"), g: g("tint_g"), b: g("tint_b"), a: g("tint") });
        }
        m
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Element(usize),
    Page(usize),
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
    Pick(usize),
    Geo(usize),
    Header,
    ResetLayout,
    Dark,
    BgNext,
    List,
}

#[derive(Clone, Copy, PartialEq)]
enum Hue {
    Blue,
    Gain,
    Deep,
}

#[derive(Clone)]
struct Tx {
    date: &'static str,
    icon: &'static str,
    name: &'static str,
    sub: &'static str,
    plus: bool,
    amount: u64,
    hue: Hue,
}

/// نمونه‌هایی که با دکمه‌ی «ثبت تراکنش» یکی‌یکی اضافه می‌شوند: آیکون، نام، توضیح، مبلغ، رنگ.
const NEW_TX: [(&str, &str, &str, u64, Hue); 4] = [
    (ic!("car_fill"), "حمل‌ونقل", "اسنپ · نیمه‌ضروری", 85_000, Hue::Deep),
    (ic!("cart_fill"), "خوراک", "کافه · غیرضروری", 180_000, Hue::Blue),
    (ic!("tag_fill"), "قبض", "اینترنت · ضروری", 320_000, Hue::Deep),
    (ic!("bag_fill"), "خرید", "پوشاک · غیرضروری", 950_000, Hue::Blue),
];

fn first_txs() -> Vec<Tx> {
    vec![
        Tx { date: "امروز", icon: ic!("cart_fill"), name: "خوراک", sub: "خرید روزانه · ضروری", plus: false, amount: 245_000, hue: Hue::Blue },
        Tx { date: "دیروز", icon: ic!("briefcase_fill"), name: "حقوق", sub: "واریز به حساب ملت", plus: true, amount: 28_000_000, hue: Hue::Gain },
        Tx { date: "۱۸ آذر", icon: ic!("car_fill"), name: "حمل‌ونقل", sub: "تاکسی · نیمه‌ضروری", plus: false, amount: 85_000, hue: Hue::Deep },
        Tx { date: "۱۷ آذر", icon: ic!("bag_fill"), name: "خرید", sub: "پوشاک · غیرضروری", plus: false, amount: 1_200_000, hue: Hue::Blue },
        Tx { date: "۱۵ آذر", icon: ic!("creditcard_fill"), name: "قسط", sub: "قسط ماهانه", plus: false, amount: 3_500_000, hue: Hue::Deep },
        Tx { date: "۱۲ آذر", icon: ic!("house_fill"), name: "اجاره", sub: "اجاره‌ی ماه", plus: false, amount: 6_000_000, hue: Hue::Blue },
    ]
}

const DUES: [(&str, &str, u64); 4] = [("قسط وام مسکن", "سررسید ۲۵ آذر", 3_500_000), ("اجاره‌ی منزل", "سررسید ۱ دی", 6_000_000), ("بیمه‌ی ماشین", "سررسید ۱۰ دی", 1_800_000), ("اشتراک اینترنت", "سررسید ۵ دی", 450_000)];

struct Press {
    action: Option<Action>,
    start: (f32, f32),
    scrolled: bool,
}

/// آنچه پس از کشیدن لایه‌ی رویی باید روی GPU برود.
pub enum Overlay {
    Nothing,
    Full,
    /// مستطیل‌های تغییرکرده بر حسب پیکسل: x, y, پهنا, ارتفاع
    Parts(Vec<(u32, u32, u32, u32)>),
}

/// چیزهایی که نوشته‌ی روی شیشه‌ها از آن‌ها می‌خوانند.
#[derive(Clone, Copy)]
struct Ctx {
    th: Theme,
    page: usize,
    today: u64,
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
    sel: usize,
    page: usize,
    txs: Vec<Tx>,
    tx_scroll: usize,
    added: usize,
    extra: u64,
    hits: Vec<(Rect, Action)>,
    press: Option<Press>,
    toast: bool,
    bg_dirty: bool,
    pub content_dirty: bool,
    content_refresh: bool,
    pub overlay_dirty: bool,
    overlay_full: bool,
    last_frames: [Option<Rect>; ELEMENTS.len()],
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
            sel: CTA,
            page: 0,
            txs: first_txs(),
            tx_scroll: 0,
            added: 0,
            extra: 0,
            hits: Vec::new(),
            press: None,
            toast: false,
            bg_dirty: true,
            content_dirty: true,
            content_refresh: false,
            overlay_dirty: true,
            overlay_full: true,
            last_frames: [None; 5],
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
        self.overlay_full = true;
    }

    fn theme(&self) -> Theme {
        if self.settings.dark {
            DARK
        } else {
            LIGHT
        }
    }
    fn ctx(&self) -> Ctx {
        Ctx { th: self.theme(), page: self.page, today: 245_000 + self.extra }
    }
    fn header_cy(&self) -> f32 {
        self.top + 40.0 + self.settings.header_dy
    }
    /// مبدأ چیدمان محتوا؛ با جابه‌جایی سربرگ تکان نمی‌خورد.
    fn origin(&self) -> f32 {
        self.top - 16.0
    }
    fn nav_y(&self) -> f32 {
        self.height - self.bottom - 16.0 - 63.0
    }
    /// هر عنصر در کدام صفحه‌ها دیده می‌شود.
    fn visible(&self, i: usize) -> bool {
        match i {
            CARD | CTA => self.page == 0,
            _ => true,
        }
    }
    fn element_rect(&self, i: usize) -> (Rect, f32) {
        let (cy, o) = (self.header_cy(), self.origin());
        let b = match i {
            NAV => Rect::new(34.0, self.nav_y(), 322.0, 63.0),
            CTA => Rect::new(24.0, self.nav_y() - 70.0, 342.0, 54.0),
            CHART => Rect::new(76.0, cy - 22.0, 44.0, 44.0),
            SEARCH => Rect::new(128.0, cy - 22.0, 44.0, 44.0),
            _ => Rect::new(16.0, o + 240.0, 358.0, 128.0),
        };
        let g = self.settings.geo[i];
        let (w, h) = ((b.width + g[2]).max(24.0), (b.height + g[3]).max(24.0));
        let rect = Rect::new(b.x + g[0] - (w - b.width) / 2.0, b.y + g[1] - (h - b.height) / 2.0, w, h);
        let r = if i == CARD { self.settings.get("card_radius").min(h / 2.0) } else { h / 2.0 };
        (rect, r)
    }
    fn panel_rect(&self) -> Rect {
        let h = 430.0f32.min(self.height - self.top - self.bottom - 190.0);
        let y = if self.panel_low { self.height - self.bottom - h - 10.0 } else { self.top + 8.0 };
        Rect::new(10.0, y, 370.0, h)
    }
    fn is_glass(&self, i: usize) -> bool {
        if !self.settings.glass[i] || !self.visible(i) {
            return false;
        }
        if !self.panel {
            return true;
        }
        let (a, p) = (self.element_rect(i).0, self.panel_rect());
        a.y + a.height <= p.y || a.y >= p.y + p.height
    }
    /// چند ردیف تراکنش جا دارد؛ مستقل از جای دکمه‌ی ثبت که کاربر جابه‌جا می‌کند.
    fn rows_fit(&self) -> usize {
        let limit = self.nav_y() - 70.0 - 4.0;
        let first = self.origin() + 386.0;
        let room = limit - 90.0 - first;
        if room < 0.0 {
            0
        } else {
            (room / 98.0) as usize + 1
        }
    }

    fn rebuild_scene(&mut self) {
        let mut scene = Scene::new();
        scene.appearance.adapt_to_content = false;
        scene.appearance.dark = self.settings.dark;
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

    /// آن‌چه تغییر کرده را دوباره می‌کشد؛ اگر تصویر محتوا تازه شد `true` برمی‌گرداند.
    pub fn draw(&mut self) -> bool {
        let mut rebuilt = false;
        if self.bg_dirty {
            let (w, h) = (self.content.width(), self.content.height());
            let mut back = Pixmap::new(w, h).unwrap();
            let dark = self.settings.dark;
            bg::draw(&mut Canvas { px: &mut back, ty: &mut self.ty, scale: self.scale, dark }, self.settings.bg, self.height, self.settings.intensity);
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
            self.overlay_full = true;
            rebuilt = true;
        }
        rebuilt
    }

    /// لایه‌ی رویی (خط لبه و نوشته‌ها). فقط جاهایی که عنصری در آن‌ها حرکت کرده دوباره کشیده
    /// و بالا برده می‌شود؛ پیش‌تر هر فریمِ فنر کل صفحه را پاک و دوباره آپلود می‌کرد.
    pub fn draw_overlay(&mut self, force: bool) -> Overlay {
        self.overlay_dirty = false;
        let frames: [Option<Rect>; 5] = std::array::from_fn(|i| self.ids[i].and_then(|id| self.scene.current_frame(id)));
        let ctx = self.ctx();
        let outline = self.settings.get("outline");
        let (card_r, scale, dark) = (self.element_rect(CARD).1, self.scale, ctx.th.dark);
        let mut overlay = std::mem::replace(&mut self.overlay, Pixmap::new(1, 1).unwrap());
        let (pw, ph) = (overlay.width(), overlay.height());
        let result;
        if force || self.overlay_full {
            overlay.fill(tiny_skia::Color::TRANSPARENT);
            let mut c = Canvas { px: &mut overlay, ty: &mut self.ty, scale, dark };
            for (i, f) in frames.iter().enumerate() {
                if let Some(f) = f {
                    element_overlay(&mut c, ctx, i, *f, outline, card_r);
                }
            }
            self.overlay_full = false;
            result = Overlay::Full;
        } else {
            let pad = 3.0;
            let grow = |r: Rect| Rect::new(r.x - pad, r.y - pad, r.width + pad * 2.0, r.height + pad * 2.0);
            let join = |a: Rect, b: Rect| {
                let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
                let (x1, y1) = ((a.x + a.width).max(b.x + b.width), (a.y + a.height).max(b.y + b.height));
                Rect::new(x0, y0, x1 - x0, y1 - y0)
            };
            let touch = |a: Rect, b: Rect| a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
            let mut regions: Vec<Rect> = Vec::new();
            for i in 0..frames.len() {
                if frames[i] == self.last_frames[i] {
                    continue;
                }
                match (self.last_frames[i], frames[i]) {
                    (Some(a), Some(b)) => regions.push(join(grow(a), grow(b))),
                    (Some(a), None) => regions.push(grow(a)),
                    (None, Some(b)) => regions.push(grow(b)),
                    (None, None) => {}
                }
            }
            // مستطیل‌هایی که به هم یا به عنصر دیگری می‌خورند یکی می‌شوند تا چیزی دوبار کشیده نشود.
            loop {
                let mut grew = false;
                for k in 0..regions.len() {
                    for f in frames.iter().flatten() {
                        let b = grow(*f);
                        if touch(regions[k], b) {
                            let j = join(regions[k], b);
                            if j != regions[k] {
                                regions[k] = j;
                                grew = true;
                            }
                        }
                    }
                }
                let mut k = 0;
                while k < regions.len() {
                    let other = ((k + 1)..regions.len()).find(|&j| touch(regions[k], regions[j]));
                    match other {
                        Some(j) => {
                            regions[k] = join(regions[k], regions[j]);
                            regions.remove(j);
                            grew = true;
                        }
                        None => k += 1,
                    }
                }
                if !grew {
                    break;
                }
            }
            let mut parts = Vec::new();
            for r in &regions {
                let x0 = ((r.x * scale).floor().max(0.0) as u32).min(pw);
                let y0 = ((r.y * scale).floor().max(0.0) as u32).min(ph);
                let x1 = (((r.x + r.width) * scale).ceil().max(0.0) as u32).min(pw);
                let y1 = (((r.y + r.height) * scale).ceil().max(0.0) as u32).min(ph);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let data = overlay.data_mut();
                for y in y0..y1 {
                    data[((y * pw + x0) * 4) as usize..((y * pw + x1) * 4) as usize].fill(0);
                }
                let mut c = Canvas { px: &mut overlay, ty: &mut self.ty, scale, dark };
                for (i, f) in frames.iter().enumerate() {
                    if let Some(f) = f {
                        if touch(*r, grow(*f)) {
                            element_overlay(&mut c, ctx, i, *f, outline, card_r);
                        }
                    }
                }
                parts.push((x0, y0, x1 - x0, y1 - y0));
            }
            result = if parts.is_empty() { Overlay::Nothing } else { Overlay::Parts(parts) };
        }
        self.last_frames = frames;
        self.overlay = overlay;
        result
    }

    fn draw_content(&mut self) {
        let mut content = std::mem::replace(&mut self.content, Pixmap::new(1, 1).unwrap());
        content.data_mut().copy_from_slice(self.background.data());
        let ctx = self.ctx();
        let th = ctx.th;
        let (cy, o) = (self.header_cy(), self.origin());
        self.hits.clear();
        let glass: [bool; 5] = std::array::from_fn(|i| self.is_glass(i));
        let shown: [bool; 5] = std::array::from_fn(|i| self.visible(i));
        let rects: [(Rect, f32); 5] = std::array::from_fn(|i| self.element_rect(i));
        let (page, fit, scroll) = (self.page, self.rows_fit(), self.tx_scroll);
        let (bg_name, dark) = (bg::NAMES[self.settings.bg], self.settings.dark);
        let balance = 15_520_000u64.saturating_sub(self.extra);
        let spent = 12_480_000 + self.extra;
        let nav_y = self.nav_y();
        let cta_y = nav_y - 70.0;
        let txs: Vec<Tx> = self.txs.iter().skip(scroll).take(fit).cloned().collect();
        let back = &self.blurred;
        let hue = |h: Hue| match h {
            Hue::Blue => th.blue,
            Hue::Gain => th.gain,
            Hue::Deep => th.deep,
        };
        let mut c = Canvas { px: &mut content, ty: &mut self.ty, scale: self.scale, dark };

        c.text(TITLES[page], 366.0, cy, 22.0, 800, rgb(th.ink), Right);
        c.frost(back, 24.0, cy - 22.0, 44.0, 44.0, 22.0, 0.75);
        c.icon(ic!("paintbrush_fill"), 46.0, cy, 20.0, rgb(th.deep));
        self.hits.push((Rect::new(24.0, cy - 22.0, 44.0, 44.0), Action::Tune));

        match page {
            0 => {
                c.text("تراز ماه", 366.0, o + 110.0, 13.0, 600, rgb(th.muted), Right);
                let n = c.text(&money(balance), 366.0, o + 146.0, 44.0, 800, rgb(th.ink), Right);
                c.text("تومان", 356.0 - n, o + 152.0, 14.0, 500, rgb(th.muted), Right);
                for (right, svg, label, amount, col) in [(366.0, ic!("arrow_down_left"), "درآمد", 28_000_000u64, th.gain), (188.0, ic!("arrow_up_right"), "هزینه", spent, th.blue)] {
                    badge(&mut c, right - 17.0, o + 204.0, 34.0, svg, col);
                    c.text(label, right - 42.0, o + 194.0, 11.0, 500, rgb(th.muted), Right);
                    c.text(&money(amount), right - 42.0, o + 214.0, 15.0, 800, rgb(th.ink), Right);
                }
                self.hits.push((Rect::new(0.0, o + 380.0, W, (cta_y - 4.0 - (o + 380.0)).max(0.0)), Action::List));
                for (i, t) in txs.iter().enumerate() {
                    let y = o + 386.0 + i as f32 * 98.0;
                    c.text(t.date, 366.0, y + 10.0, 13.0, 800, rgb(th.muted), Right);
                    c.frost(back, 16.0, y + 24.0, 358.0, 66.0, 22.0, 0.72);
                    badge(&mut c, 341.0, y + 57.0, 42.0, t.icon, hue(t.hue));
                    c.text(t.name, 310.0, y + 46.0, 15.0, 700, rgb(th.ink), Right);
                    c.text(t.sub, 310.0, y + 69.0, 11.0, 500, rgb(th.muted), Right);
                    let sign = if t.plus { "+" } else { "−" };
                    c.text(&format!("{sign} {}", money(t.amount)), 32.0, y + 57.0, 15.0, 800, rgb(if t.plus { th.gain } else { th.ink }), Left);
                }
            }
            1 => {
                c.text("سررسیدهای پیش رو", 366.0, o + 100.0, 13.0, 700, rgb(th.muted), Right);
                for (i, (name, sub, amount)) in DUES.iter().enumerate() {
                    let y = o + 118.0 + i as f32 * 80.0;
                    c.frost(back, 16.0, y, 358.0, 66.0, 22.0, 0.72);
                    badge(&mut c, 341.0, y + 33.0, 42.0, ic!("calendar"), if i % 2 == 0 { th.deep } else { th.blue });
                    c.text(name, 310.0, y + 22.0, 15.0, 700, rgb(th.ink), Right);
                    c.text(sub, 310.0, y + 45.0, 11.0, 500, rgb(th.muted), Right);
                    c.text(&money(*amount), 32.0, y + 33.0, 15.0, 800, rgb(th.ink), Left);
                }
            }
            _ => {
                for (i, label) in ["حالت تاریک", "پس‌زمینه", "تنظیم لیکوئید گلس"].into_iter().enumerate() {
                    let y = o + 118.0 + i as f32 * 76.0;
                    c.frost(back, 16.0, y, 358.0, 60.0, 22.0, 0.72);
                    c.text(label, 350.0, y + 30.0, 15.0, 700, rgb(th.ink), Right);
                    match i {
                        0 => {
                            c.rect(32.0, y + 15.0, 52.0, 30.0, 15.0, if dark { rgb(th.deep) } else { rgba(th.ink, 0.15) });
                            c.rect(if dark { 35.0 } else { 57.0 }, y + 18.0, 24.0, 24.0, 12.0, rgb(0xffffff));
                            self.hits.push((Rect::new(16.0, y, 358.0, 60.0), Action::Dark));
                        }
                        1 => {
                            c.text(bg_name, 32.0, y + 30.0, 14.0, 800, rgb(th.deep), Left);
                            self.hits.push((Rect::new(16.0, y, 358.0, 60.0), Action::BgNext));
                        }
                        _ => {
                            c.icon(ic!("chevron_left"), 40.0, y + 30.0, 18.0, rgb(th.deep));
                            self.hits.push((Rect::new(16.0, y, 358.0, 60.0), Action::Tune));
                        }
                    }
                }
            }
        }

        // عنصرهای انتخابی: اگر شیشه نیستند، همین‌جا با بلور مات کشیده می‌شوند.
        for i in 0..ELEMENTS.len() {
            if !shown[i] {
                continue;
            }
            let (f, r) = rects[i];
            if !glass[i] {
                if i == CTA {
                    c.shadow(f.x, f.y, f.width, f.height, r, 0.28);
                    c.grad(f.x, f.y, f.width, f.height, r, 0x1066c4, 0x057b86);
                } else {
                    c.frost(back, f.x, f.y, f.width, f.height, r, 0.68);
                }
                element_label(&mut c, ctx, i, f, false);
            }
            if i != CARD {
                self.hits.push((f, Action::Element(i)));
            }
            if i == NAV {
                let cell = (f.width - 12.0) / 3.0;
                for j in 0..3 {
                    self.hits.push((Rect::new(f.x + f.width - 6.0 - cell * (j as f32 + 1.0), f.y, cell, f.height), Action::Page(j)));
                }
            }
        }

        if self.toast && !self.panel {
            let y = if page == 0 { cta_y - 46.0 } else { nav_y - 54.0 };
            c.rect(60.0, y, 270.0, 36.0, 18.0, rgba(th.toast, 0.92));
            c.text("این بخش در نسخه‌ی بعدی فعال می‌شود", 195.0, y + 18.0, 12.0, 600, rgb(0xffffff), Center);
        }
        if self.panel {
            self.draw_panel(&mut content);
        }
        self.content = content;
    }

    fn draw_panel(&mut self, content: &mut Pixmap) {
        let r = self.panel_rect();
        let th = self.theme();
        let (sel, tab, panel_low) = (self.sel, self.tab, self.panel_low);
        let mut c = Canvas { px: content, ty: &mut self.ty, scale: self.scale, dark: th.dark };
        self.hits.push((r, Action::Panel));
        c.shadow(r.x, r.y, r.width, r.height, 28.0, 0.3);
        c.rect(r.x, r.y, r.width, r.height, 28.0, rgba(th.sheet, 0.97));

        // سربرگ: بستن، جابه‌جایی و چهار زبانه
        let hy = r.y + 32.0;
        for (x, svg, action) in [(36.0, ic!("xmark"), Action::Close), (78.0, if panel_low { ic!("tray_arrow_up_fill") } else { ic!("tray_arrow_down_fill") }, Action::Move)] {
            c.rect(x - 18.0, hy - 18.0, 36.0, 36.0, 18.0, th.soft());
            c.icon(svg, x, hy, 17.0, rgb(th.ink));
            self.hits.push((Rect::new(x - 20.0, hy - 20.0, 40.0, 40.0), action));
        }
        c.rect(104.0, hy - 19.0, 262.0, 38.0, 19.0, th.soft());
        let names = ["شیشه", "دکمه‌ها", "چیدمان", "پس‌زمینه"];
        let w = 256.0 / names.len() as f32;
        for (i, name) in names.iter().enumerate() {
            let x = 363.0 - w * (i as f32 + 1.0);
            if i == tab {
                c.rect(x, hy - 16.0, w, 32.0, 16.0, rgb(th.deep));
            }
            c.text(name, x + w / 2.0, hy, 12.0, 700, rgb(if i == tab { th.on_deep } else { th.muted }), Center);
            self.hits.push((Rect::new(x, hy - 20.0, w, 40.0), Action::Tab(i)));
        }

        let top = r.y + 62.0;
        let visible = ((r.height - 70.0) / ROW) as usize;
        match tab {
            0 => {
                let total = PARAMS.len() + 1;
                let scroll = self.scroll.min(total.saturating_sub(visible));
                self.scroll = scroll;
                for (row, i) in (scroll..total).take(visible).enumerate() {
                    let y = top + row as f32 * ROW;
                    if i == PARAMS.len() {
                        c.rect(80.0, y + 8.0, 230.0, 40.0, 20.0, rgba(th.turq, 0.16));
                        c.text("بازگشت به پیش‌فرض", 195.0, y + 28.0, 13.0, 800, rgb(th.deep), Center);
                        self.hits.push((Rect::new(80.0, y + 8.0, 230.0, 40.0), Action::Reset));
                        continue;
                    }
                    let (key, label, min, max, _) = PARAMS[i];
                    let v = self.settings.p[i];
                    let wd = c.text(label, 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                    c.text(key, 354.0 - wd, y + 14.0, 10.0, 500, rgb(th.muted), Right);
                    let shown = if max > 2.0 { format!("{v:.0}") } else { format!("{v:.2}") };
                    c.text(&fa(shown).replace('.', "٫"), 28.0, y + 13.0, 13.0, 800, rgb(th.deep), Left);
                    slider(&mut c, th, y + 36.0, (v - min) / (max - min));
                    self.hits.push((Rect::new(20.0, y + 22.0, 350.0, 30.0), Action::Slider(i)));
                }
                if total > visible {
                    let track = visible as f32 * ROW - 8.0;
                    let h = track * visible as f32 / total as f32;
                    c.rect(13.0, top + (track - h) * scroll as f32 / (total - visible) as f32, 3.0, h, 1.5, rgba(th.ink, 0.25));
                }
            }
            1 => {
                c.text("کدام‌ها لیکوئید گلس باشند؟", 362.0, top + 14.0, 12.0, 600, rgb(th.muted), Right);
                for (i, name) in ELEMENTS.iter().enumerate() {
                    let y = top + 32.0 + i as f32 * 52.0;
                    if y + 48.0 > r.y + r.height {
                        break;
                    }
                    let on = self.settings.glass[i];
                    c.text(name, 362.0, y + 22.0, 14.0, 700, rgb(th.ink), Right);
                    c.rect(28.0, y + 8.0, 52.0, 30.0, 15.0, if on { rgb(th.deep) } else { rgba(th.ink, 0.15) });
                    c.rect(if on { 31.0 } else { 53.0 }, y + 11.0, 24.0, 24.0, 12.0, rgb(0xffffff));
                    self.hits.push((Rect::new(20.0, y, 350.0, 46.0), Action::Toggle(i)));
                }
            }
            2 => {
                // انتخاب عنصر؛ راست‌به‌چپ
                let cw = 54.0;
                for (i, name) in PICK.iter().enumerate() {
                    let x = 366.0 - (cw + 4.0) * (i as f32 + 1.0) + 4.0;
                    let on = i == sel;
                    c.rect(x, top, cw, 32.0, 16.0, if on { rgb(th.deep) } else { th.soft() });
                    c.text(name, x + cw / 2.0, top + 16.0, 12.0, 700, rgb(if on { th.on_deep } else { th.ink }), Center);
                    self.hits.push((Rect::new(x, top - 4.0, cw, 40.0), Action::Pick(i)));
                }
                let y0 = top + 42.0;
                if sel == HEADER {
                    let (min, max, _) = HEADER_DY;
                    let v = self.settings.header_dy;
                    c.text("ارتفاع سربرگ", 362.0, y0 + 13.0, 13.0, 700, rgb(th.ink), Right);
                    c.text(&fa(format!("{v:.0}")), 28.0, y0 + 13.0, 13.0, 800, rgb(th.deep), Left);
                    slider(&mut c, th, y0 + 36.0, (v - min) / (max - min));
                    self.hits.push((Rect::new(20.0, y0 + 22.0, 350.0, 30.0), Action::Header));
                    c.text("منفی یعنی بالاتر؛ ماه و سه دکمه‌ی بالا با هم جابه‌جا می‌شوند", 362.0, y0 + 76.0, 11.0, 500, rgb(th.muted), Right);
                } else {
                    for (k, (_, label, min, max)) in GEO.iter().enumerate() {
                        let y = y0 + k as f32 * ROW;
                        let v = self.settings.geo[sel][k];
                        c.text(label, 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                        c.text(&fa(format!("{v:.0}")), 28.0, y + 13.0, 13.0, 800, rgb(th.deep), Left);
                        slider(&mut c, th, y + 36.0, (v - min) / (max - min));
                        self.hits.push((Rect::new(20.0, y + 22.0, 350.0, 30.0), Action::Geo(k)));
                    }
                }
                let yb = y0 + 4.0 * ROW + 2.0;
                if yb + 40.0 <= r.y + r.height {
                    c.rect(80.0, yb, 230.0, 38.0, 19.0, rgba(th.turq, 0.16));
                    c.text("بازگشت چیدمان به پیش‌فرض", 195.0, yb + 19.0, 13.0, 800, rgb(th.deep), Center);
                    self.hits.push((Rect::new(80.0, yb, 230.0, 38.0), Action::ResetLayout));
                }
            }
            _ => {
                for (i, name) in bg::NAMES.iter().enumerate() {
                    let y = top + i as f32 * 52.0;
                    let on = i == self.settings.bg;
                    c.rect(24.0, y, 342.0, 46.0, 18.0, if on { rgb(th.deep) } else { th.soft() });
                    c.text(name, 346.0, y + 23.0, 15.0, 800, rgb(if on { th.on_deep } else { th.ink }), Right);
                    if on {
                        c.icon(ic!("checkmark_alt"), 50.0, y + 23.0, 18.0, rgb(th.on_deep));
                    }
                    self.hits.push((Rect::new(24.0, y, 342.0, 46.0), Action::Bg(i)));
                }
                let y = top + 4.0 * 52.0 + 2.0;
                c.text("پررنگی پس‌زمینه", 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                slider(&mut c, th, y + 40.0, self.settings.intensity / 2.0);
                self.hits.push((Rect::new(20.0, y + 24.0, 350.0, 32.0), Action::Intensity));
                let y = y + 62.0;
                let on = self.settings.dark;
                c.text("حالت تاریک", 362.0, y + 22.0, 14.0, 700, rgb(th.ink), Right);
                c.rect(28.0, y + 8.0, 52.0, 30.0, 15.0, if on { rgb(th.deep) } else { rgba(th.ink, 0.15) });
                c.rect(if on { 31.0 } else { 53.0 }, y + 11.0, 24.0, 24.0, 12.0, rgb(0xffffff));
                self.hits.push((Rect::new(20.0, y, 350.0, 46.0), Action::Dark));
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
            Action::Geo(k) => {
                let (_, _, min, max) = GEO[k];
                self.settings.geo[self.sel][k] = min + (max - min) * t;
                self.content_dirty = true;
            }
            Action::Header => {
                let (min, max, _) = HEADER_DY;
                self.settings.header_dy = min + (max - min) * t;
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
            Some(a @ (Action::Slider(_) | Action::Geo(_) | Action::Header | Action::Intensity)) => self.slide(a, x),
            Some(Action::Element(_) | Action::Page(_)) => {
                self.scene.pointer_down(Vec2::new(x, y));
                self.overlay_dirty = true;
            }
            _ => {}
        }
    }

    pub fn moved(&mut self, px: f32, py: f32) {
        let (x, y) = (px / self.scale, py / self.scale);
        let Some(press) = self.press.as_mut() else { return };
        if let Some(a @ (Action::Slider(_) | Action::Geo(_) | Action::Header | Action::Intensity)) = press.action {
            // کشیدن عمودی روی لغزنده هم مقدار را عوض می‌کند؛ پیمایش از روی نام‌هاست.
            self.slide(a, x);
            return;
        }
        let dy = y - press.start.1;
        if self.panel && self.tab == 0 && press.action != Some(Action::List) && dy.abs() > ROW * 0.5 {
            press.start = (x, y);
            press.scrolled = true;
            self.scroll = if dy < 0.0 { self.scroll + 1 } else { self.scroll.saturating_sub(1) };
            self.content_dirty = true;
        } else if press.action == Some(Action::List) && dy.abs() > 49.0 {
            press.start = (x, y);
            press.scrolled = true;
            let max = self.txs.len().saturating_sub(self.rows_fit().max(1));
            let next = if dy < 0.0 { (self.tx_scroll + 1).min(max) } else { self.tx_scroll.saturating_sub(1) };
            if next != self.tx_scroll {
                self.tx_scroll = next;
                self.redraw_content_only();
            }
        } else if (x - press.start.0).abs() > 12.0 || dy.abs() > 12.0 {
            press.scrolled = true;
        }
    }

    pub fn up(&mut self, px: f32, py: f32) {
        self.scene.pointer_up();
        let Some(press) = self.press.take() else { return };
        self.overlay_dirty = true;
        let released = self.hit(px / self.scale, py / self.scale);
        let save = matches!(press.action, Some(Action::Slider(_) | Action::Geo(_) | Action::Header | Action::Intensity | Action::Toggle(_) | Action::Bg(_) | Action::Reset | Action::ResetLayout | Action::Dark | Action::BgNext));
        if !press.scrolled && released == press.action {
            let had_toast = self.toast;
            self.toast = false;
            let mut redraw_only = false;
            match press.action {
                Some(Action::Tune) => (self.panel, self.scroll) = (true, 0),
                Some(Action::Close) => self.panel = false,
                Some(Action::Move) => self.panel_low = !self.panel_low,
                Some(Action::Tab(i)) => (self.tab, self.scroll) = (i, 0),
                Some(Action::Toggle(i)) => self.settings.glass[i] = !self.settings.glass[i],
                Some(Action::Pick(i)) => self.sel = i,
                Some(Action::Bg(i)) => {
                    self.settings.bg = i;
                    self.bg_dirty = true;
                }
                Some(Action::BgNext) => {
                    self.settings.bg = (self.settings.bg + 1) % bg::NAMES.len();
                    self.bg_dirty = true;
                }
                Some(Action::Dark) => {
                    self.settings.dark = !self.settings.dark;
                    self.bg_dirty = true;
                }
                Some(Action::Reset) => self.settings.p = std::array::from_fn(|i| PARAMS[i].4),
                Some(Action::ResetLayout) => {
                    self.settings.geo = Default::default();
                    self.settings.header_dy = HEADER_DY.2;
                }
                Some(Action::Page(j)) => {
                    self.page = j;
                    self.tx_scroll = 0;
                }
                Some(Action::Element(CTA)) => {
                    // ثبت یک تراکنش نمونه؛ تراز، هزینه، فهرست و خرج امروز با هم عوض می‌شوند.
                    let (icon, name, sub, amount, hue) = NEW_TX[self.added % NEW_TX.len()];
                    self.txs.insert(0, Tx { date: "امروز", icon, name, sub, plus: false, amount, hue });
                    self.extra += amount;
                    self.added += 1;
                    self.tx_scroll = 0;
                    redraw_only = true;
                }
                Some(Action::Element(_)) => self.toast = true,
                _ => {}
            }
            let pressed_element = matches!(press.action, Some(Action::Element(_)));
            let changed = !matches!(press.action, None | Some(Action::Panel) | Some(Action::List));
            // با لمس دکمه، صحنه را از نو نمی‌سازیم تا حرکت فنری آن دیده شود.
            if redraw_only {
                self.redraw_content_only();
            } else if pressed_element {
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
        self.overlay_full = true;
        self.overlay_dirty = true;
    }
}

fn badge(c: &mut Canvas, cx: f32, cy: f32, size: f32, svg: &'static str, hue: u32) {
    c.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.32, rgba(hue, 0.13));
    c.icon(svg, cx, cy, size * 0.52, rgb(hue));
}

fn slider(c: &mut Canvas, th: Theme, y: f32, t: f32) {
    let t = t.clamp(0.0, 1.0);
    let x = 350.0 - 310.0 * t;
    c.rect(40.0, y - 3.0, 310.0, 6.0, 3.0, rgba(th.ink, 0.1));
    c.rect(x, y - 3.0, 350.0 - x, 6.0, 3.0, rgb(th.turq));
    c.shadow(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, 0.3);
    c.rect(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(0xffffff));
    c.border(x - 11.0, y - 11.0, 22.0, 22.0, 11.0, rgb(th.turq));
}

/// خط لبه و نوشته‌ی یک عنصر شیشه‌ای. دکمه‌ی ثبت خط سفید ندارد.
fn element_overlay(c: &mut Canvas, ctx: Ctx, i: usize, f: Rect, outline: f32, card_r: f32) {
    if i != CTA && outline > 0.0 {
        c.border(f.x, f.y, f.width, f.height, if i == CARD { card_r } else { f.height / 2.0 }, rgba(0xffffff, outline));
    }
    element_label(c, ctx, i, f, true);
}

/// نوشته و آیکون هر عنصر؛ روی شیشه یا روی بلور.
fn element_label(c: &mut Canvas, ctx: Ctx, i: usize, f: Rect, glass: bool) {
    let th = ctx.th;
    let (cx, cy) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
    match i {
        NAV => {
            let cell = (f.width - 12.0) / 3.0;
            for (j, (name, svg)) in PAGES.into_iter().zip([ic!("book_fill"), ic!("arrow_right_arrow_left"), ic!("gear_alt")]).enumerate() {
                let x = f.x + f.width - 6.0 - cell * (j as f32 + 0.5);
                let on = j == ctx.page;
                let col = rgb(if on { th.deep } else { th.ink });
                c.icon(svg, x, f.y + f.height * 0.365, 23.0, col);
                c.text(name, x, f.y + f.height * 0.745, 11.0, if on { 800 } else { 600 }, col, Center);
            }
        }
        CTA => {
            let w = c.text("ثبت تراکنش", cx - 11.0, cy, 16.0, 800, rgb(0xffffff), Center);
            c.icon(ic!("plus"), cx + w / 2.0 + 3.0, cy, 17.0, rgb(0xffffff));
        }
        CHART => c.icon(ic!("chart_bar_alt_fill"), cx, cy, 21.0, rgb(th.ink)),
        SEARCH => c.icon(ic!("search"), cx, cy, 21.0, rgb(th.ink)),
        _ => {
            c.text("خرج روزانه", f.x + f.width - 20.0, f.y + 22.0, 13.0, 800, rgb(th.ink), Right);
            c.text(&format!("امروز {}", money(ctx.today)), f.x + 20.0, f.y + 22.0, 12.0, 700, rgb(th.deep), Left);
            let step = (f.width - 41.9) / 29.0;
            let bar = (step * 0.6).max(1.5);
            let base = f.y + f.height - 30.0;
            for day in 1..=30usize {
                let x = f.x + f.width - 24.0 - (day - 1) as f32 * step;
                let (h, col) = match bg::DAILY.get(day - 1) {
                    Some(v) => (8.0 + 46.0 * v, if day == 22 { rgb(th.deep) } else { rgba(th.turq, if glass { 0.8 } else { 0.55 }) }),
                    None => (5.0, if th.dark { rgba(0xffffff, 0.16) } else { rgba(0x0b5c74, 0.14) }),
                };
                c.rect(x, base - h, bar, h, bar / 2.0, col);
                if [1, 8, 15, 22, 30].contains(&day) {
                    c.text(&fa(day), x + bar / 2.0, base + 15.0, 10.0, 600, rgb(th.muted), Center);
                }
            }
        }
    }
}
