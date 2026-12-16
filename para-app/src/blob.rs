//! حباب مایع (Metaball): سرربرگی که از بالا پایین کشیده می‌شود، لبه‌ی پایینش موج می‌زند و قطره‌ای از آن می‌چکد.
//! الهام از کتابخانه‌ی Metaball؛ این‌جا با میدان فاصله‌ی علامت‌دار و ادغام نرم روی CPU و فقط در نواری کوچک.
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

/// ادغام نرم دو فاصله (polynomial smooth-min).
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

#[derive(Clone, Copy, Default)]
pub struct Blob {
    /// ارتفاع فعلی (نقطه)
    pub h: f32,
    pub vel: f32,
    /// هدف: ۰ بسته، یا ارتفاع باز
    pub target: f32,
    /// ۱ یعنی انگشت روی آن است
    pub held: bool,
    pub time: f32,
    /// کشیدگی لحظه‌ای که با سرعت بالا می‌رود و قطره‌ها را درازتر می‌کند
    pub stretch: f32,
}

impl Blob {
    pub fn active(&self) -> bool {
        self.h > 0.5 || self.target > 0.0 || self.vel.abs() > 0.5
    }

    pub fn open(&self, full: f32) -> bool {
        self.target >= full - 0.5 && self.h > full * 0.6
    }

    /// فنر ساده؛ `true` یعنی هنوز در حرکت است.
    pub fn step(&mut self, dt: f32) -> bool {
        self.time += dt;
        if !self.held {
            let (k, c) = (170.0, 17.0);
            let a = (self.target - self.h) * k - self.vel * c;
            self.vel += a * dt;
            self.h = (self.h + self.vel * dt).max(0.0);
        }
        self.stretch += (self.vel.abs().min(900.0) / 900.0 - self.stretch) * (dt * 10.0).min(1.0);
        let settled = !self.held && (self.target - self.h).abs() < 0.3 && self.vel.abs() < 1.0;
        if settled {
            self.h = self.target;
            self.vel = 0.0;
        }
        self.held || !settled || self.target > 0.0
    }

    /// نوار حباب را در `px` می‌کشد (مختصات بر حسب نقطه؛ `scale` پیکسل در هر نقطه).
    /// `band` ارتفاع نوار بر حسب نقطه، `col` دو رنگ گرادیان (چپ، راست).
    pub fn draw(&self, px: &mut Pixmap, scale: f32, w: f32, band: f32, col: (u32, u32), dark: bool) {
        if self.h < 0.5 {
            return;
        }
        let q = 3.0f32; // هر پیکسلِ میدان سه پیکسلِ صفحه است
        let (fw, fh) = (((w * scale) / q).ceil() as u32 + 1, ((band * scale) / q).ceil() as u32 + 1);
        let Some(mut field) = Pixmap::new(fw, fh) else { return };
        let t = self.time;
        let h = self.h;
        // قطره‌هایی که از لبه‌ی پایین آویزان‌اند و با کشیدگی بلندتر می‌شوند.
        let drops: [(f32, f32, f32); 6] = [(0.12, 0.8, 0.0), (0.3, 1.0, 1.7), (0.5, 1.2, 3.1), (0.68, 0.9, 4.4), (0.86, 1.1, 5.6), (0.97, 0.7, 2.2)];
        let pull = (h / 190.0).clamp(0.0, 1.2);
        let kk = 22.0;
        for fy in 0..fh {
            for fx in 0..fw {
                let (x, y) = (fx as f32 * q / scale, fy as f32 * q / scale);
                // بدنه: مستطیل از بالای صفحه تا h
                let mut d = y - h;
                for (u, size, ph) in drops {
                    let wob = (t * 2.4 + ph).sin();
                    let r = (6.0 + 10.0 * size) * (0.8 + 0.2 * wob.abs() + 0.5 * self.stretch);
                    let cy = h + (6.0 + 12.0 * size) * (0.5 + 0.5 * wob) * (0.6 + pull * 0.6) + 18.0 * self.stretch * size;
                    let dist = ((x - u * w).powi(2) + (y - cy).powi(2)).sqrt() - r;
                    d = smin(d, dist, kk);
                }
                // قطره‌ی جداشونده: وقتی بسیار کشیده شده، دایره‌ای زیر لبه می‌ماند و پس از لحظه‌ای جدا می‌شود.
                let off = 34.0 + 80.0 * self.stretch;
                let drip = ((x - w * 0.5).powi(2) + (y - (h + off)).powi(2)).sqrt() - (13.0 - 7.0 * self.stretch).max(3.0);
                d = smin(d, drip, kk * 1.2);
                // لبه‌ی نرم یک‌پیکسلی
                let a = (0.5 - d * scale / q).clamp(0.0, 1.0);
                if a <= 0.0 {
                    continue;
                }
                let m = (x / w).clamp(0.0, 1.0);
                let lerp = |s: u32, e: u32, sh: u32| ((s >> sh & 255) as f32 * (1.0 - m) + (e >> sh & 255) as f32 * m) / 255.0;
                // روشنایی بالا، درخشش کم نزدیک لبه
                let shade = if dark { 0.85 } else { 1.0 } * (1.0 - 0.18 * (y / h.max(1.0)).clamp(0.0, 1.0)) + 0.14 * (-d / 10.0).clamp(0.0, 0.0) + 0.12 * (1.0 - (-d / 7.0).clamp(0.0, 1.0));
                let (r, g, b) = ((lerp(col.0, col.1, 16) * shade).min(1.0), (lerp(col.0, col.1, 8) * shade).min(1.0), (lerp(col.0, col.1, 0) * shade).min(1.0));
                let al = a * 0.97;
                let i = ((fy * fw + fx) * 4) as usize;
                let data = field.data_mut();
                data[i] = (r * al * 255.0) as u8;
                data[i + 1] = (g * al * 255.0) as u8;
                data[i + 2] = (b * al * 255.0) as u8;
                data[i + 3] = (al * 255.0) as u8;
            }
        }
        let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
        px.draw_pixmap(0, 0, field.as_ref(), &paint, Transform::from_scale(q, q), None);
    }
}
