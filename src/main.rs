//! پارا: دفتر مالی فارسی. این فایل شامل هسته‌ی برنامه (core)، پل شیشه‌ی مایع (glass) و ورودی برنامه است.

/// هسته‌ی برنامه: منطق خالص، بدون وابستگی گرافیکی.
mod core {

/// رقم‌های لاتین را فارسی می‌کند.
pub fn fa(s: impl ToString) -> String {
    s.to_string()
        .chars()
        .map(|c| c.to_digit(10).map_or(c, |d| char::from_u32(0x06F0 + d).unwrap()))
        .collect()
}

/// مبلغ با جداکننده‌ی هزارگان فارسی.
pub fn money(n: u64) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            out.push('٬');
        }
        out.push(c);
    }
    fa(out)
}

/// عدد به حروف فارسی.
pub fn words(n: u64) -> String {
    const ONES: [&str; 20] = ["", "یک", "دو", "سه", "چهار", "پنج", "شش", "هفت", "هشت", "نه", "ده", "یازده", "دوازده", "سیزده", "چهارده", "پانزده", "شانزده", "هفده", "هجده", "نوزده"];
    const TENS: [&str; 10] = ["", "", "بیست", "سی", "چهل", "پنجاه", "شصت", "هفتاد", "هشتاد", "نود"];
    const HUNDREDS: [&str; 10] = ["", "صد", "دویست", "سیصد", "چهارصد", "پانصد", "ششصد", "هفتصد", "هشتصد", "نهصد"];
    const SCALES: [&str; 7] = ["", "هزار", "میلیون", "میلیارد", "تریلیون", "کوادریلیون", "کوینتیلیون"];
    if n == 0 {
        return "صفر".into();
    }
    let (mut n, mut scale, mut parts) = (n, 0, Vec::new());
    while n > 0 {
        let g = (n % 1000) as usize;
        if g > 0 {
            let mut p = Vec::new();
            if g >= 100 {
                p.push(HUNDREDS[g / 100]);
            }
            let r = g % 100;
            if r >= 20 {
                p.push(TENS[r / 10]);
                if r % 10 > 0 {
                    p.push(ONES[r % 10]);
                }
            } else if r > 0 {
                p.push(ONES[r]);
            }
            let mut s = p.join(" و ");
            if scale > 0 {
                s = format!("{s} {}", SCALES[scale]);
            }
            parts.push(s);
        }
        n /= 1000;
        scale += 1;
    }
    parts.reverse();
    parts.join(" و ")
}

/// تبدیل تاریخ میلادی به شمسی.
pub fn jalali(gy: i64, gm: usize, gd: i64) -> (i64, i64, i64) {
    const CUM: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let gy2 = if gm > 2 { gy + 1 } else { gy };
    let mut days = 355666 + 365 * gy + (gy2 + 3) / 4 - (gy2 + 99) / 100 + (gy2 + 399) / 400 + gd + CUM[gm - 1];
    let mut jy = -1595 + 33 * (days / 12053);
    days %= 12053;
    jy += 4 * (days / 1461);
    days %= 1461;
    if days > 365 {
        jy += (days - 1) / 365;
        days = (days - 1) % 365;
    }
    let (jm, jd) = if days < 186 { (1 + days / 31, 1 + days % 31) } else { (7 + (days - 186) / 30, 1 + (days - 186) % 30) };
    (jy, jm, jd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts() {
        assert_eq!(money(245_000), "۲۴۵٬۰۰۰");
        assert_eq!(words(245_000), "دویست و چهل و پنج هزار");
        assert_eq!(words(1_000_021), "یک میلیون و بیست و یک");
        assert_eq!(words(0), "صفر");
    }

    #[test]
    fn dates() {
        assert_eq!(jalali(2026, 12, 13), (1405, 9, 22));
        assert_eq!(jalali(2026, 3, 21), (1405, 1, 1));
    }
}
}

