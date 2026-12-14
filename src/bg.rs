//! سه پس‌زمینه‌ی پرخط تا شکست نور شیشه دیده شود: اسکناس، کاشی، نمودار خرج.
use crate::paint::{rgb, rgba, Canvas, W};
use std::f32::consts::{PI, TAU};

pub const NAMES: [&str; 4] = ["اسکناس", "کاشی", "نمودار خرج", "موج ساده"];
const TURQ: u32 = 0x0bb5c2;
const BLUE: u32 = 0x1470d8;
pub const DAILY: [f32; 22] = [0.35, 0.6, 0.25, 0.8, 0.45, 1.0, 0.3, 0.55, 0.2, 0.7, 0.4, 0.65, 0.5, 0.9, 0.3, 0.45, 0.75, 0.35, 0.6, 0.85, 0.4, 0.5];

/// زیر متن‌ها محو، زیر نوار و بالای صفحه پررنگ‌تر.
fn weight(y: f32, h: f32) -> f32 {
    let t = (y / h).clamp(0.0, 1.0);
    let bottom = ((t - 0.55) / 0.3).clamp(0.0, 1.0);
    let top = (1.0 - t / 0.3).clamp(0.0, 1.0);
    0.28 + 0.72 * bottom.max(top * 0.7)
}

pub fn draw(c: &mut Canvas, kind: usize, h: f32, k: f32) {
    let glow = if c.dark { 0.26 } else { 0.14 };
    c.rect(0.0, 0.0, W, h, 0.0, rgb(if c.dark { 0x08131b } else { 0xf6fbfd }));
    c.glow(400.0, 0.0, 300.0, TURQ, glow * k.min(1.5));
    c.glow(20.0, h, 300.0, BLUE, glow * k.min(1.5));
    match kind {
        0 => guilloche(c, h, k),
        1 => tiles(c, h, k),
        2 => chart(c, h, k),
        _ => waves(c, h, k),
    }
}

/// موج ساده: چند منحنی نرم و پهن، بدون شلوغی؛ سبک‌ترین پس‌زمینه برای پردازنده.
fn waves(c: &mut Canvas, h: f32, k: f32) {
    for i in 0..7 {
        let base = h * (0.10 + 0.135 * i as f32);
        let amp = 20.0 + 9.0 * (i % 3) as f32;
        let phase = i as f32 * 1.15;
        let col = if i % 2 == 0 { TURQ } else { BLUE };
        let pts: Vec<(f32, f32)> = (0..=65)
            .map(|s| {
                let x = s as f32 * 6.0;
                (x, base + amp * (x / 390.0 * TAU * 1.15 + phase).sin())
            })
            .collect();
        let w = weight(base, h);
        c.path(&pts, 0.0, rgba(col, a(0.06 * k * w)), Some(base + 70.0));
        c.path(&pts, 2.0, rgba(col, a(0.5 * k * w)), None);
    }
}

fn a(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// نقش ضدجعل اسکناس: نوارهای موج‌دار و گل‌های چرخشی.
fn guilloche(c: &mut Canvas, h: f32, k: f32) {
    let mut base = 20.0;
    let mut band = 0;
    while base < h + 40.0 {
        for i in 0..9 {
            let phase = i as f32 * TAU / 9.0;
            let pts: Vec<(f32, f32)> = (0..=130)
                .map(|s| {
                    let x = s as f32 * 3.0;
                    let y = base + 26.0 * (x / 390.0 * TAU * 2.0 + phase).sin() * (0.55 + 0.45 * (x / 390.0 * PI * 3.0).cos());
                    (x, y)
                })
                .collect();
            let col = if (i + band) % 2 == 0 { TURQ } else { BLUE };
            c.path(&pts, 0.8, rgba(col, a(0.42 * k * weight(base, h))), None);
        }
        base += 96.0;
        band += 1;
    }
    for (cx, cy, r) in [(330.0, 70.0, 74.0), (60.0, h - 90.0, 96.0), (345.0, h - 190.0, 60.0)] {
        for ring in 0..3 {
            let rr = r * (1.0 - ring as f32 * 0.24);
            let pts: Vec<(f32, f32)> = (0..=480)
                .map(|s| {
                    let t = s as f32 / 480.0 * TAU;
                    let d = rr + rr * 0.16 * (t * (18.0 - ring as f32 * 4.0)).sin();
                    (cx + d * t.cos(), cy + d * t.sin())
                })
                .collect();
            c.path(&pts, 0.9, rgba(if ring == 1 { BLUE } else { TURQ }, a(0.55 * k * weight(cy, h))), None);
        }
    }
}

/// گره‌چینی هشت‌پر.
fn tiles(c: &mut Canvas, h: f32, k: f32) {
    let step = 65.0;
    let rows = (h / step) as i32 + 2;
    for row in -1..rows {
        for col in -1..8 {
            let (cx, cy) = (col as f32 * step + 32.5, row as f32 * step + 20.0);
            let w = weight(cy, h);
            let star: Vec<(f32, f32)> = (0..=16)
                .map(|i| {
                    let t = i as f32 * PI / 8.0;
                    let r = if i % 2 == 0 { 32.5 } else { 24.9 };
                    (cx + r * t.cos(), cy + r * t.sin())
                })
                .collect();
            c.path(&star, 0.0, rgba(TURQ, a(0.10 * k * w)), Some(cy));
            c.path(&star, 1.6, rgba(if (row + col) % 2 == 0 { TURQ } else { BLUE }, a(0.55 * k * w)), None);
            let d = 11.0;
            c.path(&[(cx - d, cy), (cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)], 1.2, rgba(BLUE, a(0.4 * k * w)), None);
        }
    }
}

/// منحنی خرج ماه، لایه‌لایه پشت صفحه.
fn chart(c: &mut Canvas, h: f32, k: f32) {
    let layer = |base: f32, amp: f32, shift: usize| -> Vec<(f32, f32)> {
        let n = DAILY.len();
        (0..=(n - 1) * 8)
            .map(|i| {
                let (j, f) = (i / 8, (i % 8) as f32 / 8.0);
                let v = |d: usize| DAILY[(d + shift) % n];
                let e = (1.0 - (f * PI).cos()) / 2.0;
                let y = base - amp * (v(j) * (1.0 - e) + v((j + 1).min(n - 1)) * e);
                (W - i as f32 / ((n - 1) * 8) as f32 * W, y)
            })
            .collect()
    };
    let layers = [(150.0, 90.0, 0, TURQ), (185.0, 70.0, 5, BLUE), (h - 190.0, 150.0, 3, TURQ), (h - 110.0, 130.0, 9, BLUE), (h - 30.0, 110.0, 14, TURQ)];
    for (base, amp, shift, col) in layers {
        let pts = layer(base, amp, shift);
        let w = weight(base, h);
        if base > 250.0 {
            c.path(&pts, 0.0, rgba(col, a(0.13 * k * w)), Some(h));
        }
        c.path(&pts, 2.4, rgba(col, a(0.7 * k * w)), None);
    }
}
