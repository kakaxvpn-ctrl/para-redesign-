//! بازطراحی روشن: سفید و خلوت، فیروزه‌ای و آبی، شیشه‌ی مایع (liquid-rust) با تنظیم‌های قابل‌تغییر.
use crate::core::{fa, money, words};
use crate::glass::{Bg, Kind};
use crate::paint::{rgb, rgba, Align::*, Canvas, H, W};

const INK: u32 = 0x0c2436;
const MUTED: u32 = 0x5a7182;
const TURQ: u32 = 0x0bb5c2;
const DEEP: u32 = 0x047783;
const BLUE: u32 = 0x1470d8;
const GAIN: u32 = 0x08794c;
const DUE: u32 = 0xbe3a2f;

macro_rules! ic {
    ($n:literal) => {
        include_str!(concat!("../assets/icons/", $n, ".svg"))
    };
}

#[derive(Clone, Copy)]
pub enum Tab { Glass, Buttons, Background }

#[derive(Clone, Copy)]
pub enum Page { Book, Record, Insights, Debts, Settings, Panel(Tab) }

pub fn draw(c: &mut Canvas, page: Page) {
    match page {
        Page::Book => book(c),
        Page::Record => record(c),
        Page::Insights => insights(c),
        Page::Debts => debts(c),
        Page::Settings => settings(c),
        Page::Panel(tab) => {
            book(c);
            panel(c, tab);
        }
    }
}

fn base(c: &mut Canvas) {
    c.rect(0.0, 0.0, W, H, 0.0, rgb(0xf6fbfd));
    c.glow(400.0, 0.0, 300.0, TURQ, 0.20);
    c.glow(-20.0, 260.0, 280.0, BLUE, 0.13);
    c.glow(380.0, H - 40.0, 260.0, BLUE, 0.14);
    c.glow(40.0, H, 240.0, TURQ, 0.22);
    match c.cfg.bg {
        Bg::Plain => {}
        Bg::Waves => waves(c),
        Bg::Stars => stars(c),
        Bg::Guilloche => guilloche(c),
    }
}

/// موج‌های نازک آبی و فیروزه‌ای، پایین و بالای صفحه.
fn waves(c: &mut Canvas) {
    for (n, base, span, dir) in [(24usize, H - 30.0, 250.0f32, -1.0f32), (12, 20.0, 110.0, 1.0)] {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let y0 = base + dir * t * span;
            let amp = 8.0 + 36.0 * (1.0 - t);
            let pts: Vec<(f32, f32)> = (-1..=131)
                .map(|k| {
                    let x = k as f32 * 3.0;
                    (x, y0 + amp * (x * 0.018 + t * 5.0 + i as f32 * 0.35).sin() * (0.6 + 0.4 * (x * 0.007 + i as f32 * 0.2).cos()))
                })
                .collect();
            c.poly(&pts, 1.1, rgba(if i % 2 == 0 { BLUE } else { TURQ }, 0.42), false, None);
        }
    }
}

/// کاشی ستاره‌ی چهارپر، شبیه نقش‌های هندسی.
fn stars(c: &mut Canvas) {
    let s = 54.0;
    for row in -1..32 {
        for col in -1..9 {
            let (cx, cy) = (col as f32 * s + if row % 2 == 0 { 0.0 } else { s / 2.0 }, row as f32 * s / 2.0);
            let pts: Vec<(f32, f32)> = (0..8)
                .map(|k| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    let r = if k % 2 == 0 { 21.0 } else { 7.5 };
                    (cx + r * a.cos(), cy + r * a.sin())
                })
                .collect();
            c.poly(&pts, 0.9, rgba(DEEP, 0.36), true, Some(rgba(TURQ, 0.10)));
        }
    }
}

