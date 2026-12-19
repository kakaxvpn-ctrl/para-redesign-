//! وضعیت برنامه، شیشه‌ها، پنل تنظیم و منطق لمس. مستقل از سیستم‌عامل.
use crate::blob::Blob;
use crate::bg;
use crate::core::{self, fa, money, to_jalali};
use crate::pages::{self, ic, CatDraft, DebtDraft, Doc, Draft, Page, St, Target, Th};
use crate::store::{self, Data, Debt, Tx};
use crate::paint::{blur, rgb, rgba, Align::*, Canvas, Type, W};
use liquid_rust::{Color as Lc, ContainerId, Glass, GlassId, Material, Rect, Scene, Shadow, Shape, Tone, Vec2};
use std::path::PathBuf;
use std::time::Instant;
use tiny_skia::Pixmap;

/// (کلید ذخیره، نام نمایشی، کمینه، بیشینه، پیش‌فرض)
pub const PARAMS: [(&str, &str, f32, f32, f32); 35] = [
    ("refraction", "شکست نور", 0.0, 1.0, 1.0),
    ("depth", "پهنای لبه", 0.0, 60.0, 46.0),
    ("dispersion", "تجزیه‌ی رنگ", 0.0, 1.0, 0.25),
    ("frost", "ماتی", 0.0, 24.0, 1.0),
    ("specular", "برق لبه", 0.0, 1.0, 1.0),
    ("splay", "پخش نور", 0.0, 1.0, 0.4),
    ("rim", "روشنی داخل لبه", 0.0, 1.0, 0.55),
    ("rim_shade", "سایه‌ی زیر لبه", 0.0, 0.5, 0.1),
    ("hairline", "خط داخلی", 0.0, 1.0, 0.32),
    ("edge", "خط بیرونی", 0.0, 1.0, 0.18),
    ("shadow_opacity", "پررنگی سایه", 0.0, 0.6, 0.14),
    ("shadow_blur", "نرمی سایه", 0.0, 50.0, 22.0),
    ("shadow_y", "فاصله‌ی سایه", 0.0, 30.0, 8.0),
    ("tint", "رنگ دکمه‌ی ثبت", 0.0, 1.0, 0.0),
    ("tint_all", "رنگ بقیه‌ی شیشه‌ها", 0.0, 1.0, 0.0),
    ("tint_r", "رنگ: قرمز", 0.0, 1.0, 0.0),
    ("tint_g", "رنگ: سبز", 0.0, 1.0, 0.48),
    ("tint_b", "رنگ: آبی", 0.0, 1.0, 1.0),
    ("roundness", "گردی گوشه‌ها", 0.0, 1.0, 1.0),
    ("smoothing", "نرمی انحنای گوشه", 0.0, 1.0, 0.6),
    ("merge", "چسبیدن شیشه‌ها به هم", 0.0, 40.0, 6.0),
    ("dim", "تیرگی پشت", 0.0, 1.0, 0.0),
    ("lift", "بالا بردن روشنی", 0.0, 0.5, 0.02),
    ("luminance", "روشنایی هدف", 0.0, 1.0, 0.96),
    ("luminance_mix", "شدت روشنایی هدف", 0.0, 1.0, 0.0),
    ("lighten", "سفیدی", 0.0, 1.0, 0.04),
    ("darken", "تیره کردن", 0.0, 1.0, 0.0),
    ("darken_to", "خاکستریِ تیره‌کردن", 0.0, 1.0, 1.0),
    ("dark_mix", "تیرگی شیشه در حالت تیره", 0.0, 1.0, 0.45),
    ("transparency", "لغزنده‌ی کلی شفافیت", 0.0, 1.0, 0.5),
    ("adaptive", "تطبیق با پشت", 0.0, 1.0, 0.0),
    ("increase_contrast", "کنتراست بیشتر", 0.0, 1.0, 0.0),
    ("reduce_transparency", "کاهش شفافیت", 0.0, 1.0, 0.0),
    ("reduce_motion", "کاهش حرکت", 0.0, 1.0, 0.0),
    ("glass_on_glass", "شیشه روی شیشه", 0.0, 1.0, 1.0),
];
/// از این شماره به بعد کلید روشن/خاموش‌اند.
const FIRST_FLAG: usize = 30;


/// همه‌ی مقدارهای Material کتابخانه، یکی‌یکی (نام، کمینه، بیشینه)
pub const RAW: [(&str, f32, f32); 31] = [
    ("شکست نور", 0.0, 1.0), ("پهنای لبه", 0.0, 60.0), ("تجزیه‌ی رنگ", 0.0, 1.0), ("ماتی", 0.0, 24.0), ("پخش نور", 0.0, 1.0),
    ("برق لبه", 0.0, 1.0), ("روشنی داخل لبه", 0.0, 1.0), ("سایه‌ی زیر لبه", 0.0, 0.5), ("خط داخلی", 0.0, 1.0), ("خط بیرونی", 0.0, 1.0),
    ("سایه: فاصله", 0.0, 30.0), ("سایه: نرمی", 0.0, 50.0), ("سایه: پررنگی", 0.0, 0.6),
    ("روشن: بالا بردن", 0.0, 0.5), ("روشن: روشنایی هدف", 0.0, 1.0), ("روشن: شدت هدف", 0.0, 1.0), ("روشن: سفیدی", 0.0, 1.0), ("روشن: خاکستریِ تیره‌کردن", 0.0, 1.0), ("روشن: تیره کردن", 0.0, 1.0),
    ("تیره: بالا بردن", 0.0, 0.5), ("تیره: روشنایی هدف", 0.0, 1.0), ("تیره: شدت هدف", 0.0, 1.0), ("تیره: سفیدی", 0.0, 1.0), ("تیره: خاکستریِ تیره‌کردن", 0.0, 1.0), ("تیره: تیره کردن", 0.0, 1.0),
    ("تطبیق با پشت (۰ یا ۱)", 0.0, 1.0), ("رنگ: قرمز", 0.0, 1.0), ("رنگ: سبز", 0.0, 1.0), ("رنگ: آبی", 0.0, 1.0), ("رنگ: قدرت (۰ یعنی بی‌رنگ)", 0.0, 1.0), ("تیرگی پشت", 0.0, 1.0),
];
pub const RAW_TARGETS: [&str; 6] = ["نوار پایین", "دکمه‌ی ثبت", "تحلیل", "جستجو", "کارت", "عدسی تب"];

fn to_raw(m: &Material) -> [f32; 31] {
    let t = |t: &Tone| [t.lift, t.luminance, t.luminance_mix, t.lighten, t.darken_to, t.darken];
    let c = m.tint.map_or([0.5, 0.5, 0.5, 0.0], |c| [c.r, c.g, c.b, c.a]);
    let mut o = [0.0; 31];
    let head = [m.refraction, m.depth, m.dispersion, m.frost, m.splay, m.specular, m.rim, m.rim_shade, m.hairline, m.edge, m.shadow.offset_y, m.shadow.blur, m.shadow.opacity];
    o[..13].copy_from_slice(&head);
    o[13..19].copy_from_slice(&t(&m.light_tone));
    o[19..25].copy_from_slice(&t(&m.dark_tone));
    o[25] = m.adaptive as u8 as f32;
    o[26..30].copy_from_slice(&c);
    o[30] = m.dim;
    o
}

fn from_raw(r: &[f32; 31]) -> Material {
    let t = |s: &[f32]| Tone { lift: s[0], luminance: s[1], luminance_mix: s[2], lighten: s[3], darken_to: s[4], darken: s[5] };
    Material {
        refraction: r[0], depth: r[1], dispersion: r[2], frost: r[3], splay: r[4], specular: r[5], rim: r[6], rim_shade: r[7], hairline: r[8], edge: r[9],
        shadow: Shadow { offset_y: r[10], blur: r[11], opacity: r[12] },
        light_tone: t(&r[13..19]),
        dark_tone: t(&r[19..25]),
        adaptive: r[25] > 0.5,
        tint: (r[29] > 0.0).then(|| Lc { r: r[26], g: r[27], b: r[28], a: r[29] }),
        dim: r[30],
    }
}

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
    /// مقدارهای خام جدا برای هر شیشه (نوار، ثبت، تحلیل، جستجو، کارت، عدسی)
    pub raw_on: [bool; 6],
    pub raw: [[f32; 31]; 6],
    pub glass: [bool; ELEMENTS.len()],
    pub off: [[f32; 4]; ELEMENTS.len()],
    pub bg: usize,
    pub intensity: f32,
    pub dark: bool,
    /// ۰ فیروزه‌ای و آبی، ۱ نقره‌ای و سفید
    pub palette: usize,
    /// تاری پس‌زمینه (نقطه)
    pub blur: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { p: std::array::from_fn(|i| PARAMS[i].4), raw_on: [false; 6], raw: [[0.0; 31]; 6], glass: [true, true, true, true, false], off: [[0.0; 4]; 5], bg: 5, intensity: 1.0, dark: false, palette: 2, blur: 3.0 }
    }
}

