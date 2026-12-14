//! نقاش: شکل و متن، بلور مات (frosted)، سایه‌ی نرم و آیکون‌های SVG.
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, Weight};
use tiny_skia::*;

use crate::glass::{GlassConfig, Item, Kind, Liquid};

pub const SCALE: f32 = 4.0;
pub const W: f32 = 390.0;
pub const H: f32 = 844.0;

#[derive(Clone, Copy)]
pub enum Align { Right, Center, Left }

pub struct Type { fonts: FontSystem, cache: SwashCache, family: String }

impl Type {
    pub fn new() -> Self {
        let mut db = cosmic_text::fontdb::Database::new();
        for data in [
            &include_bytes!("../assets/DastkhatFaNum-Regular.ttf")[..],
            include_bytes!("../assets/DastkhatFaNum-Medium.ttf"),
            include_bytes!("../assets/DastkhatFaNum-SemiBold.ttf"),
            include_bytes!("../assets/DastkhatFaNum-Bold.ttf"),
            include_bytes!("../assets/DastkhatFaNum-ExtraBold.ttf"),
        ] {
            db.load_font_data(data.to_vec());
        }
        let family = db.faces().next().expect("font").families[0].0.clone();
        Self { fonts: FontSystem::new_with_locale_and_db("fa-IR".into(), db), cache: SwashCache::new(), family }
    }
}

pub fn rgb(hex: u32) -> Color { Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255) }
pub fn rgba(hex: u32, a: f32) -> Color { let mut c = rgb(hex); c.set_alpha(a); c }

fn paint(c: Color) -> Paint<'static> { let mut p = Paint::default(); p.set_color(c); p.anti_alias = true; p }

fn round_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = r * 0.4477;
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + k, x + k, y, x + r, y);
    b.close();
    b.finish().unwrap()
}

/// سه بار بلور جعبه‌ای، تقریباً گاوسی.
fn blur(px: &mut Pixmap, radius: usize) {
    let (w, h) = (px.width() as usize, px.height() as usize);
    let mut tmp = vec![0u8; w * h * 4];
    fn pass(src: &[u8], dst: &mut [u8], lines: usize, len: usize, step: usize, line_step: usize, r: usize) {
        for l in 0..lines {
            let base = l * line_step;
            let at = |i: isize| base + i.clamp(0, len as isize - 1) as usize * step;
            for c in 0..4 {
                let mut sum: u32 = (-(r as isize)..=r as isize).map(|i| src[at(i) * 4 + c] as u32).sum();
                for i in 0..len {
                    dst[at(i as isize) * 4 + c] = (sum / (2 * r as u32 + 1)) as u8;
                    sum += src[at((i + r + 1) as isize) * 4 + c] as u32;
                    sum -= src[at(i as isize - r as isize) * 4 + c] as u32;
                }
            }
        }
    }
    for _ in 0..3 {
        pass(px.data(), &mut tmp, h, w, 1, w, radius);
        pass(&tmp, px.data_mut(), w, h, w, 1, radius);
    }
}

pub struct Canvas<'a> { pub px: Pixmap, pub ty: &'a mut Type, pub lq: Option<&'a mut Liquid>, pub cfg: GlassConfig }