/// شیشه‌ی مایع: پل بین tiny-skia و liquid-rust (wgpu).
pub mod glass {
//! شیشه‌ی مایع: پل بین بوم tiny-skia (پردازنده) و liquid-rust (wgpu).
//!
//! روش کار: هر جا طرح یک سطح شیشه‌ای می‌خواهد، آن‌چه تا این لحظه روی بوم کشیده شده
//! (پس‌زمینه و هر چیز زیر شیشه) به‌عنوان «محتوا» به GPU می‌رود، liquid-rust شیشه را
//! روی آن می‌کشد و نتیجه به بوم برمی‌گردد. بعدش متن و آیکونِ روی شیشه کشیده می‌شود،
//! یعنی ترتیب نقاشی همان است که بود و صفحه‌ها تغییر چندانی نکرده‌اند.
use liquid_rust::{Color, Frame, Glass, Material, Rect, Renderer, Scene, Shape};
use tiny_skia::Pixmap;

use crate::paint::{H, SCALE, W};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// کدام عنصر شیشه‌ای شود؟ هر کدام یک کلید روشن/خاموش دارد.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Nav, Cta, Analysis, Search, Daily, Round, Card, Panel }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bg { Plain, Waves, Stars, Guilloche }

impl Bg {
    pub const ALL: [(Bg, &'static str, &'static str); 4] = [
        (Bg::Plain, "plain", "ساده"),
        (Bg::Waves, "waves", "موج"),
        (Bg::Stars, "stars", "ستاره"),
        (Bg::Guilloche, "guilloche", "گیلوشه"),
    ];
}

/// همه‌ی تنظیم‌های شیشه. نام و بازه‌ی هر عدد همان دکمه‌ی پنل «GLASS» فیگماست.
#[derive(Clone, Debug)]
pub struct GlassConfig {
    pub liquid: bool,
    /// شکست نور، ۰ تا ۱
    pub refraction: f32,
    /// پهنای لبه‌ی خمیده، به پوینت
    pub depth: f32,
    /// تجزیه‌ی رنگ، ۰ تا ۱
    pub dispersion: f32,
    /// مات‌شدگی، شعاع بلور به پوینت
    pub frost: f32,
    /// برق لبه، ۰ تا ۱
    pub specular: f32,
    /// پخش نور، ۰ تا ۱
    pub splay: f32,
    pub nav: bool,
    pub cta: bool,
    pub analysis: bool,
    pub search: bool,
    pub daily: bool,
    pub round: bool,
    pub cards: bool,
    pub bg: Bg,
    pub only: Option<String>,
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self {
            liquid: true,
            refraction: 1.0,
            depth: 20.0,
            dispersion: 0.6,
            frost: 3.0,
            specular: 0.8,
            splay: 0.4,
            nav: true,
            cta: true,
            analysis: true,
            search: true,
            daily: true,
            round: true,
            cards: false,
            bg: Bg::Guilloche,
            only: None,
        }
    }
}

impl GlassConfig {
    /// اول فایل `glass.cfg` (اگر بود)، بعد آرگومان‌های `کلید=مقدار` از خط فرمان.
    pub fn load() -> Self {
        let mut c = Self::default();
        if let Ok(s) = std::fs::read_to_string("glass.cfg") {
            s.lines().for_each(|l| c.set(l));
        }
        std::env::args().skip(1).for_each(|a| c.set(&a));
        c
    }

    fn set(&mut self, line: &str) {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { return };
        let (k, v) = (k.trim().trim_start_matches("--"), v.trim());
        let num = |lo: f32, hi: f32| v.parse::<f32>().ok().map(|x| x.clamp(lo, hi));
        let on = matches!(v, "on" | "true" | "1" | "yes");
        match k {
            "liquid" => self.liquid = on,
            "refraction" => if let Some(x) = num(0.0, 1.0) { self.refraction = x },
            "depth" => if let Some(x) = num(1.0, 60.0) { self.depth = x },
            "dispersion" => if let Some(x) = num(0.0, 1.0) { self.dispersion = x },
            "frost" => if let Some(x) = num(0.0, 40.0) { self.frost = x },
            "specular" => if let Some(x) = num(0.0, 1.0) { self.specular = x },
            "splay" => if let Some(x) = num(0.0, 1.0) { self.splay = x },
            "nav" => self.nav = on,
            "cta" => self.cta = on,
            "analysis" => self.analysis = on,
            "search" => self.search = on,
            "daily" => self.daily = on,
            "round" => self.round = on,
            "cards" => self.cards = on,
            "bg" => if let Some((b, ..)) = Bg::ALL.iter().find(|(_, n, _)| *n == v) { self.bg = *b },
            "only" => self.only = Some(v.to_string()),
            _ => eprintln!("کلید ناشناخته: {k}"),
        }
    }

    pub fn enabled(&self, k: Kind) -> bool {
        match k {
            Kind::Nav => self.nav,
            Kind::Cta => self.cta,
            Kind::Analysis => self.analysis,
            Kind::Search => self.search,
            Kind::Daily => self.daily,
            Kind::Round => self.round,
            Kind::Card => self.cards,
            Kind::Panel => true,
        }
    }

    /// جنس شیشه برای هر عنصر: پریست liquid-rust به‌اضافه‌ی عددهای تنظیم‌شده.
    fn material(&self, k: Kind) -> Material {
        let base = match k {
            Kind::Cta => Material::tinted(Color::hex(0x1470d8).with_alpha(0.85)),
            _ => Material::regular(),
        };
        Material {
            refraction: self.refraction,
            depth: self.depth,
            dispersion: self.dispersion,
            frost: self.frost,
            specular: self.specular,
            splay: self.splay,
            ..base
        }
    }
}