/// خطوط موج‌دار درهم‌تنیده، مثل زمینه‌ی اسکناس.
fn guilloche(c: &mut Canvas) {
    for i in 0..64 {
        let ph = i as f32 * 0.09;
        let pts: Vec<(f32, f32)> = (0..=196)
            .map(|k| {
                let x = k as f32 * 2.0;
                (x, H * 0.52 + 300.0 * (x * 0.011 + ph).sin() * (x * 0.004 - ph * 1.3).cos() + 130.0 * (x * 0.027 + ph * 2.0).sin())
            })
            .collect();
        c.poly(&pts, 0.7, rgba(if i % 3 == 0 { BLUE } else { TURQ }, 0.34), false, None);
    }
}

fn nav(c: &mut Canvas, on: usize) {
    let (w, h) = (322.0, 63.0);
    let (x, y) = ((W - w) / 2.0, H - 16.0 - h);
    c.surface(Kind::Nav, x, y, w, h, h / 2.0, 0.66);
    let cell = (w - 12.0) / 3.0;
    let items = [("دفتر مالی", ic!("book"), ic!("book_fill")), ("تعهدات", ic!("arrow_right_arrow_left"), ic!("arrow_right_arrow_left")), ("تنظیمات", ic!("gear_alt"), ic!("gear_alt_fill"))];
    for (i, (name, line, fill)) in items.into_iter().enumerate() {
        let cx = x + w - 6.0 - cell * (i as f32 + 0.5);
        let col = rgb(if i == on { DEEP } else { MUTED });
        c.icon(if i == on { fill } else { line }, cx, y + 23.0, 23.0, col);
        c.text(name, cx, y + 47.0, 11.0, if i == on { 800 } else { 500 }, col, Center);
    }
}

fn cta(c: &mut Canvas, y: f32, label: &str, plus: bool) {
    if c.glassy(Kind::Cta) {
        c.liquid(Kind::Cta, 24.0, y, 342.0, 54.0, 27.0);
    } else {
        c.shadow(24.0, y, 342.0, 54.0, 27.0, 0.28);
        c.grad(24.0, y, 342.0, 54.0, 27.0, 0x1066c4, 0x057b86);
    }
    let w = c.text(label, 195.0 - if plus { 11.0 } else { 0.0 }, y + 27.0, 16.0, 800, rgb(0xffffff), Center);
    if plus {
        c.icon(ic!("plus"), 195.0 + w / 2.0 + 3.0, y + 27.0, 17.0, rgb(0xffffff));
    }
}

fn round_button(c: &mut Canvas, cx: f32, cy: f32, svg: &str, kind: Kind) {
    c.surface(kind, cx - 22.0, cy - 22.0, 44.0, 44.0, 22.0, 0.75);
    c.icon(svg, cx, cy, 21.0, rgb(INK));
}

/// کاشی رنگیِ کم‌رنگ با آیکون.
fn badge(c: &mut Canvas, cx: f32, cy: f32, size: f32, svg: &str, hue: u32) {
    c.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.32, rgba(hue, 0.13));
    c.icon(svg, cx, cy, size * 0.52, rgb(hue));
}

fn segmented(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, labels: &[&str], on: usize) {
    c.rect(x, y, w, h, h / 2.0, rgba(0x0b5c74, 0.075));
    let cell = (w - 6.0) / labels.len() as f32;
    for (i, l) in labels.iter().enumerate() {
        let cx = x + w - 3.0 - cell * (i as f32 + 1.0);
        if i == on {
            c.shadow(cx, y + 3.0, cell, h - 6.0, h / 2.0, 0.14);
            c.rect(cx, y + 3.0, cell, h - 6.0, h / 2.0, rgb(0xffffff));
        }
        c.text(l, cx + cell / 2.0, y + h / 2.0, 13.0, if i == on { 800 } else { 500 }, rgb(if i == on { DEEP } else { MUTED }), Center);
    }
}