impl Settings {
    fn load(path: &PathBuf) -> Self {
        let mut s = Self::default();
        let mut ver = 0.0;
        for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let Ok(v) = v.parse::<f32>() else { continue };
            if !v.is_finite() {
                continue;
            }
            if k == "ver" {
                ver = v;
            }
            if let Some(rest) = k.strip_prefix("rawon") {
                if let Ok(t) = rest.parse::<usize>() {
                    if t < 6 {
                        s.raw_on[t] = v != 0.0;
                    }
                }
            } else if let Some(rest) = k.strip_prefix("raw") {
                if let Some((t, i)) = rest.split_once('_').and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))) {
                    if t < 6 && i < 31 {
                        s.raw[t][i] = v.clamp(RAW[i].1, RAW[i].2);
                    }
                }
            } else if let Some(i) = PARAMS.iter().position(|p| p.0 == k) {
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
            } else if k == "palette" {
                s.palette = (v as usize).min(3);
            } else if k == "blur" {
                s.blur = v.clamp(0.0, 12.0);
            }
        }
        if ver < 3.0 {
            // بازگشت به پالت و پس‌زمینه‌ی پیش‌فرضِ سیستمی؛ مقدارهای شیشه هم تازه می‌شود.
            s.palette = 2;
            s.bg = 5;
            s.p = std::array::from_fn(|i| PARAMS[i].4);
        }
        if ver < 2.0 {
            // پارامترهای شیشه‌ی نسخه‌های قبل کنار گذاشته می‌شود تا شیشه‌ی خالص جدید دیده شود.
            s.p = std::array::from_fn(|i| PARAMS[i].4);
            s.glass = Self::default().glass;
        }
        s
    }
    fn save(&self, path: &PathBuf) {
        let mut out = format!("ver=3\nbg={}\nintensity={}\ndark={}\npalette={}\nblur={}\n", self.bg, self.intensity, self.dark as u8, self.palette, self.blur);
        for (i, p) in PARAMS.iter().enumerate() {
            out += &format!("{}={}\n", p.0, self.p[i]);
        }
        for t in 0..6 {
            out += &format!("rawon{t}={}\n", self.raw_on[t] as u8);
            for (i, v) in self.raw[t].iter().enumerate() {
                out += &format!("raw{t}_{i}={v}\n");
            }
        }
        for (i, g) in self.glass.iter().enumerate() {
            out += &format!("glass{i}={}\n", *g as u8);
        }
        for (i, v) in self.off.iter().flatten().enumerate() {
            out += &format!("off{i}={v}\n");
        }
        let _ = std::fs::write(path, out);
    }
    /// ماده‌ی هر شیشه؛ اگر مقدارهای جدا روشن باشد، همان‌ها بی‌واسطه به کتابخانه می‌رسد.
    fn material_for(&self, t: usize) -> Material {
        if self.raw_on[t] {
            return from_raw(&self.raw[t]);
        }
        self.base_material(t)
    }
    fn base_material(&self, t: usize) -> Material {
        if t == 5 { self.lens_material() } else { self.material(t == CTA) }
    }
    fn set(&mut self, key: &str, v: f32) {
        if let Some(i) = PARAMS.iter().position(|p| p.0 == key) {
            self.p[i] = v;
        }
    }
    fn get(&self, key: &str) -> f32 {
        self.p[PARAMS.iter().position(|p| p.0 == key).expect("param")]
    }
    /// عدسی تب: همان شیشه‌ی خالص، با کمی سفیدی بی‌رنگ تا روی نوار دیده شود.
    fn lens_material(&self) -> Material {
        let mut m = self.material(false);
        m.tint = Some(if self.dark { Lc { r: 1.0, g: 1.0, b: 1.0, a: 0.2 } } else { Lc { r: 0.35, g: 0.38, b: 0.45, a: 0.16 } });
        m.depth = 18.0;
        m.frost = 0.0;
        m.shadow = Shadow { offset_y: 2.0, blur: 8.0, opacity: 0.1 };
        m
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
        if primary && g("tint") > 0.0 {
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
    RawSlider(usize),
    RawT(usize),
    RawOn,
    Layout(usize),
    Pick(usize),
    ResetLayout,
    Intensity,
    Toggle(usize),
    Bg(usize),
    Theme(usize),
    Reset,
    Panel,
    // ---- برنامه
    Back,
    Soon,
    Blur,
    Palette(usize),
    Go(Page),
    GoTab(Page),
    MonthStep(i32),
    Key(u8),
    Kind(usize),
    Cat(u32),
    NewCat,
    EditCat(u32),
    CatTab(usize),
    CatKind(usize),
    Icon(usize),
    Importance(usize),
    Range(usize),
    Filter(usize),
    Delete,
    EditTx(u32),
    DebtType(usize),
    Count(i32),
    PayDebt(u32),
    PayQuick(usize),
    DelDebt(u32),
    PickDate(bool),
    DateDay(i32),
    DateMonth(i32),
    Field(Target),
    Char(char),
    Space,
    DelChar,
    Digits,
    Sort,
    Remind,
    Fps,
    OpenBudget(u32),
    OpenDeposit(u32),
    DelGoal(u32),
    DelRec(u32),
    NewGoal,
    NewRec,
    LoanEdit(u8),
    LoanToDebt,
    Backup,
    Restore,
    Demo,
    Wipe,
    BlobClose,
}

impl Action {
    fn is_slider(self) -> bool {
        matches!(self, Action::Slider(_) | Action::RawSlider(_) | Action::Layout(_) | Action::Intensity | Action::Blur)
    }
}

struct Press {
    action: Option<Action>,
    start: (f32, f32),
    last: (f32, f32, Instant),
    scrolled: bool,
    in_panel: bool,
    pulling: bool,
}

/// بالاترین ارتفاعی که حباب باز می‌شود (نقطه، به‌علاوه‌ی حاشیه‌ی بالا)
const BLOB_OPEN: f32 = 210.0;

pub struct Ui {
    pub ty: Type,
    pub settings: Settings,
    pub data: Data,
    pub st: St,
    pub scene: Scene,
    pub page: Page,
    stack: Vec<Page>,
    container: Option<ContainerId>,
    raw_t: usize,
    ids: [Option<GlassId>; ELEMENTS.len()],
    /// عدسی شیشه‌ای لغزنده‌ی زیر تب انتخاب‌شده
    lens: Option<GlassId>,
    path: Option<PathBuf>,
    data_path: Option<PathBuf>,
    backup_dir: Option<PathBuf>,
    scale: f32,
    height: f32,
    top: f32,
    bottom: f32,
    background: Pixmap,
    pub content: Pixmap,
    pub overlay: Pixmap,
    panel: bool,
    panel_low: bool,
    tab: usize,
    pscroll: usize,
    picked: usize,
    hits: Vec<(Rect, Action)>,
    panel_hits: Vec<(Rect, Action)>,
    press: Option<Press>,
    toast: Option<String>,
    toast_t: f32,
    fps: f32,
    fps_n: u32,
    fps_t0: Instant,
    fps_last: Instant,
    scroll: f32,
    scroll_max: f32,
    fling: f32,
    anim: f32,
    snapshot: Option<Pixmap>,
    snap_new: bool,
    trans: f32,
    trans_dir: f32,
    blob: Blob,
    last_x: f32,
    bg_dirty: bool,
    content_dirty: bool,
    scene_dirty: bool,
    scene_animate: bool,
    overlay_dirty: bool,
    content_stale: bool,
    overlay_stale: bool,
}

impl Ui {
    pub fn new(path: Option<PathBuf>) -> Self {
        let settings = path.as_ref().map(Settings::load).unwrap_or_default();
        pages::set_palette(settings.palette);
        let data_path = store::data_path(&path);
        let mut data = data_path.as_deref().map(Data::load).unwrap_or_default();
        if data.apply_recs(core::today()) > 0 {
            if let Some(p) = &data_path {
                data.save(p);
            }
        }
        let today = core::today();
        let (jy, jm, _) = to_jalali(today);
        let one = Pixmap::new(1, 1).unwrap();
        let st = St {
            today,
            jy,
            jm,
            range: 0,
            filter: 0,
            draft: Draft::default(),
            debt: DebtDraft::default(),
            pay_id: 0,
            pay_amount: 0,
            cat: CatDraft::default(),
            cat_income: false,
            text: String::new(),
            text_target: Target::Note,
            digits: false,
            query: String::new(),
            date_for_debt: false,
            date_y: jy,
            date_m: jm,
            armed: None,
            fps_on: false,
            amt: pages::AmtCtx::default(),
            loan: [20_000_000, 23, 12],
            rec_mode: false,
        };
        Self {
            ty: Type::new(),
            settings,
            data,
            st,
            scene: Scene::new(),
            page: Page::Book,
            stack: Vec::new(),
            container: None,
            ids: [None; 5],
            raw_t: 0,
            lens: None,
            backup_dir: path.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf())),
            path,
            data_path,
            scale: 1.0,
            height: 844.0,
            top: 0.0,
            bottom: 0.0,
            background: one.clone(),
            content: one.clone(),
            overlay: one,
            panel: false,
            panel_low: false,
            tab: 0,
            pscroll: 0,
            picked: 1,
            hits: Vec::new(),
            panel_hits: Vec::new(),
            press: None,
            toast: None,
            toast_t: 0.0,
            fps: 0.0,
            fps_n: 0,
            fps_t0: Instant::now(),
            fps_last: Instant::now(),
            scroll: 0.0,
            scroll_max: 0.0,
            fling: 0.0,
            anim: 1.0,
            snapshot: None,
            snap_new: false,
            trans: 1.0,
            trans_dir: 1.0,
            blob: Blob::default(),
            last_x: 0.0,
            bg_dirty: true,
            content_dirty: true,
            scene_dirty: true,
            scene_animate: false,
            overlay_dirty: true,
            content_stale: true,
            overlay_stale: true,
        }
    }

    pub fn set_backup_dir(&mut self, dir: Option<PathBuf>) {
        if dir.is_some() {
            self.backup_dir = dir;
        }
    }

    /// برای آزمون: امروز را ثابت می‌کند.
    pub fn set_today(&mut self, today: i32) {
        self.st.today = today;
        (self.st.jy, self.st.jm, _) = to_jalali(today);
        self.invalidate();
    }

    pub fn load_demo(&mut self) {
        self.data.demo(self.st.today);
        self.commit();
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
        self.scene_animate = false;
        self.container = None;
        self.ids = [None; 5];
        self.lens = None;
        self.scene = Scene::new();
    }

    pub fn dirty(&self) -> bool {
        self.bg_dirty || self.content_dirty || self.scene_dirty || self.overlay_dirty
    }

    /// عکس صفحه‌ی قبل را یک بار به GPU می‌دهد.
    pub fn take_snapshot(&mut self) -> Option<Pixmap> {
        self.snap_new.then(|| self.snapshot.clone()).flatten().inspect(|_| self.snap_new = false)
    }
    /// جابه‌جایی (پیکسل) و شفافیت عکس صفحه‌ی قبل؛ `None` یعنی جابه‌جایی تمام شده.
    pub fn transition(&self) -> Option<(f32, f32)> {
        (self.snapshot.is_some() && self.trans < 1.0).then(|| {
            let e = crate::motion::page(self.trans);
            (e * 36.0 * self.trans_dir * self.scale, 1.0 - e)
        })
    }
    pub fn lens_debug(&self) -> Option<(liquid_rust::Rect, bool)> {
        self.lens.map(|id| (self.scene.current_frame(id).unwrap_or_default(), self.scene.glass(id).is_some()))
    }
    pub fn cat_id(&self, name: &str) -> u32 {
        self.data.cats.iter().find(|c| c.name == name).map_or(0, |c| c.id)
    }
    pub fn budget_limit(&self, cat: u32) -> u64 {
        self.data.limit_of(cat)
    }
    pub fn settings_raw_on(&self, t: usize) -> bool {
        self.settings.raw_on[t]
    }
    /// بعد از هر فریم صدا زده می‌شود؛ فقط فریم‌های پیاپی شمرده می‌شوند، نه بیکاری.
    pub fn frame_done(&mut self) {
        if !self.st.fps_on {
            return;
        }
        let now = Instant::now();
        if (now - self.fps_last).as_secs_f32() > 0.25 {
            (self.fps_n, self.fps_t0) = (0, now);
        }
        self.fps_last = now;
        self.fps_n += 1;
        let el = (now - self.fps_t0).as_secs_f32();
        if el >= 0.5 {
            self.fps = self.fps_n as f32 / el;
            (self.fps_n, self.fps_t0) = (0, now);
            self.overlay_dirty = true;
        }
    }
    pub fn overlay_dirty(&self) -> bool {
        self.overlay_dirty
    }

    fn header_cy(&self) -> f32 {
        self.top + 30.0
    }
    fn vp_top(&self) -> f32 {
        self.header_cy() + 36.0
    }
    fn nav_y(&self) -> f32 {
        self.height - self.bottom - 16.0 - 63.0
    }
    fn kb_y(&self) -> f32 {
        self.height - self.bottom - 12.0 - 196.0
    }

    /// نوار بلورِ بی‌رنگ: همان محتوای پشت، تار‌شده، با لایه‌ی کم‌رنگِ کاغذ و لبه‌ی پایین گرد.
    fn frost_bar(px: &mut Pixmap, content: &Pixmap, height: f32, scale: f32, paper: u32, dark: bool) {
        use tiny_skia::Transform;
        let rows = ((height * scale) as u32).min(content.height());
        if rows < 2 {
            return;
        }
        let w = content.width();
        let Some(mut crop) = Pixmap::new(w, rows) else { return };
        let n = (w * rows * 4) as usize;
        crop.data_mut()[..n].copy_from_slice(&content.data()[..n]);
        crate::paint::blur(&mut crop, (14.0 * scale) as usize);
        let r = 26.0 * scale;
        let path = crate::paint::round_path(0.0, -r - 2.0, w as f32, rows as f32 + r + 2.0, r);
        let Some(mut mask) = tiny_skia::Mask::new(px.width(), px.height()) else { return };
        mask.fill_path(&path, tiny_skia::FillRule::Winding, true, Transform::identity());
        px.draw_pixmap(0, 0, crop.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), Some(&mask));
        let mut p = tiny_skia::Paint::default();
        p.set_color(rgba(paper, if dark { 0.55 } else { 0.5 }));
        px.fill_path(&path, &p, tiny_skia::FillRule::Winding, Transform::identity(), Some(&mask));
        let mut line = tiny_skia::Paint::default();
        line.set_color(rgba(if dark { 0xffffff } else { 0x000000 }, 0.14));
        px.stroke_path(&path, &line, &tiny_skia::Stroke { width: scale, ..Default::default() }, Transform::identity(), Some(&mask));
    }

    fn commit(&self) {
        if let Some(p) = &self.data_path {
            self.data.save(p);
        }
    }

    fn save_settings(&self) {
        if let Some(path) = &self.path {
            self.settings.save(path);
        }
    }

    fn say(&mut self, message: impl Into<String>) {
        self.toast = Some(message.into());
        self.toast_t = 2.4;
        self.overlay_dirty = true;
    }

    // ------------------------------------------------------------------ عنصرهای شیشه‌ای

    fn visible(&self, i: usize) -> bool {
        use Page::*;
        match i {
            NAV => self.page.is_tab(),
            CTA => matches!(self.page, Book | Debts | Record | DebtForm | Pay | Cats | CatForm | Text | Goals | Recs | Loan | Amount),
            CARD => {
                let r = self.base_rect(CARD);
                self.page == Book && r.y >= self.vp_top() - 6.0 && r.y + r.height <= self.height
            }
            _ => self.page == Book,
        }
    }

    /// جای پیش‌فرض.
    fn base_rect(&self, i: usize) -> Rect {
        let cy = self.header_cy();
        match i {
            NAV => Rect::new(100.0, self.nav_y(), 266.0, 63.0),
            CTA => {
                let y = match self.page {
                    Page::Book | Page::Debts => self.nav_y(),
                    Page::Text => self.kb_y() - 66.0,
                    _ => self.height - self.bottom - 12.0 - 54.0,
                };
                if matches!(self.page, Page::Book | Page::Debts) {
                    return Rect::new(24.0, y, 63.0, 63.0);
                }
                Rect::new(24.0, y, 342.0, 54.0)
            }
            CHART => Rect::new(76.0, cy - 22.0, 44.0, 44.0),
            SEARCH => Rect::new(128.0, cy - 22.0, 44.0, 44.0),
            _ => Rect::new(16.0, self.vp_top() - self.scroll + if crate::pages::palette() == 3 { 198.0 } else { 276.0 }, 358.0, 128.0),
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

    fn shape_of(&self, i: usize, r: Rect) -> Shape {
        let s = &self.settings;
        let (round, smoothing) = (s.get("roundness"), s.get("smoothing"));
        match (i, round >= 0.999) {
            (CARD, true) => Shape::Rounded(28.0),
            (CARD, false) => Shape::Smooth { radius: 28.0 * round, smoothing },
            (_, true) => Shape::Capsule,
            (_, false) => Shape::Smooth { radius: r.width.min(r.height) / 2.0 * round, smoothing },
        }
    }

    /// صحنه‌ی شیشه را با آن‌چه باید باشد هماهنگ می‌کند؛ عنصرهای تازه از عنصر دیگری مایع‌وار بیرون می‌آیند.
    fn sync_scene(&mut self) {
        let _animate = std::mem::take(&mut self.scene_animate);
        let s = &self.settings;
        let merge = s.get("merge");
        if self.container.is_some() != (merge > 0.0) {
            self.scene = Scene::new();
            self.ids = [None; 5];
            self.lens = None;
            self.container = None;
        }
        let scene = &mut self.scene;
        scene.appearance.dark = s.dark;
        scene.appearance.adapt_to_content = s.get("adaptive") > 0.5;
        scene.appearance.transparency = s.get("transparency");
        scene.appearance.increase_contrast = s.get("increase_contrast") > 0.5;
        scene.appearance.reduce_transparency = s.get("reduce_transparency") > 0.5;
        scene.appearance.reduce_motion = s.get("reduce_motion") > 0.5;
        scene.glass_on_glass = s.get("glass_on_glass") > 0.5;
        if merge > 0.0 {
            match self.container {
                Some(c) => scene.set_container_spacing(c, merge),
                None => self.container = Some(scene.add_container(merge, 0)),
            }
        }
        let want: [Option<Rect>; 5] = std::array::from_fn(|i| (self.visible(i) && self.settings.glass[i]).then(|| self.element_rect(i)));
        let _anchor = (0..5).find(|&i| self.ids[i].is_some() && want[i].is_some()).and_then(|i| self.ids[i]);
        let first = self.ids.iter().all(Option::is_none);
        for i in 0..ELEMENTS.len() {
            let material = self.settings.material_for(i);
            let shape = want[i].map(|r| self.shape_of(i, r));
            match (self.ids[i], want[i], shape) {
                (Some(id), Some(r), Some(shape)) => {
                    self.scene.set_material(id, material);
                    self.scene.set_shape(id, shape);
                    self.scene.place(id, r);
                }
                (Some(id), None, _) => {
                    self.scene.remove(id);
                    self.ids[i] = None;
                }
                (None, Some(r), Some(shape)) => {
                    let mut glass = Glass::new(r).shape(shape).material(material);
                    if i != CARD {
                        glass = glass.interactive();
                    }
                    if let Some(c) = self.container {
                        glass = glass.container(c);
                    }
                    self.ids[i] = Some(self.scene.add(glass));
                }
                _ => {}
            }
        }
        // عدسی تب انتخاب‌شده: تنها شیشه‌ای که حرکت می‌کند، و فقط هنگام عوض شدن تب.
        let lens_rect = (self.ids[NAV].is_some() && self.settings.glass[NAV]).then(|| {
            let f = self.element_rect(NAV);
            let cell = (f.width - 12.0) / 3.0;
            let j = match self.page {
                Page::Debts => 1.0,
                Page::Settings => 2.0,
                _ => 0.0,
            };
            Rect::new(f.x + f.width - 6.0 - cell * (j + 1.0) + 3.0, f.y + 5.0, cell - 6.0, f.height - 10.0)
        });
        match (self.lens, lens_rect) {
            (Some(id), Some(r)) => {
                self.scene.set_material(id, self.settings.material_for(5));
                if _animate {
                    self.scene.set_frame_with(id, r, liquid_rust::Spring::SNAPPY);
                } else {
                    self.scene.place(id, r);
                }
            }
            (Some(id), None) => {
                self.scene.remove(id);
                self.lens = None;
            }
            (None, Some(r)) => {
                self.lens = Some(self.scene.add(Glass::new(r).shape(Shape::Capsule).material(self.settings.material_for(5)).interactive()));
            }
            _ => {}
        }
        if first {
            while self.scene.update(1.0 / 120.0) {}
        }
    }

    // ------------------------------------------------------------------ رسم

    /// آن‌چه تغییر کرده را دوباره می‌سازد.
    pub fn prepare(&mut self) {
        if std::mem::take(&mut self.bg_dirty) {
            let (w, h) = (self.content.width(), self.content.height());
            let mut back = Pixmap::new(w, h).unwrap();
            bg::draw(&mut Canvas { px: &mut back, ty: &mut self.ty, scale: self.scale, dark: self.settings.dark }, self.settings.bg, self.height, self.settings.intensity);
            if self.settings.blur > 0.4 {
                blur(&mut back, (self.settings.blur * self.scale) as usize);
            }
            self.background = back;
            self.content_dirty = true;
        }
        if std::mem::take(&mut self.content_dirty) {
            self.draw_content();
            (self.content_stale, self.overlay_dirty) = (true, true);
        }
        if std::mem::take(&mut self.scene_dirty) {
            self.sync_scene();
            self.overlay_dirty = true;
        }
    }

    pub fn take_stale(&mut self) -> (bool, bool) {
        (std::mem::take(&mut self.content_stale), std::mem::take(&mut self.overlay_stale))
    }

    fn today_index(&self) -> Option<usize> {
        let (a, b) = store::month_span(self.st.jy, self.st.jm);
        (a..b).contains(&self.st.today).then(|| (self.st.today - a) as usize)
    }

    fn draw_content(&mut self) {
        let mut content = std::mem::replace(&mut self.content, Pixmap::new(1, 1).unwrap());
        content.data_mut().copy_from_slice(self.background.data());
        let th = Th::of(self.settings.dark);
        let dark = self.settings.dark;
        let (page, scale, vp_top) = (self.page, self.scale, self.vp_top());
        let plain: Vec<(usize, Rect)> = (0..ELEMENTS.len()).filter(|&i| self.visible(i) && !self.settings.glass[i]).map(|i| (i, self.element_rect(i))).collect();
        let round = self.settings.get("roundness");
        let cta_y = self.element_rect(CTA).y;
        let (kb_y, cy, height, bottom, k) = (self.kb_y(), self.header_cy(), self.height, self.bottom, self.anim);
        let daily = self.data.daily(self.st.jy, self.st.jm);
        let mark = self.today_index();
        let mut hits = Vec::new();
        let mut end = 0.0;
        {
            let mut doc = Doc { c: Canvas { px: &mut content, ty: &mut self.ty, scale, dark }, hits: &mut hits, th, d: &self.data, s: &self.st, oy: 0.0, lo: -1000.0, hi: 5000.0, k, cy, view_h: height, bottom, end: 0.0 };
            if page.scrolls() {
                doc.oy = vp_top - self.scroll;
                doc.lo = vp_top;
                doc.hi = height;
                match page {
                    Page::Book => doc.book(),
                    Page::Debts => doc.debts(),
                    Page::Settings => doc.settings(dark),
                    Page::Insights => doc.insights(),
                    Page::Search => doc.search(),
                    Page::Cats => doc.cats(),
                    Page::PickCat => doc.pick_cat(),
                    Page::Budgets => doc.budgets(),
                    Page::Goals => doc.goals(),
                    Page::Recs => doc.recs(),
                    Page::Loan => doc.loan(),
                    Page::Info(n) => doc.info(n),
                    _ => {}
                }
                end = doc.end;
                // بالای لیست را از پس‌زمینه برمی‌گردانیم تا سربرگ روی محتوای بالارفته نیفتد.
                let rows = (vp_top * scale) as usize * doc.c.px.width() as usize * 4;
                doc.c.px.data_mut()[..rows].copy_from_slice(&self.background.data()[..rows]);
                doc.oy = 0.0;
                doc.lo = -1000.0;
                doc.hi = 5000.0;
                match page {
                    Page::Book => doc.header("دفتر مالی", false),
                    Page::Debts => {
                        doc.header("تعهدات", false);
                        doc.round(98.0, ic!("bell_fill"), Action::Soon);
                    }
                    Page::Settings => doc.header("تنظیمات", false),
                    Page::Insights => doc.header("تحلیل", true),
                    Page::Search => doc.header("جستجو", true),
                    Page::Cats => doc.header("دسته‌بندی‌ها", true),
                    Page::PickCat => doc.header("انتخاب دسته", true),
                    Page::Budgets => doc.header("بودجه‌ی ماهانه", true),
                    Page::Goals => doc.header("اهداف پس‌انداز", true),
                    Page::Recs => doc.header("تکرارشونده‌ها", true),
                    Page::Loan => doc.header("محاسبه‌گر وام", true),
                    Page::Info(n) => doc.header(["راهنما", "امانت‌داری", "درباره‌ی پارا"][n as usize % 3], true),
                    _ => {}
                }
            } else {
                match page {
                    Page::Record => doc.record(cta_y),
                    Page::DebtForm => doc.debt_form(cta_y),
                    Page::Pay => doc.pay(cta_y),
                    Page::Amount => doc.amount_page(cta_y),
                    Page::CatForm => doc.cat_form(),
                    Page::Date => doc.date(),
                    Page::Text => {
                        let title = match doc.s.text_target {
                            Target::Note => "یادداشت",
                            Target::DebtName => "نام",
                            Target::CatName => "نام دسته",
                            Target::Search => "جستجو",
                            Target::GoalName => "نام هدف",
                        };
                        doc.text_page(kb_y, title)
                    }
                    _ => {}
                }
            }
            if page == Page::Book {
                doc.round(46.0, ic!("paintbrush_fill"), Action::Tune);
            }
            // عنصرهایی که شیشه نیستند همین‌جا با کارت ساده کشیده می‌شوند.
            for (i, f) in plain {
                let r = if i == CARD { 28.0 } else { f.width.min(f.height) / 2.0 } * round;
                if i == CTA {
                    doc.c.shadow(f.x, f.y, f.width, f.height, r, 0.28);
                    let (a, b) = [(0x1066c4, 0x057b86), (0x6b7885, 0x3e4954), (0x2f8cff, 0x007aff), (0x0e7a5c, 0x0b5d45)][self.settings.palette];
                    doc.c.grad(f.x, f.y, f.width, f.height, r, a, b);
                } else {
                    doc.c.card(f.x, f.y, f.width, f.height, r, 0.84);
                }
                label(&mut doc.c, i, f, false, page, th, doc.d, doc.s, &daily, mark, k);
            }
        }
        self.scroll_max = (end - (height - vp_top)).max(0.0);
        if self.scroll > self.scroll_max {
            self.scroll = self.scroll_max;
        }
        self.hits = hits;
        self.content = content;
    }

    /// لایه‌ی روی شیشه: نوشته‌ی دکمه‌ها، حباب، پیام کوتاه و پنل تنظیم.
    pub fn draw_overlay(&mut self) {
        let mut overlay = std::mem::replace(&mut self.overlay, Pixmap::new(1, 1).unwrap());
        overlay.fill(tiny_skia::Color::TRANSPARENT);
        let dark = self.settings.dark;
        let th = Th::of(dark);
        let daily = self.data.daily(self.st.jy, self.st.jm);
        let mark = self.today_index();
        let mut c = Canvas { px: &mut overlay, ty: &mut self.ty, scale: self.scale, dark };
        for i in 0..ELEMENTS.len() {
            if let Some(f) = self.ids[i].and_then(|id| self.scene.current_frame(id)) {
                label(&mut c, i, f, true, self.page, th, &self.data, &self.st, &daily, mark, self.anim);
            }
        }
        if self.blob.active() {
            let full = self.top + BLOB_OPEN;
            Self::frost_bar(c.px, &self.content, self.blob.h, self.scale, th.surface, dark);
            let a = ((self.blob.h - full * 0.55) / (full * 0.35)).clamp(0.0, 1.0);
            if a > 0.02 {
                let (a0, b0) = store::month_span(self.st.jy, self.st.jm);
                let (inc, exp) = self.data.totals(a0, b0);
                let white = |al: f32| rgba(th.ink, al * a);
                let y0 = self.top + 24.0;
                c.text(&format!("خلاصه‌ی {}", core::MONTHS[self.st.jm as usize - 1]), 366.0, y0, 14.0, 700, white(0.85), Right);
                let bal = inc as i64 - exp as i64;
                let n = c.text(&format!("{}{}", if bal < 0 { "−" } else { "" }, money(bal.unsigned_abs())), 366.0, y0 + 42.0, 38.0, 800, white(1.0), Right);
                c.text("تومان", 356.0 - n, y0 + 48.0, 13.0, 500, white(0.8), Right);
                let today = mark.map_or(0, |i| daily.get(i).copied().unwrap_or(0));
                for (right, label, v) in [(366.0, "درآمد", inc), (250.0, "هزینه", exp), (134.0, "خرج امروز", today)] {
                    c.text(label, right, y0 + 90.0, 11.0, 500, white(0.75), Right);
                    c.text(&money(v), right, y0 + 110.0, 15.0, 800, white(1.0), Right);
                }
            }
        }
        if self.st.fps_on {
            let (x, y) = (8.0, self.height - 30.0);
            c.rect(x, y, 78.0, 24.0, 12.0, rgba(0x000000, 0.62));
            c.text(&format!("FPS {}", fa(format!("{:.0}", self.fps))), x + 39.0, y + 12.0, 12.0, 800, rgb(0xffffff), Center);
        }
        if let Some(message) = self.toast.clone().filter(|_| !self.panel) {
            let w = (message.chars().count() as f32 * 7.4 + 40.0).clamp(150.0, 330.0);
            let (x, y) = ((W - w) / 2.0, self.height - self.bottom - 200.0);
            c.rect(x, y, w, 36.0, 18.0, rgba(0x0c2436, 0.93));
            c.text(&message, W / 2.0, y + 18.0, 12.0, 600, rgb(0xffffff), Center);
        }
        self.panel_hits.clear();
        if self.panel {
            self.draw_panel(&mut overlay);
        }
        self.overlay = overlay;
        self.overlay_dirty = false;
        self.overlay_stale = true;
    }

    // ------------------------------------------------------------------ لمس

    fn hit(&self, x: f32, y: f32) -> Option<Action> {
        let inside = |r: &Rect| x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height;
        if let Some(h) = self.panel_hits.iter().rev().find(|h| inside(&h.0)) {
            return Some(h.1);
        }
        if self.blob.target > 0.0 && y < self.blob.h {
            return Some(Action::BlobClose);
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
            Action::RawSlider(i) => {
                let (_, min, max) = RAW[i];
                let v = min + (max - min) * t;
                let v = if i == 25 { v.round() } else { v };
                let cell = &mut self.settings.raw[self.raw_t][i];
                if v != *cell {
                    *cell = v;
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
            Action::Blur => {
                self.settings.blur = t * 12.0;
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
        self.last_x = x;
        let action = self.hit(x, y);
        let in_panel = self.panel && { let r = self.panel_rect(); x >= r.x && x <= r.x + r.width && y >= r.y && y <= r.y + r.height };
        self.fling = 0.0;
        self.press = Some(Press { action, start: (x, y), last: (x, y, Instant::now()), scrolled: false, in_panel, pulling: false });
        match action {
            Some(a) if a.is_slider() => self.slide(a, x),
            Some(Action::Element(_)) => {
                self.scene.pointer_down(Vec2::new(x, y));
                self.overlay_dirty = true;
            }
            Some(Action::GoTab(_)) if self.lens.is_some() => {
                if let Some(r) = self.lens.and_then(|id| self.scene.current_frame(id)) {
                    self.scene.pointer_down(Vec2::new(r.x + r.width / 2.0, r.y + r.height / 2.0));
                }
                self.overlay_dirty = true;
            }
            _ => {}
        }
    }

    pub fn moved(&mut self, px: f32, py: f32) {
        let (x, y) = (px / self.scale, py / self.scale);
        let Some(mut press) = self.press.take() else { return };
        let total = y - press.start.1;
        if let Some(a) = press.action.filter(|a| a.is_slider()) {
            self.slide(a, x);
        } else if press.in_panel {
            // پیمایش فهرست پارامترها از روی نام‌هاست.
            if (self.tab == 0 || self.tab == 4) && total.abs() > ROW * 0.5 {
                press.start = (x, y);
                press.scrolled = true;
                self.pscroll = if total < 0.0 { self.pscroll + 1 } else { self.pscroll.saturating_sub(1) };
                self.overlay_dirty = true;
            }
        } else if self.page.scrolls() && !matches!(press.action, Some(Action::Element(_))) {
            if total.abs() > 8.0 {
                press.scrolled = true;
            }
            if self.blob.target > 0.0 {
                if total < -14.0 {
                    self.blob.target = 0.0;
                }
            } else if self.page == Page::Book && self.scroll <= 0.5 && (press.pulling || total > 8.0) {
                // کشیدن حباب مایع از بالا
                press.pulling = true;
                self.blob.held = true;
                let cap = (self.top + BLOB_OPEN) * 1.1;
                self.blob.h = cap * (1.0 - (-(total - 8.0).max(0.0) * 0.9 / cap).exp());
                self.overlay_dirty = true;
            } else if press.scrolled {
                let dt = press.last.2.elapsed().as_secs_f32().max(0.004);
                let dy = y - press.last.1;
                let next = (self.scroll - dy).clamp(0.0, self.scroll_max);
                if next != self.scroll {
                    self.scroll = next;
                    self.content_dirty = true;
                    self.scene_dirty |= self.settings.glass[CARD];
                }
                self.fling = self.fling * 0.5 - dy / dt * 0.5;
                press.last = (x, y, Instant::now());
            }
        } else if (x - press.start.0).abs() > 12.0 || total.abs() > 12.0 {
            press.scrolled = true;
        }
        self.press = Some(press);
    }

    fn navigate(&mut self, page: Page, dir: f32) {
        if self.page == page {
            return;
        }
        self.snapshot = Some(self.content.clone());
        self.snap_new = true;
        (self.trans, self.trans_dir) = (0.0, dir);
        self.page = page;
        (self.scroll, self.fling) = (0.0, 0.0);
        if page != Page::Book {
            self.blob.target = 0.0;
        }
        (self.content_dirty, self.scene_dirty, self.scene_animate) = (true, true, true);
    }
    fn go(&mut self, page: Page) {
        self.stack.push(self.page);
        self.navigate(page, 1.0);
    }
    fn go_tab(&mut self, page: Page) {
        self.stack.clear();
        self.navigate(page, 1.0);
    }
    fn back(&mut self) {
        let page = self.stack.pop().unwrap_or(Page::Book);
        self.navigate(page, -1.0);
    }

    fn set_dark(&mut self, dark: bool) {
        if self.settings.dark != dark {
            self.settings.dark = dark;
            self.invalidate();
        }
    }

    fn set_palette(&mut self, palette: usize) {
        if self.settings.palette != palette {
            self.settings.palette = palette.min(3);
            pages::set_palette(self.settings.palette);
            let tint = [[0.0, 0.28, 0.55], [0.2, 0.25, 0.31], [0.0, 0.48, 1.0], [0.04, 0.37, 0.27]][self.settings.palette];
            for (k, v) in ["tint_r", "tint_g", "tint_b"].into_iter().zip(tint) {
                self.settings.set(k, v);
            }
            self.invalidate();
        }
    }

    /// حرکت‌ها؛ `true` یعنی هنوز فریم تازه می‌خواهیم.
    pub fn tick(&mut self, dt: f32) -> bool {
        let mut busy = false;
        self.anim = 1.0;
        if self.trans < 1.0 {
            self.trans = (self.trans + dt / 0.32).min(1.0);
            if self.trans >= 1.0 {
                self.snapshot = None;
            }
            busy = true;
        }
        if self.fling.abs() > 25.0 && self.press.is_none() {
            let next = (self.scroll + self.fling * dt).clamp(0.0, self.scroll_max);
            self.fling *= 0.94f32.powf(dt * 60.0);
            if next == self.scroll {
                self.fling = 0.0;
            } else {
                self.scroll = next;
                self.content_dirty = true;
                self.scene_dirty |= self.settings.glass[CARD];
                busy = true;
            }
        }
        if self.blob.active() {
            busy |= self.blob.step(dt);
            self.overlay_dirty = true;
        }
        if self.toast_t > 0.0 {
            self.toast_t -= dt;
            if self.toast_t <= 0.0 {
                self.toast = None;
                self.overlay_dirty = true;
            }
            busy = true;
        }
        busy
    }

    pub fn up(&mut self, px: f32, py: f32) {
        self.scene.pointer_up();
        let Some(press) = self.press.take() else { return };
        let (x, y) = (px / self.scale, py / self.scale);
        self.last_x = x;
        if press.pulling {
            self.blob.held = false;
            self.blob.target = if self.blob.h > (self.top + BLOB_OPEN) * 0.35 { self.top + BLOB_OPEN } else { 0.0 };
            self.blob.vel = 0.0;
            self.overlay_dirty = true;
            return;
        }
        if matches!(press.action, Some(Action::Element(_))) {
            self.overlay_dirty = true;
        }
        if let Some(a) = press.action.filter(|a| a.is_slider()) {
            match a {
                Action::Intensity | Action::Blur => self.bg_dirty = true,
                Action::Layout(_) if !self.settings.glass[self.picked] || self.page == Page::Record => self.content_dirty = true,
                Action::Slider(i) if PARAMS[i].0 == "roundness" && self.settings.glass.contains(&false) => self.content_dirty = true,
                _ => {}
            }
            self.save_settings();
            return;
        }
        if press.scrolled {
            if self.fling.abs() < 120.0 {
                self.fling = 0.0;
            }
            return;
        }
        if self.hit(x, y) != press.action {
            return;
        }
        let armed = self.st.armed.take();
        if armed.is_some() {
            self.content_dirty = true;
        }
        if self.toast.take().is_some() {
            self.overlay_dirty = true;
        }
        let Some(action) = press.action else { return };
        self.dispatch(action, armed == Some(action));
    }

    fn arm(&mut self, action: Action, message: &str) {
        self.st.armed = Some(action);
        self.content_dirty = true;
        self.say(message);
    }

    fn amount_mut(&mut self) -> &mut u64 {
        match self.page {
            Page::DebtForm => &mut self.st.debt.amount,
            Page::Pay | Page::Amount => &mut self.st.pay_amount,
            _ => &mut self.st.draft.amount,
        }
    }

    fn open_record(&mut self, id: Option<u32>) {
        self.st.rec_mode = false;
        let s = &self.st;
        self.st.draft = match id.and_then(|i| self.data.txs.iter().find(|t| t.id == i)) {
            Some(t) => Draft { id: Some(t.id), income: t.income, amount: t.amount, cat: t.cat, imp: t.imp, day: t.day, note: t.note.clone() },
            None => Draft { id: None, income: false, amount: 0, cat: self.data.default_cat(false), imp: 2, day: s.today, note: String::new() },
        };
        self.go(Page::Record);
    }

    fn dispatch(&mut self, action: Action, armed: bool) {
        match action {
            Action::Element(NAV) => {
                let f = self.element_rect(NAV);
                let x = self.last_x;
                let cell = ((f.x + f.width - x) / (f.width / 3.0)) as usize;
                self.go_tab([Page::Book, Page::Debts, Page::Settings][cell.min(2)]);
            }
            Action::Element(CHART) => self.go(Page::Insights),
            Action::Element(SEARCH) => self.go(Page::Search),
            Action::Element(CTA) => self.cta(),
            Action::Element(_) => {}
            Action::Soon => self.say("این بخش هنوز ساخته نشده است"),
            Action::Back => self.back(),
            Action::Go(p) => self.go(p),
            Action::GoTab(p) => self.go_tab(p),
            Action::BlobClose => {
                self.blob.target = 0.0;
                self.overlay_dirty = true;
            }
            Action::MonthStep(d) => {
                let m = self.st.jm - 1 + d;
                self.st.jy += m.div_euclid(12);
                self.st.jm = m.rem_euclid(12) + 1;
                (self.scroll, self.content_dirty, self.scene_dirty) = (0.0, true, true);
            }
            Action::Tune => {
                (self.panel, self.pscroll) = (true, 0);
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
                (self.tab, self.pscroll) = (i, 0);
                self.overlay_dirty = true;
            }
            Action::Pick(i) => {
                self.picked = i;
                self.overlay_dirty = true;
            }
            Action::Toggle(i) => {
                self.settings.glass[i] = !self.settings.glass[i];
                (self.content_dirty, self.scene_dirty) = (true, true);
                self.save_settings();
            }
            Action::Bg(i) => {
                self.settings.bg = i;
                self.bg_dirty = true;
                self.save_settings();
            }
            Action::Theme(i) => {
                self.set_dark(i == 1);
                self.save_settings();
            }
            Action::Palette(i) => {
                self.set_palette(i);
                self.save_settings();
            }
            Action::Reset => {
                self.settings.p = std::array::from_fn(|i| PARAMS[i].4);
                self.settings.raw_on = [false; 6];
                self.settings.palette = 2;
                pages::set_palette(2);
                (self.content_dirty, self.scene_dirty) = (true, true);
                self.save_settings();
            }
            Action::ResetLayout => {
                self.settings.off = [[0.0; 4]; 5];
                (self.content_dirty, self.scene_dirty) = (true, true);
                self.save_settings();
            }
            Action::Key(k) => {
                let n = *self.amount_mut();
                *self.amount_mut() = match k {
                    11 => n / 10,
                    10 if n < 100_000_000 => n * 1000,
                    d if d < 10 && n < 10_000_000_000 => n * 10 + u64::from(d),
                    _ => n,
                };
                self.content_dirty = true;
            }
            Action::Kind(i) => {
                self.st.draft.income = i == 1;
                self.st.draft.cat = self.data.default_cat(i == 1);
                self.content_dirty = true;
            }
            Action::Cat(id) => {
                self.st.draft.cat = id;
                if self.page == Page::PickCat {
                    self.back();
                }
                self.content_dirty = true;
            }
            Action::Importance(i) => (self.st.draft.imp, self.content_dirty) = (i as u8, true),
            Action::Range(i) => (self.st.range, self.content_dirty) = (i, true),
            Action::Filter(i) => (self.st.filter, self.content_dirty) = (i, true),
            Action::EditTx(id) => self.open_record(Some(id)),
            Action::PickDate(debt) => {
                let day = if debt { self.st.debt.due } else { self.st.draft.day };
                let (y, m, _) = to_jalali(day);
                (self.st.date_for_debt, self.st.date_y, self.st.date_m) = (debt, y, m);
                self.go(Page::Date);
            }
            Action::DateMonth(d) => {
                let m = self.st.date_m - 1 + d;
                self.st.date_y += m.div_euclid(12);
                self.st.date_m = m.rem_euclid(12) + 1;
                self.content_dirty = true;
            }
            Action::DateDay(day) => {
                if self.st.date_for_debt {
                    self.st.debt.due = day;
                } else {
                    self.st.draft.day = day;
                }
                self.back();
            }
            Action::Field(t) => {
                self.st.text = match t {
                    Target::Note => self.st.draft.note.clone(),
                    Target::DebtName => self.st.debt.name.clone(),
                    Target::CatName => self.st.cat.name.clone(),
                    Target::Search => self.st.query.clone(),
                    Target::GoalName => String::new(),
                };
                (self.st.text_target, self.st.digits) = (t, false);
                self.go(Page::Text);
            }
            Action::Char(c) => {
                if self.st.text.chars().count() < 40 {
                    self.st.text.push(c);
                    self.content_dirty = true;
                }
            }
            Action::Space => {
                if !self.st.text.is_empty() && !self.st.text.ends_with(' ') {
                    self.st.text.push(' ');
                    self.content_dirty = true;
                }
            }
            Action::DelChar => {
                self.st.text.pop();
                self.content_dirty = true;
            }
            Action::Digits => (self.st.digits, self.content_dirty) = (!self.st.digits, true),
            Action::DebtType(i) => (self.st.debt.owed_to_me, self.content_dirty) = (i == 1, true),
            Action::Count(d) => {
                self.st.debt.count = (self.st.debt.count as i32 + d).clamp(1, 24) as u32;
                self.content_dirty = true;
            }
            Action::PayDebt(id) => {
                if let Some(d) = self.data.debts.iter().find(|d| d.id == id) {
                    self.st.pay_amount = if d.installment > 0 { d.installment.min(d.left()) } else { d.left() };
                    self.st.pay_id = id;
                    self.go(Page::Pay);
                }
            }
            Action::PayQuick(code) => {
                if let Some(d) = self.data.debts.iter().find(|d| d.id == self.st.pay_id) {
                    self.st.pay_amount = if code == 1 { d.installment.min(d.left()) } else { d.left() };
                    self.content_dirty = true;
                }
            }
            Action::DelDebt(id) => {
                if armed {
                    self.data.delete_debt(id);
                    self.commit();
                    self.content_dirty = true;
                } else {
                    self.arm(action, "برای حذف دوباره بزنید");
                }
            }
            Action::Delete => {
                if !armed {
                    self.arm(action, "برای حذف دوباره بزنید");
                } else if self.page == Page::Record {
                    if let Some(id) = self.st.draft.id {
                        self.data.delete_tx(id);
                    }
                    self.commit();
                    self.back();
                    self.say("حذف شد");
                } else if let Some(id) = self.st.cat.id {
                    self.data.delete_cat(id);
                    self.commit();
                    self.back();
                    self.say("دسته حذف شد");
                }
            }
            Action::CatTab(i) => (self.st.cat_income, self.content_dirty) = (i == 1, true),
            Action::CatKind(i) => (self.st.cat.income, self.content_dirty) = (i == 1, true),
            Action::Icon(i) => (self.st.cat.icon, self.content_dirty) = (i, true),
            Action::NewCat => {
                self.st.cat = CatDraft { id: None, name: String::new(), icon: 8, income: if self.page == Page::PickCat { self.st.draft.income } else { self.st.cat_income } };
                self.go(Page::CatForm);
            }
            Action::EditCat(id) => {
                if let Some(c) = self.data.cat(id) {
                    self.st.cat = CatDraft { id: Some(id), name: c.name.clone(), icon: c.icon, income: c.income };
                    self.go(Page::CatForm);
                }
            }
            Action::Sort => {
                self.data.sort ^= 1;
                self.commit();
                self.content_dirty = true;
            }
            Action::Remind => {
                self.data.remind = !self.data.remind;
                self.commit();
                self.content_dirty = true;
            }
            Action::Backup => {
                let ok = self.backup_dir.as_ref().is_some_and(|d| std::fs::write(d.join("para-backup.csv"), self.data.to_csv()).is_ok());
                self.say(if ok { "پشتیبان در پوشه‌ی برنامه ذخیره شد" } else { "ذخیره‌ی پشتیبان ممکن نشد" });
            }
            Action::Restore => {
                let text = self.backup_dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("para-backup.csv")).ok());
                match text.map(|t| self.data.restore_csv(&t)) {
                    Some(n) if n > 0 => {
                        self.commit();
                        self.content_dirty = true;
                        self.say(format!("{} مورد بازیابی شد", fa(n)));
                    }
                    _ => self.say("فایل پشتیبانی پیدا نشد"),
                }
            }
            Action::Demo => {
                if self.data.txs.is_empty() && self.data.debts.is_empty() {
                    self.load_demo();
                    self.content_dirty = true;
                    self.say("داده‌ی نمونه اضافه شد");
                } else {
                    self.say("فقط وقتی دفتر خالی است");
                }
            }
            Action::Wipe => {
                if armed {
                    self.data = Data::default();
                    self.commit();
                    self.say("همه‌چیز پاک شد");
                    self.content_dirty = true;
                } else {
                    self.arm(action, "برای پاک کردن دوباره بزنید");
                }
            }
            Action::Slider(_) | Action::RawSlider(_) | Action::Layout(_) | Action::Intensity | Action::Blur | Action::Panel => {}
            Action::OpenBudget(cat) => {
                let name = self.data.cat_name(cat).to_string();
                self.st.amt = pages::AmtCtx { kind: 0, id: cat, title: "سقف ماهانه".into(), sub: name };
                self.st.pay_amount = self.data.limit_of(cat);
                self.go(Page::Amount);
            }
            Action::OpenDeposit(id) => {
                let Some(g) = self.data.goals.iter().find(|g| g.id == id) else { return };
                self.st.amt = pages::AmtCtx { kind: 1, id, title: "واریز به هدف".into(), sub: g.name.clone() };
                self.st.pay_amount = 0;
                self.go(Page::Amount);
            }
            Action::DelGoal(id) => {
                if armed {
                    self.data.delete_goal(id);
                    self.st.armed = None;
                    self.commit();
                    self.content_dirty = true;
                } else {
                    self.arm(action, "برای حذف هدف دوباره بزنید");
                }
            }
            Action::DelRec(id) => {
                if armed {
                    self.data.delete_rec(id);
                    self.st.armed = None;
                    self.commit();
                    self.content_dirty = true;
                } else {
                    self.arm(action, "برای حذف تکرار دوباره بزنید");
                }
            }
            Action::NewGoal => dispatch_field(self, Target::GoalName),
            Action::NewRec => {
                self.open_record(None);
                self.st.rec_mode = true;
            }
            Action::LoanEdit(i) => {
                let titles = ["مبلغ وام (تومان)", "سود سالانه (درصد)", "مدت بازپرداخت (ماه)"];
                self.st.amt = pages::AmtCtx { kind: 3 + i, id: 0, title: titles[usize::from(i)].into(), sub: String::new() };
                self.st.pay_amount = self.st.loan[usize::from(i)];
                self.go(Page::Amount);
            }
            Action::LoanToDebt => {
                let [amount, rate, months] = self.st.loan;
                let m = core::loan_installment(amount, rate as f64, months as u32);
                self.st.debt = DebtDraft { owed_to_me: false, name: "وام".into(), amount: m * months, due: self.st.today + 30, count: months as u32 };
                self.go(Page::DebtForm);
            }
            Action::Fps => {
                self.st.fps_on = !self.st.fps_on;
                (self.fps, self.fps_n) = (0.0, 0);
                (self.content_dirty, self.overlay_dirty) = (true, true);
            }
            Action::RawT(t) => (self.raw_t, self.pscroll, self.overlay_dirty) = (t, 0, true),
            Action::RawOn => {
                let t = self.raw_t;
                if !self.settings.raw_on[t] {
                    self.settings.raw[t] = to_raw(&self.settings.base_material(t));
                }
                self.settings.raw_on[t] = !self.settings.raw_on[t];
                (self.scene_dirty, self.overlay_dirty) = (true, true);
                self.save_settings();
            }
        }
    }

    /// دکمه‌ی اصلی هر صفحه
    fn cta(&mut self) {
        let today = self.st.today;
        match self.page {
            Page::Book => self.open_record(None),
            Page::Debts => {
                self.st.debt = DebtDraft { owed_to_me: false, name: String::new(), amount: 0, due: today + 30, count: 1 };
                self.go(Page::DebtForm);
            }
            Page::Record => {
                let d = self.st.draft.clone();
                if d.amount == 0 {
                    return self.say("مبلغ را وارد کنید");
                }
                if self.st.rec_mode {
                    self.data.add_rec(d.income, d.amount, d.cat, d.imp, &d.note, d.day);
                    let made = self.data.apply_recs(today);
                    self.commit();
                    self.st.rec_mode = false;
                    self.stack.clear();
                    self.stack.push(Page::Settings);
                    self.navigate(Page::Recs, -1.0);
                    return self.say(if made > 0 { format!("تکرار ساخته شد و {} تراکنش ثبت شد", fa(made)) } else { "تکرار ساخته شد".to_string() });
                }
                let tx = Tx { id: d.id.unwrap_or(0), income: d.income, amount: d.amount, cat: d.cat, imp: d.imp, day: d.day, note: d.note };
                self.data.upsert_tx(tx);
                self.commit();
                let (y, m, _) = to_jalali(d.day);
                (self.st.jy, self.st.jm) = (y, m);
                self.stack.clear();
                self.navigate(Page::Book, -1.0);
                self.say(if d.id.is_some() { "تغییرات ذخیره شد" } else { "تراکنش ثبت شد" });
            }
            Page::DebtForm => {
                let d = self.st.debt.clone();
                if d.name.trim().is_empty() {
                    return self.say("نام را وارد کنید");
                }
                if d.amount == 0 {
                    return self.say("مبلغ را وارد کنید");
                }
                let installment = if d.count > 1 { d.amount.div_ceil(u64::from(d.count)) } else { 0 };
                self.data.add_debt(Debt { id: 0, name: d.name, owed_to_me: d.owed_to_me, total: d.amount, paid: 0, due: d.due, installment });
                self.commit();
                self.st.filter = 0;
                self.stack.clear();
                self.navigate(Page::Debts, -1.0);
                self.say("تعهد ثبت شد");
            }
            Page::Pay => {
                let paid = self.data.pay(self.st.pay_id, self.st.pay_amount, today);
                if paid == 0 {
                    return self.say("مبلغ را وارد کنید");
                }
                self.commit();
                self.back();
                self.say(format!("{} تومان ثبت شد", money(paid)));
            }
            Page::Goals => self.dispatch(Action::NewGoal, false),
            Page::Recs => self.dispatch(Action::NewRec, false),
            Page::Loan => self.dispatch(Action::LoanToDebt, false),
            Page::Amount => {
                let (a, ctx) = (self.st.pay_amount, self.st.amt.clone());
                match ctx.kind {
                    0 => {
                        self.data.set_budget(ctx.id, a);
                        self.say(if a == 0 { "سقف برداشته شد" } else { "سقف ذخیره شد" });
                    }
                    1 => {
                        let add = self.data.deposit(ctx.id, a);
                        if add == 0 {
                            return self.say("مبلغ را وارد کنید");
                        }
                        self.say(format!("{} تومان واریز شد", money(add)));
                    }
                    2 => {
                        if a == 0 {
                            return self.say("مبلغ را وارد کنید");
                        }
                        self.data.add_goal(&ctx.sub, a);
                        self.say("هدف ساخته شد");
                    }
                    k => {
                        if a == 0 || (k == 5 && a > 600) || (k == 4 && a > 200) {
                            return self.say(if a == 0 { "مقدار را وارد کنید" } else { "مقدار خارج از محدوده است" });
                        }
                        self.st.loan[usize::from(k) - 3] = a;
                    }
                }
                self.commit();
                self.back();
            }
            Page::Cats => self.dispatch(Action::NewCat, false),
            Page::CatForm => {
                let c = self.st.cat.clone();
                if c.name.trim().is_empty() {
                    return self.say("نام دسته را وارد کنید");
                }
                match c.id {
                    Some(id) => {
                        if let Some(x) = self.data.cats.iter_mut().find(|x| x.id == id) {
                            (x.name, x.icon) = (c.name, c.icon);
                        }
                    }
                    None => {
                        let id = self.data.add_cat(&c.name, c.icon, c.income);
                        if self.stack.last() == Some(&Page::PickCat) || self.stack.contains(&Page::Record) {
                            self.st.draft.cat = id;
                        }
                    }
                }
                self.commit();
                self.back();
            }
            Page::Text => {
                let t = std::mem::take(&mut self.st.text);
                let t = t.trim().to_string();
                match self.st.text_target {
                    Target::Note => self.st.draft.note = t,
                    Target::DebtName => self.st.debt.name = t,
                    Target::CatName => self.st.cat.name = t,
                    Target::Search => self.st.query = t,
                    Target::GoalName => {
                        if t.is_empty() {
                            return self.say("نام هدف را وارد کنید");
                        }
                        self.st.amt = pages::AmtCtx { kind: 2, id: 0, title: "مبلغ هدف".into(), sub: t };
                        self.st.pay_amount = 0;
                        self.back();
                        return self.go(Page::Amount);
                    }
                }
                self.back();
            }
            _ => {}
        }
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
        for (i, name) in ["شیشه", "دکمه‌ها", "چیدمان", "پس‌زمینه", "خام"].iter().enumerate() {
            let w = 256.0 / 5.0;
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
                self.pscroll = self.pscroll.min(total.saturating_sub(visible));
                for (row, i) in (self.pscroll..total).take(visible).enumerate() {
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
                    c.rect(13.0, top + (track - h) * self.pscroll as f32 / (total - visible) as f32, 3.0, h, 1.5, rgba(th.ink, 0.25));
                }
            }
            4 => {
                for t in 0..6 {
                    let rect = Rect::new(256.0 - (t % 3) as f32 * 116.0, top + (t / 3) as f32 * 38.0, 110.0, 32.0);
                    button(&mut c, &mut hits, rect, RAW_TARGETS[t], t == self.raw_t, th, Action::RawT(t));
                }
                let on = self.settings.raw_on[self.raw_t];
                let y0 = top + 82.0;
                button(&mut c, &mut hits, Rect::new(30.0, y0, 330.0, 34.0), if on { "مقدارهای جدا روشن است؛ برای خاموش کردن بزنید" } else { "روشن کردن مقدارهای جدا برای این شیشه" }, on, th, Action::RawOn);
                if on {
                    let area = r.y + r.height - (y0 + 44.0);
                    let visible = (area / ROW) as usize;
                    let total = RAW.len();
                    self.pscroll = self.pscroll.min(total.saturating_sub(visible));
                    for (row, i) in (self.pscroll..total).take(visible).enumerate() {
                        let y = y0 + 44.0 + row as f32 * ROW;
                        let (name, min, max) = RAW[i];
                        let v = self.settings.raw[self.raw_t][i];
                        c.text(name, 362.0, y + 13.0, 13.0, 700, rgb(th.ink), Right);
                        let shown = fa(if max > 2.0 { format!("{v:.0}") } else { format!("{v:.2}") }).replace('.', "٫");
                        c.text(&shown, 28.0, y + 13.0, 13.0, 800, rgb(th.deep), Left);
                        slider(&mut c, y + 36.0, (v - min) / (max - min), th);
                        hits.push((Rect::new(20.0, y + 22.0, 350.0, 30.0), Action::RawSlider(i)));
                    }
                } else {
                    c.text("با روشن کردن، همه‌ی ۳۱ مقدار این شیشه جدا و مستقیم قابل تغییر است.", 195.0, y0 + 80.0, 12.0, 600, rgb(th.muted), Center);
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
                    let rect = Rect::new(246.0 - (i % 3) as f32 * 118.0, top + (i / 3) as f32 * 40.0, 112.0, 34.0);
                    button(&mut c, &mut hits, rect, name, i == self.settings.bg, th, Action::Bg(i));
                }
                let y = top + 130.0;
                c.text("حالت", 362.0, y + 16.0, 13.0, 700, rgb(th.ink), Right);
                for (i, name) in ["روشن", "تیره"].iter().enumerate() {
                    button(&mut c, &mut hits, Rect::new(150.0 - i as f32 * 126.0, y, 120.0, 32.0), name, (i == 1) == dark, th, Action::Theme(i));
                }
                let y = y + 42.0;
                c.text("رنگ", 362.0, y + 16.0, 13.0, 700, rgb(th.ink), Right);
                for (i, name) in ["دفتر", "سیستمی", "فیروزه‌ای", "نقره‌ای"].iter().enumerate() {
                    let i = [3, 2, 0, 1][i];
                    button(&mut c, &mut hits, Rect::new(282.0 - [2, 3, 1, 0][i] as f32 * 88.0, y, 80.0, 32.0), name, i == self.settings.palette, th, Action::Palette(i));
                }
                let y = y + 44.0;
                c.text("پررنگی پس‌زمینه", 362.0, y + 10.0, 13.0, 700, rgb(th.ink), Right);
                slider(&mut c, y + 34.0, self.settings.intensity / 2.0, th);
                hits.push((Rect::new(20.0, y + 18.0, 350.0, 32.0), Action::Intensity));
                let y = y + 44.0;
                c.text("تاری پس‌زمینه", 362.0, y + 10.0, 13.0, 700, rgb(th.ink), Right);
                slider(&mut c, y + 34.0, self.settings.blur / 12.0, th);
                hits.push((Rect::new(20.0, y + 18.0, 350.0, 32.0), Action::Blur));
            }
        }
        self.panel_hits = hits;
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


/// نوشته و آیکون هر عنصر؛ روی شیشه یا روی کارت.
#[allow(clippy::too_many_arguments)]
fn label(c: &mut Canvas, i: usize, f: Rect, glass: bool, page: Page, th: Th, data: &Data, st: &St, daily: &[u64], mark: Option<usize>, k: f32) {
    let (cx, cy) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
    match i {
        NAV => {
            let cell = (f.width - 12.0) / 3.0;
            let on = match page {
                Page::Debts => 1,
                Page::Settings => 2,
                _ => 0,
            };
            for (j, (name, svg_a, svg_b)) in [("دفتر", ic!("book"), ic!("book_fill")), ("تعهدات", ic!("arrow_right_arrow_left"), ic!("arrow_right_arrow_left")), ("تنظیمات", ic!("gear_alt"), ic!("gear_alt_fill"))].into_iter().enumerate() {
                let svg = if j == on { svg_b } else { svg_a };
                let x = f.x + f.width - 6.0 - cell * (j as f32 + 0.5);
                let col = rgb(if j == on { th.deep } else { th.ink });
                c.icon(svg, x, cy - 8.5, 23.0, col);
                c.text(name, x, cy + 15.5, 11.0, if j == on { 800 } else { 600 }, col, Center);
            }
        }
        CTA => {
            let owed = data.debts.iter().find(|d| d.id == st.pay_id).is_some_and(|d| d.owed_to_me);
            let (text, plus) = match page {
                Page::Record if st.rec_mode => ("ذخیره‌ی تکرار", false),
                Page::Record if st.draft.id.is_some() => ("ذخیره‌ی تغییرات", false),
                Page::Record => (if st.draft.income { "ثبت درآمد" } else { "ثبت هزینه" }, false),
                Page::Debts => ("ثبت تعهد جدید", true),
                Page::DebtForm | Page::CatForm => ("ذخیره", false),
                Page::Pay => (if owed { "ثبت دریافت" } else { "ثبت پرداخت" }, false),
                Page::Cats => ("دسته‌ی جدید", true),
                Page::Goals => ("هدف جدید", true),
                Page::Recs => ("تکرار جدید", true),
                Page::Loan => ("ثبت به‌عنوان تعهد", false),
                Page::Amount => ("ثبت", false),
                Page::Text => ("تأیید", false),
                _ => ("ثبت تراکنش", true),
            };
            let shift = if plus { 11.0 } else { 0.0 };
            let fg = if glass { th.ink } else { 0xffffff };
            if matches!(page, Page::Book | Page::Debts) {
                c.icon(ic!("plus"), cx, cy, 28.0, rgb(if glass { th.deep } else { 0xffffff }));
                return;
            }
            let w = c.text(text, cx - shift, cy, 16.0, 800, rgb(fg), Center);
            if plus {
                c.icon(ic!("plus"), cx + w / 2.0 + 14.0 - shift, cy, 17.0, rgb(fg));
            }
        }
        CHART => c.icon(ic!("chart_bar_alt_fill"), cx, cy, 21.0, rgb(th.ink)),
        SEARCH => c.icon(ic!("search"), cx, cy, 21.0, rgb(th.ink)),
        _ => pages::card(c, f, th, glass, daily, mark, k),
    }
}

fn dispatch_field(ui: &mut Ui, t: Target) {
    ui.dispatch(Action::Field(t), false);
}