impl<'a> Canvas<'a> {
    pub fn new(ty: &'a mut Type, lq: Option<&'a mut Liquid>, cfg: GlassConfig) -> Self {
        Self { px: Pixmap::new((W * SCALE) as u32, (H * SCALE) as u32).unwrap(), ty, lq, cfg }
    }
    /// آیا این عنصر الان باید شیشه‌ی مایع باشد؟
    pub fn glassy(&self, k: Kind) -> bool { self.lq.is_some() && self.cfg.enabled(k) }
    /// شیشه‌ی مایعِ liquid-rust روی آن‌چه تا اینجا کشیده شده.
    pub fn liquid(&mut self, kind: Kind, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if let Some(lq) = self.lq.as_mut() {
            lq.apply(&mut self.px, &[Item { kind, x, y, w, h, r }], &self.cfg);
        }
    }
    /// سطح شیشه‌ای: مایع اگر روشن باشد، وگرنه همان کارت مات قبلی.
    pub fn surface(&mut self, kind: Kind, x: f32, y: f32, w: f32, h: f32, r: f32, white: f32) {
        if self.glassy(kind) { self.liquid(kind, x, y, w, h, r) } else { self.frost(x, y, w, h, r, white) }
    }
    /// کارت‌های معمولی؛ فقط وقتی کلید «همه‌ی کارت‌ها» روشن است شیشه‌ی مایع می‌شوند.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, white: f32) {
        self.surface(Kind::Card, x, y, w, h, r, white)
    }
    /// خط شکسته‌ی نرم، برای الگوهای پس‌زمینه.
    pub fn poly(&mut self, pts: &[(f32, f32)], width: f32, c: Color, closed: bool, fill: Option<Color>) {
        let mut b = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        if closed { b.close(); }
        let Some(p) = b.finish() else { return };
        if let Some(f) = fill { self.fill(&p, &paint(f)); }
        if width > 0.0 {
            let s = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.px.stroke_path(&p, &paint(c), &s, Self::tf(), None);
        }
    }
    fn tf() -> Transform { Transform::from_scale(SCALE, SCALE) }
    fn fill(&mut self, p: &Path, paint: &Paint) { self.px.fill_path(p, paint, FillRule::Winding, Self::tf(), None); }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) { self.fill(&round_path(x, y, w, h, r), &paint(c)); }
    pub fn border(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        let s = Stroke { width: 0.75, ..Default::default() };
        self.px.stroke_path(&round_path(x + 0.4, y + 0.4, w - 0.8, h - 0.8, r), &paint(c), &s, Self::tf(), None);
    }
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, from: u32, to: u32) {
        let shader = LinearGradient::new(Point::from_xy(x + w, y), Point::from_xy(x, y + h), vec![GradientStop::new(0.0, rgb(from)), GradientStop::new(1.0, rgb(to))], SpreadMode::Pad, Transform::identity()).unwrap();
        let p = Paint { shader, anti_alias: true, ..Default::default() };
        self.fill(&round_path(x, y, w, h, r), &p);
    }
    /// پخش نرم رنگ، بدون لبه.
    pub fn glow(&mut self, cx: f32, cy: f32, r: f32, hex: u32, a: f32) {
        let stops = vec![GradientStop::new(0.0, rgba(hex, a)), GradientStop::new(0.5, rgba(hex, a * 0.5)), GradientStop::new(1.0, rgba(hex, 0.0))];
        let shader = RadialGradient::new(Point::from_xy(cx, cy), 0.0, Point::from_xy(cx, cy), r, stops, SpreadMode::Pad, Transform::identity()).unwrap();
        let p = Paint { shader, ..Default::default() };
        self.px.fill_rect(Rect::from_xywh(cx - r, cy - r, r * 2.0, r * 2.0).unwrap(), &p, Self::tf(), None);
    }
    /// سایه‌ی نرم زیر کارت.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, a: f32) {
        let pad = 28.0;
        let mut s = Pixmap::new(((w + pad * 2.0) * SCALE / 4.0) as u32, ((h + pad * 2.0) * SCALE / 4.0) as u32).unwrap();
        s.fill_path(&round_path(pad, pad, w, h, r), &paint(rgba(0x0b5c74, a)), FillRule::Winding, Transform::from_scale(SCALE / 4.0, SCALE / 4.0), None);
        blur(&mut s, 7);
        let p = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        self.px.draw_pixmap(0, 0, s.as_ref(), &p, Transform::from_scale(4.0, 4.0).post_translate((x - pad) * SCALE, (y - pad + 8.0) * SCALE), None);
    }
    /// کارت مات: آن‌چه پشتش است بلور می‌شود و یک لایه‌ی سفید روی آن می‌نشیند.
    pub fn frost(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, white: f32) {
        self.shadow(x, y, w, h, r, 0.10);
        let mut back = self.px.clone();
        blur(&mut back, (9.0 * SCALE) as usize);
        let shader = Pattern::new(back.as_ref(), SpreadMode::Pad, FilterQuality::Nearest, 1.0, Transform::identity());
        let p = Paint { shader, anti_alias: true, ..Default::default() };
        let path = round_path(x, y, w, h, r).transform(Self::tf()).unwrap();
        self.px.fill_path(&path, &p, FillRule::Winding, Transform::identity(), None);
        self.rect(x, y, w, h, r, rgba(0xffffff, white));
        self.border(x, y, w, h, r, rgba(0xffffff, 0.95));
    }
    /// آیکون SVG از مجموعه‌ی Framework7 (MIT)، رنگ‌شده و وسط‌چین.
    pub fn icon(&mut self, svg: &str, cx: f32, cy: f32, size: f32, c: Color) {
        let tree = resvg::usvg::Tree::from_str(svg, &Default::default()).expect("svg");
        let n = (size * SCALE).round() as u32;
        let mut tmp = resvg::tiny_skia::Pixmap::new(n, n).unwrap();
        let k = n as f32 / tree.size().width();
        resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(k, k), &mut tmp.as_mut());
        let col = c.to_color_u8();
        let mut out = Pixmap::new(n, n).unwrap();
        for (d, s) in out.data_mut().chunks_exact_mut(4).zip(tmp.data().chunks_exact(4)) {
            let a = s[3] as u32 * col.alpha() as u32 / 255;
            for (i, v) in [col.red(), col.green(), col.blue(), 255].into_iter().enumerate() {
                d[i] = (v as u32 * a / 255) as u8;
            }
        }
        let (x, y) = (((cx - size / 2.0) * SCALE).round() as i32, ((cy - size / 2.0) * SCALE).round() as i32);
        self.px.draw_pixmap(x, y, out.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    pub fn text(&mut self, s: &str, x: f32, cy: f32, size: f32, weight: u16, color: Color, align: Align) -> f32 {
        let Type { fonts, cache, family } = &mut *self.ty;
        let fs = size * SCALE;
        let mut buf = Buffer::new(fonts, Metrics::new(fs, fs * 1.6));
        let attrs = Attrs::new().family(Family::Name(family)).weight(Weight(weight));
        buf.set_text(s, &attrs, Shaping::Advanced, None);
        buf.shape_until_scroll(fonts, false);
        let Some(run) = buf.layout_runs().next() else { return 0.0 };
        let min = run.glyphs.iter().map(|g| g.x).fold(f32::MAX, f32::min);
        let max = run.glyphs.iter().map(|g| g.x + g.w).fold(f32::MIN, f32::max);
        let width = max - min;
        let left = x * SCALE - match align { Align::Right => width, Align::Center => width / 2.0, Align::Left => 0.0 };
        let baseline = cy * SCALE + run.line_y - run.line_top - run.line_height / 2.0;
        let c8 = color.to_color_u8();
        let base = cosmic_text::Color::rgba(c8.red(), c8.green(), c8.blue(), c8.alpha());
        let (pw, ph) = (self.px.width() as i32, self.px.height() as i32);
        let data = self.px.data_mut();
        for g in run.glyphs {
            let p = g.physical((left - min, baseline), 1.0);
            cache.with_pixels(fonts, p.cache_key, base, |dx, dy, col| {
                let (gx, gy) = (p.x + dx, p.y + dy);
                if gx < 0 || gy < 0 || gx >= pw || gy >= ph { return; }
                let i = ((gy * pw + gx) * 4) as usize;
                let a = col.a() as u32 * c8.alpha() as u32 / 255;
                for (k, v) in [col.r(), col.g(), col.b(), 255].into_iter().enumerate() {
                    data[i + k] = ((v as u32 * a + data[i + k] as u32 * (255 - a)) / 255) as u8;
                }
            });
        }
        width / SCALE
    }
}