fn book(c: &mut Canvas) {
    base(c);
    let w = c.text("آذر ۱۴۰۵", 366.0, 56.0, 22.0, 800, rgb(INK), Right);
    c.icon(ic!("chevron_left"), 354.0 - w, 57.0, 14.0, rgb(MUTED));
    round_button(c, 46.0, 56.0, ic!("chart_bar_alt_fill"), Kind::Analysis);
    round_button(c, 98.0, 56.0, ic!("search"), Kind::Search);

    c.text("تراز ماه", 366.0, 110.0, 13.0, 600, rgb(MUTED), Right);
    let n = c.text(&money(15_520_000), 366.0, 146.0, 44.0, 800, rgb(INK), Right);
    c.text("تومان", 356.0 - n, 152.0, 14.0, 500, rgb(MUTED), Right);
    for (right, svg, label, amount, col) in [(366.0, ic!("arrow_down_left"), "درآمد", 28_000_000u64, GAIN), (188.0, ic!("arrow_up_right"), "هزینه", 12_480_000, BLUE)] {
        badge(c, right - 17.0, 204.0, 34.0, svg, col);
        c.text(label, right - 42.0, 194.0, 11.0, 500, rgb(MUTED), Right);
        c.text(&money(amount), right - 42.0, 214.0, 15.0, 800, rgb(INK), Right);
    }

    // نوار ماه: امضای طرح، خرج هر روز از راست به چپ.
    c.surface(Kind::Daily, 16.0, 240.0, 358.0, 128.0, 28.0, 0.62);
    c.text("خرج روزانه", 354.0, 262.0, 13.0, 800, rgb(INK), Right);
    c.text("امروز ۲۴۵٬۰۰۰", 36.0, 262.0, 12.0, 700, rgb(DEEP), Left);
    for day in 1..=30usize {
        let x = 350.0 - (day - 1) as f32 * 10.9;
        let v = [0.35f32, 0.6, 0.25, 0.8, 0.45, 1.0, 0.3, 0.55, 0.2, 0.7, 0.4][(day * 7) % 11];
        let (h, col) = if day > 22 {
            (5.0, rgba(0x0b5c74, 0.12))
        } else {
            (8.0 + 46.0 * v, if day == 22 { rgb(DEEP) } else { rgba(TURQ, 0.55) })
        };
        c.rect(x, 338.0 - h, 6.5, h, 3.25, col);
        if [1, 8, 15, 22, 30].contains(&day) {
            c.text(&fa(day), x + 3.25, 353.0, 10.0, if day == 22 { 800 } else { 500 }, rgb(if day == 22 { DEEP } else { MUTED }), Center);
        }
    }

    let groups = [
        ("امروز", ic!("cart_fill"), "خوراک", "خرید روزانه · ضروری", "−", 245_000u64, BLUE),
        ("دیروز", ic!("briefcase_fill"), "حقوق", "واریز به حساب ملت", "+", 28_000_000, GAIN),
        ("۱۸ آذر", ic!("car_fill"), "حمل‌ونقل", "تاکسی · نیمه‌ضروری", "−", 85_000, DEEP),
    ];
    for (i, (date, svg, name, sub, sign, amount, hue)) in groups.into_iter().enumerate() {
        let y = 386.0 + i as f32 * 98.0;
        c.text(date, 366.0, y + 10.0, 13.0, 800, rgb(MUTED), Right);
        c.card(16.0, y + 24.0, 358.0, 66.0, 22.0, 0.8);
        badge(c, 341.0, y + 57.0, 42.0, svg, hue);
        c.text(name, 310.0, y + 46.0, 15.0, 700, rgb(INK), Right);
        c.text(sub, 310.0, y + 69.0, 11.0, 500, rgb(MUTED), Right);
        c.text(&format!("{sign} {}", money(amount)), 32.0, y + 57.0, 15.0, 800, rgb(if sign == "+" { GAIN } else { INK }), Left);
    }
    cta(c, 693.0, "ثبت تراکنش", true);
    nav(c, 0);
}