pub struct Item { pub kind: Kind, pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub r: f32 }

/// دستگاه GPU و رندرر، یک بار ساخته می‌شود.
pub struct Liquid {
    pub adapter: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    content: wgpu::Texture,
    content_view: wgpu::TextureView,
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
    size: (u32, u32),
}

impl Liquid {
    /// `None` یعنی روی این دستگاه آداپتر GPU پیدا نشد.
    pub fn new() -> Option<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        let size = ((W * SCALE) as u32, (H * SCALE) as u32);
        let extent = wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 };
        let texture = |usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage,
                view_formats: &[],
            })
        };
        let content = texture(wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST);
        let target = texture(wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        Some(Self {
            adapter: adapter.get_info().name,
            renderer: Renderer::new(&device, FORMAT),
            content_view: content.create_view(&Default::default()),
            target_view: target.create_view(&Default::default()),
            content,
            target,
            device,
            queue,
            size,
        })
    }

    /// شیشه‌ها را روی آن‌چه الان در `px` است می‌کشد و نتیجه را در همان `px` می‌گذارد.
    pub fn apply(&mut self, px: &mut Pixmap, items: &[Item], cfg: &GlassConfig) {
        let (w, h) = self.size;
        let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        self.queue.write_texture(
            self.content.as_image_copy(),
            px.data(),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
            extent,
        );

        let mut scene = Scene::new();
        scene.physics = false; // طرح ایستاست: بی‌فنر، همان لحظه سر جای خودش
        scene.appearance.adapt_to_content = false; // برچسب‌های تیره روی شیشه‌ی روشن گم نشوند
        for it in items {
            scene.add(Glass::new(Rect::new(it.x, it.y, it.w, it.h)).shape(Shape::Rounded(it.r)).material(cfg.material(it.kind)));
        }
        scene.update(1.0 / 120.0);

        let mut encoder = self.device.create_command_encoder(&Default::default());
        let frame = Frame { content: &self.content_view, target: &self.target_view, size: self.size, scale: SCALE, content_changed: true };
        self.renderer.render(&self.device, &self.queue, &mut encoder, &frame, &scene);
        self.queue.submit([encoder.finish()]);
        self.read_back(px);
    }

    fn read_back(&self, px: &mut Pixmap) {
        let (w, h) = self.size;
        let row = (4 * w).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            self.target.size(),
        );
        self.queue.submit([encoder.finish()]);
        buf.map_async(wgpu::MapMode::Read, .., |r| r.expect("map readback"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("GPU finished");
        let data = buf.get_mapped_range(..).expect("mapped readback");
        let dst = px.data_mut();
        for y in 0..h as usize {
            let (s, d) = (y * row as usize, y * 4 * w as usize);
            dst[d..d + 4 * w as usize].copy_from_slice(&data[s..s + 4 * w as usize]);
        }
        for a in dst.chunks_exact_mut(4) {
            a[3] = 255;
        }
    }
}
}

mod paint;
mod screens;

use paint::{Canvas, Type};
use screens::{Page, Tab};

/// استفاده: `cargo run --release -- refraction=0.8 frost=6 nav=off bg=waves only=1-book`
/// یا همین کلیدها را (هر کدام در یک خط) در فایل `glass.cfg` بگذارید.
fn main() {
    let cfg = glass::GlassConfig::load();
    let mut lq = if cfg.liquid { glass::Liquid::new() } else { None };
    match &lq {
        Some(l) => println!("شیشه‌ی مایع روشن، GPU: {}", l.adapter),
        None if cfg.liquid => eprintln!("GPU پیدا نشد؛ با بلور مات قدیمی رندر می‌شود"),
        None => {}
    }
    std::fs::create_dir_all("out").expect("out dir");
    let mut ty = Type::new();
    let pages = [
        (Page::Book, "1-book"),
        (Page::Record, "2-record"),
        (Page::Insights, "3-insights"),
        (Page::Debts, "4-debts"),
        (Page::Settings, "5-settings"),
        (Page::Panel(Tab::Glass), "6-panel-glass"),
        (Page::Panel(Tab::Buttons), "7-panel-buttons"),
        (Page::Panel(Tab::Background), "8-panel-background"),
    ];
    for (page, name) in pages {
        if cfg.only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        let mut c = Canvas::new(&mut ty, lq.as_mut(), cfg.clone());
        screens::draw(&mut c, page);
        c.px.save_png(format!("out/{name}.png")).expect("png");
        println!("{name}");
    }
}
