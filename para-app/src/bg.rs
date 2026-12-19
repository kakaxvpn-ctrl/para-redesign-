//! پس‌زمینه‌ها: اسکناس، کاشی، نمودار خرج، موج ساده، ارزها.
use crate::paint::{rgb, rgba, Canvas, W};
use std::f32::consts::{PI, TAU};

pub const NAMES: [&str; 7] = ["اسکناس", "کاشی", "نمودار خرج", "موج ساده", "ارزها", "ساده", "دفتر"];
fn turq() -> u32 {
    [0x0bb5c2, 0x8e9ba8, 0x8e8e93, 0x0b5d45][crate::pages::palette()]
}
fn blue() -> u32 {
    [0x1470d8, 0x5f6d7b, 0x8e8e93, 0xb8892b][crate::pages::palette()]
}
pub const DAILY: [f32; 22] = [0.35, 0.6, 0.25, 0.8, 0.45, 1.0, 0.3, 0.55, 0.2, 0.7, 0.4, 0.65, 0.5, 0.9, 0.3, 0.45, 0.75, 0.35, 0.6, 0.85, 0.4, 0.5];

/// زیر متن‌ها محو، زیر نوار و بالای صفحه پررنگ‌تر.
fn weight(y: f32, h: f32) -> f32 {
    let t = (y / h).clamp(0.0, 1.0);
    let bottom = ((t - 0.55) / 0.3).clamp(0.0, 1.0);
    let top = (1.0 - t / 0.3).clamp(0.0, 1.0);
    0.28 + 0.72 * bottom.max(top * 0.7)
}

pub fn draw(c: &mut Canvas, kind: usize, h: f32, k: f32) {
    let base = [[0xf6fbfd, 0x07141f], [0xf6f7f9, 0x0e1216], [0xf2f2f7, 0x000000], [0xf4eee0, 0x14130e]][crate::pages::palette()][c.dark as usize];
    c.rect(0.0, 0.0, W, h, 0.0, rgb(base));
    if crate::pages::palette() < 2 {
        c.glow(400.0, 0.0, 300.0, turq(), 0.14 * k.min(1.5));
        c.glow(20.0, h, 300.0, blue(), 0.14 * k.min(1.5));
    }
    match kind {
        5 => {}
        6 => ruled(c, h),
        0 => guilloche(c, h, k),
        1 => tiles(c, h, k),
        2 => chart(c, h, k),
        3 => waves(c, h, k),
        _ => coins(c, h, k),
    }
}

/// کاغذ دفتر حسابداری: خط‌کشی افقی و حاشیه‌ی قرمزِ دوتایی سمت راست.
fn ruled(c: &mut Canvas, h: f32) {
    let ink = if c.dark { 0xf1ead9 } else { 0x1c1a14 };
    let mut y = 120.0;
    while y < h {
        c.rect(0.0, y, W, 0.75, 0.0, rgba(ink, 0.07));
        y += 30.0;
    }
    c.rect(W - 26.0, 0.0, 0.75, h, 0.0, rgba(0xb3261e, 0.22));
    c.rect(W - 23.0, 0.0, 0.75, h, 0.0, rgba(0xb3261e, 0.22));
}

/// چند موج بزرگ و آرام.
fn waves(c: &mut Canvas, h: f32, k: f32) {
    let layers = [(0.20, 22.0, 0.0, turq()), (0.44, 30.0, 2.1, blue()), (0.66, 34.0, 4.0, turq()), (0.84, 26.0, 1.0, blue())];
    for (at, amp, phase, col) in layers {
        let base = h * at;
        let pts: Vec<(f32, f32)> = (0..=78).map(|i| (i as f32 * 5.0, base + amp * (i as f32 / 78.0 * TAU * 1.15 + phase).sin())).collect();
        c.path(&pts, 0.0, rgba(col, a(0.13 * k)), Some(h));
        c.path(&pts, 2.0, rgba(col, a(0.45 * k)), None);
    }
}

macro_rules! svg {
    ($p:literal) => {
        include_str!(concat!("../assets/", $p, ".svg"))
    };
}

/// نشان رمزارزها و واحدهای پول، چیده‌شده روی شبکه‌ای نامنظم.
fn coins(c: &mut Canvas, h: f32, k: f32) {
    let marks: [&'static str; 17] = [
        svg!("coins/btc"), svg!("icons/money_dollar"), svg!("coins/eth"), svg!("icons/money_euro"), svg!("coins/usdt"),
        svg!("coins/bnb"), svg!("icons/money_pound"), svg!("coins/sol"), svg!("coins/xrp"), svg!("icons/money_yen"),
        svg!("coins/doge"), svg!("coins/ada"), svg!("icons/money_rubl"), svg!("coins/trx"), svg!("coins/ltc"),
        svg!("coins/dot"), svg!("coins/xmr"),
    ];
    let rows = (h / 128.0) as usize + 1;
    for row in 0..rows {
        for col in 0..3 {
            let n = row * 3 + col;
            let jitter = |m: usize| ((n * m + 3) % 11) as f32 - 5.0;
            let cx = 70.0 + col as f32 * 125.0 + if row % 2 == 0 { -14.0 } else { 22.0 } + jitter(7);
            let cy = 50.0 + row as f32 * 128.0 + jitter(5) * 2.0;
            let size = 34.0 + ((n * 13) % 4) as f32 * 7.0;
            let alpha = a((0.4 * k * weight(cy, h) * 20.0).round() / 20.0);
            c.icon(marks[(n * 3) % marks.len()], cx, cy, size, rgba(if (row + col) % 2 == 0 { turq() } else { blue() }, alpha));
        }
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
            let col = if (i + band) % 2 == 0 { turq() } else { blue() };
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
            c.path(&pts, 0.9, rgba(if ring == 1 { blue() } else { turq() }, a(0.55 * k * weight(cy, h))), None);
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
            c.path(&star, 0.0, rgba(turq(), a(0.10 * k * w)), Some(cy));
            c.path(&star, 1.6, rgba(if (row + col) % 2 == 0 { turq() } else { blue() }, a(0.55 * k * w)), None);
            let d = 11.0;
            c.path(&[(cx - d, cy), (cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)], 1.2, rgba(blue(), a(0.4 * k * w)), None);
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
    let layers = [(150.0, 90.0, 0, turq()), (185.0, 70.0, 5, blue()), (h - 190.0, 150.0, 3, turq()), (h - 110.0, 130.0, 9, blue()), (h - 30.0, 110.0, 14, turq())];
    for (base, amp, shift, col) in layers {
        let pts = layer(base, amp, shift);
        let w = weight(base, h);
        if base > 250.0 {
            c.path(&pts, 0.0, rgba(col, a(0.13 * k * w)), Some(h));
        }
        c.path(&pts, 2.4, rgba(col, a(0.7 * k * w)), None);
    }
}