fn record(c: &mut Canvas) {
    base(c);
    c.text("ثبت تراکنش", 195.0, 56.0, 17.0, 800, rgb(INK), Center);
    round_button(c, 344.0, 56.0, ic!("xmark"), Kind::Round);
    segmented(c, 85.0, 96.0, 220.0, 40.0, &["هزینه", "درآمد"], 0);

    let n = c.text(&money(245_000), 218.0, 184.0, 54.0, 800, rgb(INK), Center);
    c.text("تومان", 208.0 - n / 2.0, 193.0, 14.0, 500, rgb(MUTED), Right);
    c.text(&format!("{} تومان", words(245_000)), 195.0, 228.0, 13.0, 600, rgb(DEEP), Center);

    let cats = [("خوراک", ic!("cart_fill")), ("حمل‌ونقل", ic!("car_fill")), ("قبوض", ic!("doc_text_fill")), ("مسکن", ic!("house_fill")), ("بیشتر", ic!("ellipsis"))];
    for (i, (name, svg)) in cats.into_iter().enumerate() {
        let cx = 340.0 - i as f32 * 72.5;
        if i == 0 {
            c.shadow(cx - 27.0, 256.0, 54.0, 54.0, 27.0, 0.25);
            c.grad(cx - 27.0, 256.0, 54.0, 54.0, 27.0, 0x0a93a8, 0x057b86);
        } else {
            c.card(cx - 27.0, 256.0, 54.0, 54.0, 27.0, 0.8);
        }
        c.icon(svg, cx, 283.0, 24.0, rgb(if i == 0 { 0xffffff } else { DEEP }));
        c.text(name, cx, 327.0, 11.0, if i == 0 { 800 } else { 500 }, rgb(INK), Center);
    }

    c.card(16.0, 350.0, 358.0, 112.0, 24.0, 0.8);
    c.text("اهمیت", 354.0, 379.0, 14.0, 600, rgb(INK), Right);
    segmented(c, 30.0, 361.0, 254.0, 36.0, &["غیرضروری", "نیمه‌ضروری", "ضروری"], 2);
    c.rect(32.0, 406.0, 326.0, 0.75, 0.0, rgba(INK, 0.1));
    c.icon(ic!("calendar"), 344.0, 434.0, 19.0, rgb(DEEP));
    c.text("تاریخ", 326.0, 434.0, 14.0, 600, rgb(INK), Right);
    c.text("امروز، ۲۲ آذر", 52.0, 434.0, 14.0, 700, rgb(DEEP), Left);
    c.icon(ic!("chevron_left"), 36.0, 434.0, 13.0, rgb(MUTED));

    let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "000", "0", ""];
    for (i, k) in keys.iter().enumerate() {
        let x = 16.0 + (i % 3) as f32 * 121.0;
        let y = 478.0 + (i / 3) as f32 * 66.0;
        c.rect(x, y, 116.0, 60.0, 20.0, rgba(0xffffff, 0.72));
        if i == 11 {
            c.icon(ic!("delete_left"), x + 58.0, y + 30.0, 28.0, rgb(INK));
        } else {
            c.text(&fa(k), x + 58.0, y + 30.0, 26.0, 600, rgb(INK), Center);
        }
    }
    cta(c, 764.0, "ثبت هزینه", false);
}

fn insights(c: &mut Canvas) {
    base(c);
    c.text("تحلیل", 195.0, 56.0, 17.0, 800, rgb(INK), Center);
    round_button(c, 344.0, 56.0, ic!("chevron_right"), Kind::Round);
    segmented(c, 16.0, 92.0, 358.0, 40.0, &["این ماه", "۳ ماه", "۶ ماه", "یک سال", "دلخواه"], 0);

    // جریان نقدی: درآمد بالای خط، هزینه پایین خط.
    c.card(16.0, 148.0, 358.0, 228.0, 28.0, 0.75);
    c.text("درآمد و هزینه", 354.0, 172.0, 14.0, 800, rgb(INK), Right);
    for (x, label, col) in [(36.0, "هزینه", BLUE), (96.0, "درآمد", TURQ)] {
        c.rect(x, 168.0, 8.0, 8.0, 4.0, rgb(col));
        c.text(label, x + 13.0, 172.0, 11.0, 600, rgb(MUTED), Left);
    }
    let data = [("تیر", 0.62f32, 0.38f32), ("مرداد", 0.66, 0.5), ("شهریور", 0.64, 0.34), ("مهر", 0.8, 0.55), ("آبان", 0.78, 0.3), ("آذر", 1.0, 0.45)];
    c.rect(34.0, 281.0, 322.0, 0.75, 0.0, rgba(INK, 0.14));
    for (i, (month, income, spend)) in data.into_iter().enumerate() {
        let x = 325.0 - i as f32 * 56.0;
        c.rect(x, 279.0 - 84.0 * income, 20.0, 84.0 * income, 7.0, rgb(if i == 5 { 0x078f9b } else { 0x8ad8de }));
        c.rect(x, 284.0, 20.0, 84.0 * spend, 7.0, rgb(if i == 5 { BLUE } else { 0xa9cbf1 }));
        c.text(month, x + 10.0, 360.0, 10.0, if i == 5 { 800 } else { 500 }, rgb(MUTED), Center);
    }

    c.card(16.0, 390.0, 358.0, 252.0, 28.0, 0.8);
    c.text("هزینه بر اساس دسته", 354.0, 414.0, 14.0, 800, rgb(INK), Right);
    c.text(&format!("{} تومان", money(12_480_000)), 36.0, 414.0, 12.0, 700, rgb(MUTED), Left);
    let rows = [("خوراک", ic!("cart_fill"), 42u32, DEEP), ("حمل‌ونقل", ic!("car_fill"), 23, BLUE), ("مسکن", ic!("house_fill"), 18, 0x0a93a8), ("سایر", ic!("ellipsis"), 17, 0x5a7ea8)];
    for (i, (name, svg, p, hue)) in rows.into_iter().enumerate() {
        let y = 456.0 + i as f32 * 50.0;
        badge(c, 339.0, y, 38.0, svg, hue);
        c.text(name, 310.0, y - 9.0, 13.0, 700, rgb(INK), Right);
        c.text(&format!("{}٪", fa(p)), 36.0, y - 9.0, 13.0, 800, rgb(INK), Left);
        let w = 274.0;
        c.rect(36.0, y + 8.0, w, 7.0, 3.5, rgba(hue, 0.13));
        c.rect(36.0 + w * (1.0 - p as f32 / 100.0), y + 8.0, w * p as f32 / 100.0, 7.0, 3.5, rgb(hue));
    }

    c.text("میزان اهمیت خرج‌ها", 366.0, 664.0, 13.0, 800, rgb(MUTED), Right);
    for (i, (name, p, col)) in [("ضروری", 55u32, DEEP), ("نیمه‌ضروری", 27, BLUE), ("غیرضروری", 18, 0xa26100)].into_iter().enumerate() {
        let x = 260.0 - i as f32 * 122.0;
        c.card(x, 678.0, 114.0, 72.0, 20.0, 0.8);
        c.text(&format!("{}٪", fa(p)), x + 57.0, 703.0, 22.0, 800, rgb(col), Center);
        c.text(name, x + 57.0, 731.0, 11.0, 600, rgb(MUTED), Center);
    }
    nav(c, 0);
}

fn debts(c: &mut Canvas) {
    base(c);
    c.text("تعهدات", 366.0, 56.0, 22.0, 800, rgb(INK), Right);
    round_button(c, 46.0, 56.0, ic!("bell_fill"), Kind::Round);

    c.card(16.0, 96.0, 358.0, 108.0, 28.0, 0.7);
    c.rect(195.0, 120.0, 0.75, 60.0, 0.0, rgba(INK, 0.12));
    for (right, label, n, col) in [(350.0, "طلب شما", 3_500_000u64, GAIN), (171.0, "بدهی شما", 18_000_000, DUE)] {
        c.text(label, right, 124.0, 12.0, 600, rgb(MUTED), Right);
        c.text(&money(n), right, 154.0, 25.0, 800, rgb(col), Right);
        c.text("تومان", right, 180.0, 11.0, 500, rgb(MUTED), Right);
    }
    segmented(c, 16.0, 222.0, 358.0, 40.0, &["جاری", "تسویه‌شده", "همه"], 0);

    let items = [
        ("سررسیدگذشته", DUE, "سارا", "طلب · ۱۵ آذر، ۷ روز پیش", ic!("person_fill"), 3_500_000u64, 5_000_000u64, 0.3f32, "ثبت دریافت"),
        ("پیش رو", MUTED, "وام بانک", "قسط بعدی ۱ دی، ۹ روز دیگر", ic!("creditcard_fill"), 18_000_000, 30_000_000, 0.4, "ثبت پرداخت"),
    ];
    for (i, (section, sc, name, sub, svg, left, total, f, action)) in items.into_iter().enumerate() {
        let y = 280.0 + i as f32 * 198.0;
        c.text(section, 366.0, y + 10.0, 13.0, 800, rgb(sc), Right);
        c.card(16.0, y + 24.0, 358.0, 160.0, 26.0, 0.8);
        badge(c, 339.0, y + 60.0, 42.0, svg, if i == 0 { GAIN } else { BLUE });
        c.text(name, 308.0, y + 49.0, 16.0, 800, rgb(INK), Right);
        c.text(sub, 308.0, y + 73.0, 11.0, 500, rgb(if i == 0 { DUE } else { MUTED }), Right);
        c.text(&money(left), 36.0, y + 52.0, 19.0, 800, rgb(INK), Left);
        c.text("مانده", 36.0, y + 75.0, 11.0, 500, rgb(MUTED), Left);
        c.rect(36.0, y + 100.0, 318.0, 7.0, 3.5, rgba(TURQ, 0.14));
        c.rect(36.0 + 318.0 * (1.0 - f), y + 100.0, 318.0 * f, 7.0, 3.5, rgb(DEEP));
        c.text(&format!("{}٪ از {}", fa((f * 100.0).round() as u32), money(total)), 354.0, y + 144.0, 12.0, 500, rgb(MUTED), Right);
        c.rect(32.0, y + 122.0, 112.0, 44.0, 22.0, rgba(TURQ, 0.14));
        c.text(action, 88.0, y + 144.0, 13.0, 800, rgb(DEEP), Center);
    }
    cta(c, 693.0, "ثبت تعهد جدید", true);
    nav(c, 1);
}

fn settings(c: &mut Canvas) {
    base(c);
    c.text("تنظیمات", 366.0, 56.0, 22.0, 800, rgb(INK), Right);

    c.card(16.0, 92.0, 358.0, 96.0, 24.0, 0.8);
    c.icon(ic!("paintbrush_fill"), 344.0, 118.0, 18.0, rgb(DEEP));
    c.text("ظاهر برنامه", 326.0, 118.0, 14.0, 700, rgb(INK), Right);
    segmented(c, 30.0, 138.0, 330.0, 38.0, &["روشن", "تیره", "هماهنگ با دستگاه"], 0);

    let groups: [(&str, &[(&str, &str, &str, u32)]); 3] = [
        ("مدیریت", &[
            ("دسته‌بندی‌ها", ic!("tag_fill"), "", DEEP),
            ("ترتیب نمایش", ic!("sort_down"), "پرکاربردترین", BLUE),
            ("یادآورها", ic!("bell_fill"), "۱ فعال", 0x0a93a8),
        ]),
        ("داده‌ها", &[
            ("پشتیبان‌گیری", ic!("tray_arrow_up_fill"), "CSV", BLUE),
            ("بازیابی", ic!("tray_arrow_down_fill"), "", DEEP),
        ]),
        ("درباره", &[
            ("راهنما", ic!("question_circle_fill"), "", 0x0a93a8),
            ("امانت‌داری", ic!("lock_shield_fill"), "", DEEP),
            ("درباره‌ی پارا", ic!("info_circle_fill"), "", BLUE),
        ]),
    ];
    let mut y = 204.0;
    for (title, rows) in groups {
        c.text(title, 354.0, y + 8.0, 12.0, 800, rgb(MUTED), Right);
        y += 22.0;
        c.card(16.0, y, 358.0, rows.len() as f32 * 48.0, 22.0, 0.8);
        for (i, (name, svg, value, hue)) in rows.iter().enumerate() {
            let cy = y + 24.0 + i as f32 * 48.0;
            badge(c, 342.0, cy, 32.0, svg, *hue);
            c.text(name, 314.0, cy, 14.0, 600, rgb(INK), Right);
            c.icon(ic!("chevron_left"), 38.0, cy, 13.0, rgba(MUTED, 0.7));
            c.text(value, 54.0, cy, 12.0, 500, rgb(MUTED), Left);
            if i + 1 < rows.len() {
                c.rect(32.0, cy + 24.0, 282.0, 0.75, 0.0, rgba(INK, 0.08));
            }
        }
        y += rows.len() as f32 * 48.0 + 12.0;
    }
    nav(c, 2);
}


// ───────────────────────── پنل تنظیم شیشه ─────────────────────────

fn fnum(v: f32) -> String { fa(format!("{v:.2}")).replace('.', "٫") }

fn tabs(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, labels: &[&str], on: usize) {
    c.rect(x, y, w, h, h / 2.0, rgba(0xffffff, 0.45));
    let cell = (w - 6.0) / labels.len() as f32;
    for (i, l) in labels.iter().enumerate() {
        let cx = x + w - 3.0 - cell * (i as f32 + 1.0);
        if i == on {
            c.grad(cx, y + 3.0, cell, h - 6.0, (h - 6.0) / 2.0, 0x057b86, 0x078f9b);
        }
        c.text(l, cx + cell / 2.0, y + h / 2.0, 13.0, if i == on { 800 } else { 600 }, if i == on { rgb(0xffffff) } else { rgb(INK) }, Center);
    }
}

fn slider(c: &mut Canvas, x: f32, w: f32, y: f32, fa_name: &str, en_name: &str, value: &str, t: f32) {
    c.text(fa_name, x + w, y, 13.0, 800, rgb(INK), Right);
    c.text(en_name, x + w - 78.0, y + 1.0, 9.5, 500, rgb(MUTED), Right);
    c.text(value, x, y, 12.0, 800, rgb(DEEP), Left);
    let (ty, th) = (y + 22.0, 6.0);
    c.rect(x, ty, w, th, th / 2.0, rgba(DEEP, 0.14));
    let tx = x + w - w * t.clamp(0.0, 1.0);
    c.rect(tx, ty, x + w - tx, th, th / 2.0, rgb(0x0aa3b0));
    c.shadow(tx - 10.0, ty + th / 2.0 - 10.0, 20.0, 20.0, 10.0, 0.30);
    c.rect(tx - 10.0, ty + th / 2.0 - 10.0, 20.0, 20.0, 10.0, rgb(0xffffff));
    c.border(tx - 10.0, ty + th / 2.0 - 10.0, 20.0, 20.0, 10.0, rgba(DEEP, 0.25));
}

fn toggle(c: &mut Canvas, x: f32, cy: f32, on: bool) {
    let (w, h) = (48.0, 28.0);
    c.rect(x, cy - h / 2.0, w, h, h / 2.0, if on { rgb(0x0aa3b0) } else { rgba(INK, 0.16) });
    let kx = if on { x + w - h + 2.0 } else { x + 2.0 };
    c.shadow(kx, cy - h / 2.0 + 2.0, h - 4.0, h - 4.0, (h - 4.0) / 2.0, 0.25);
    c.rect(kx, cy - h / 2.0 + 2.0, h - 4.0, h - 4.0, (h - 4.0) / 2.0, rgb(0xffffff));
}

/// پنلِ شیشه‌ایِ تنظیم، روی صفحه‌ی دفتر مالی. مقدارها از همان تنظیمی می‌آیند که رندر می‌کند.
fn panel(c: &mut Canvas, tab: Tab) {
    let cfg = c.cfg.clone();
    let (x, y, w) = (12.0, 44.0, 366.0);
    let h = match tab { Tab::Glass => 412.0, Tab::Buttons => 440.0, Tab::Background => 308.0 };
    c.surface(Kind::Panel, x, y, w, h, 34.0, 0.88);

    c.rect(x + 14.0, y + 14.0, 40.0, 40.0, 20.0, rgba(0xffffff, 0.55));
    c.icon(ic!("xmark"), x + 34.0, y + 34.0, 18.0, rgb(INK));
    let idx = match tab { Tab::Glass => 0, Tab::Buttons => 1, Tab::Background => 2 };
    tabs(c, x + 64.0, y + 14.0, w - 78.0, 40.0, &["شیشه", "دکمه‌ها", "پس‌زمینه"], idx);

    let (ix, iw) = (x + 24.0, w - 48.0);
    match tab {
        Tab::Glass => {
            let rows = [
                ("شکست نور", "refraction", fnum(cfg.refraction), cfg.refraction),
                ("پهنای لبه", "depth", fa(cfg.depth.round() as u32), cfg.depth / 60.0),
                ("تجزیه‌ی رنگ", "dispersion", fnum(cfg.dispersion), cfg.dispersion),
                ("مات‌شدگی", "frost", fa(cfg.frost.round() as u32), cfg.frost / 40.0),
                ("برق لبه", "specular", fnum(cfg.specular), cfg.specular),
                ("پخش نور", "splay", fnum(cfg.splay), cfg.splay),
            ];
            for (i, (f, e, v, t)) in rows.iter().enumerate() {
                slider(c, ix, iw, y + 88.0 + i as f32 * 52.0, f, e, v, *t);
            }
        }
        Tab::Buttons => {
            c.text("کدام‌ها لیکوئید گلس باشند؟", x + w - 24.0, y + 84.0, 13.0, 700, rgb(MUTED), Right);
            let rows = [
                ("نوار پایین", cfg.nav),
                ("دکمه‌ی ثبت تراکنش", cfg.cta),
                ("دکمه‌ی تحلیل", cfg.analysis),
                ("دکمه‌ی جستجو", cfg.search),
                ("کارت خرج روزانه", cfg.daily),
                ("دکمه‌های گردِ دیگر", cfg.round),
                ("همه‌ی کارت‌ها", cfg.cards),
            ];
            for (i, (name, on)) in rows.iter().enumerate() {
                let cy = y + 122.0 + i as f32 * 44.0;
                c.text(name, x + w - 24.0, cy, 14.0, 700, rgb(INK), Right);
                toggle(c, x + 24.0, cy, *on);
            }
        }
        Tab::Background => {
            c.text("الگوی پس‌زمینه", x + w - 24.0, y + 84.0, 13.0, 700, rgb(MUTED), Right);
            for (i, (b, _, name)) in Bg::ALL.iter().enumerate() {
                let cy = y + 128.0 + i as f32 * 44.0;
                c.text(name, x + w - 24.0, cy, 14.0, 700, rgb(INK), Right);
                c.rect(x + 24.0, cy - 11.0, 22.0, 22.0, 11.0, rgba(DEEP, 0.14));
                if *b == cfg.bg {
                    c.rect(x + 24.0, cy - 11.0, 22.0, 22.0, 11.0, rgb(0x0aa3b0));
                    c.rect(x + 31.0, cy - 4.0, 8.0, 8.0, 4.0, rgb(0xffffff));
                }
            }
        }
    }
}
