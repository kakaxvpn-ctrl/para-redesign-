//! محتوای صفحه‌ها با داده‌ی نمونه. چیزی ذخیره نمی‌شود.
use crate::bg;
use crate::core::{fa, money, words};
use crate::paint::{rgb, rgba, Align::*, Canvas};
use crate::ui::Action;
use liquid_rust::Rect;
use tiny_skia::Pixmap;

macro_rules! ic {
    ($n:literal) => {
        include_str!(concat!("../assets/icons/", $n, ".svg"))
    };
}
pub(crate) use ic;

/// رنگ‌های حالت روشن و تیره.
#[derive(Clone, Copy)]
pub struct Th {
    pub ink: u32,
    pub muted: u32,
    pub deep: u32,
    pub turq: u32,
    pub blue: u32,
    pub gain: u32,
    pub due: u32,
    /// رنگ پایه‌ی زمینه‌های کم‌رنگ
    pub soft: u32,
    pub surface: u32,
    /// پرشده‌ی پررنگ با نوشته‌ی سفید
    pub solid: u32,
}

impl Th {
    pub fn of(dark: bool) -> Self {
        if dark {
            Self { ink: 0xeaf5f9, muted: 0x97b0bf, deep: 0x45d2dc, turq: 0x16c3cf, blue: 0x58a6f7, gain: 0x52d59c, due: 0xff877c, soft: 0x9fdcec, surface: 0x1d455e, solid: 0x087f8d }
        } else {
            Self { ink: 0x0c2436, muted: 0x5a7182, deep: 0x047783, turq: 0x0bb5c2, blue: 0x1470d8, gain: 0x08794c, due: 0xbe3a2f, soft: 0x0b5c74, surface: 0xffffff, solid: 0x047783 }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Book,
    Record,
    Insights,
    Debts,
    Settings,
}

/// انتخاب‌های کاربر در صفحه‌های نمونه.
pub struct Sample {
    pub amount: u64,
    pub kind: usize,
    pub cat: usize,
    pub importance: usize,
    pub range: usize,
    pub filter: usize,
}

impl Default for Sample {
    fn default() -> Self {
        Self { amount: 245_000, kind: 0, cat: 0, importance: 2, range: 0, filter: 0 }
    }
}

pub struct Doc<'a, 'b> {
    pub c: Canvas<'a>,
    pub back: &'b Pixmap,
    pub hits: &'b mut Vec<(Rect, Action)>,
    pub th: Th,
    /// مرکز عمودی سربرگ
    pub cy: f32,
    /// بالای دکمه‌ی اصلی در جای پیش‌فرض
    pub floor: f32,
}

impl Doc<'_, '_> {
    fn frost(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, white: f32) {
        self.c.frost(self.back, x, y, w, h, r, white);
    }
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, a: Action) {
        self.hits.push((Rect::new(x, y, w, h), a));
    }
    fn text(&mut self, s: &str, x: f32, y: f32, size: f32, weight: u16, col: u32, align: crate::paint::Align) -> f32 {
        self.c.text(s, x, y, size, weight, rgb(col), align)
    }
    pub fn round(&mut self, cx: f32, svg: &'static str, a: Action) {
        let cy = self.cy;
        self.frost(cx - 22.0, cy - 22.0, 44.0, 44.0, 22.0, 0.75);
        self.c.icon(svg, cx, cy, 20.0, rgb(self.th.deep));
        self.hit(cx - 22.0, cy - 22.0, 44.0, 44.0, a);
    }
    fn badge(&mut self, cx: f32, cy: f32, size: f32, svg: &'static str, hue: u32) {
        self.c.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.32, rgba(hue, 0.15));
        self.c.icon(svg, cx, cy, size * 0.52, rgb(hue));
    }
    fn segmented(&mut self, x: f32, y: f32, w: f32, h: f32, labels: &[&str], on: usize, action: fn(usize) -> Action) {
        let th = self.th;
        self.frost(x, y, w, h, h / 2.0, 0.8);
        self.c.rect(x, y, w, h, h / 2.0, rgba(th.soft, 0.09));
        let cell = (w - 6.0) / labels.len() as f32;
        for (i, l) in labels.iter().enumerate() {
            let cx = x + w - 3.0 - cell * (i as f32 + 1.0);
            if i == on {
                self.c.shadow(cx, y + 3.0, cell, h - 6.0, h / 2.0, 0.14);
                self.c.rect(cx, y + 3.0, cell, h - 6.0, h / 2.0, rgb(th.surface));
            }
            self.text(l, cx + cell / 2.0, y + h / 2.0, 13.0, if i == on { 800 } else { 500 }, if i == on { th.deep } else { th.muted }, Center);
            self.hit(cx, y, cell, h, action(i));
        }
    }

    pub fn book(&mut self) {
        let th = self.th;
        let o = self.cy - 56.0;
        self.text("آذر ۱۴۰۵", 366.0, self.cy, 22.0, 800, th.ink, Right);
        self.text("تراز ماه", 366.0, o + 110.0, 13.0, 600, th.muted, Right);
        let n = self.text(&money(15_520_000), 366.0, o + 146.0, 44.0, 800, th.ink, Right);
        self.text("تومان", 356.0 - n, o + 152.0, 14.0, 500, th.muted, Right);
        for (right, svg, label, amount, col) in [(366.0, ic!("arrow_down_left"), "درآمد", 28_000_000u64, th.gain), (188.0, ic!("arrow_up_right"), "هزینه", 12_480_000, th.blue)] {
            self.badge(right - 17.0, o + 204.0, 34.0, svg, col);
            self.text(label, right - 42.0, o + 194.0, 11.0, 500, th.muted, Right);
            self.text(&money(amount), right - 42.0, o + 214.0, 15.0, 800, th.ink, Right);
        }
        let groups = [
            ("امروز", ic!("cart_fill"), "خوراک", "خرید روزانه · ضروری", "−", 245_000u64, th.blue),
            ("دیروز", ic!("briefcase_fill"), "حقوق", "واریز به حساب ملت", "+", 28_000_000, th.gain),
            ("۱۸ آذر", ic!("car_fill"), "حمل‌ونقل", "تاکسی · نیمه‌ضروری", "−", 85_000, th.deep),
        ];
        for (i, (date, svg, name, sub, sign, amount, hue)) in groups.into_iter().enumerate() {
            let y = o + 386.0 + i as f32 * 98.0;
            if y + 90.0 > self.floor - 4.0 {
                break;
            }
            self.text(date, 366.0, y + 10.0, 13.0, 800, th.muted, Right);
            self.frost(16.0, y + 24.0, 358.0, 66.0, 22.0, 0.72);
            self.badge(341.0, y + 57.0, 42.0, svg, hue);
            self.text(name, 310.0, y + 46.0, 15.0, 700, th.ink, Right);
            self.text(sub, 310.0, y + 69.0, 11.0, 500, th.muted, Right);
            self.text(&format!("{sign} {}", money(amount)), 32.0, y + 57.0, 15.0, 800, if sign == "+" { th.gain } else { th.ink }, Left);
        }
    }

    /// `cta_y` بالای دکمه‌ی ثبت است تا صفحه‌کلید در فضای باقی‌مانده جا شود.
    pub fn record(&mut self, s: &Sample, cta_y: f32) {
        let th = self.th;
        let (cy, o) = (self.cy, self.cy - 56.0);
        self.text("ثبت تراکنش", 195.0, cy, 17.0, 800, th.ink, Center);
        self.round(344.0, ic!("xmark"), Action::Back);
        self.segmented(85.0, o + 90.0, 220.0, 40.0, &["هزینه", "درآمد"], s.kind, Action::Kind);
        let n = self.text(&money(s.amount), 218.0, o + 170.0, 50.0, 800, th.ink, Center);
        self.text("تومان", 208.0 - n / 2.0, o + 179.0, 14.0, 500, th.muted, Right);
        if s.amount > 0 {
            self.text(&format!("{} تومان", words(s.amount)), 195.0, o + 212.0, 12.0, 600, th.deep, Center);
        }
        let cats = [("خوراک", ic!("cart_fill")), ("حمل‌ونقل", ic!("car_fill")), ("قبوض", ic!("doc_text_fill")), ("مسکن", ic!("house_fill")), ("بیشتر", ic!("ellipsis"))];
        for (i, (name, svg)) in cats.into_iter().enumerate() {
            let cx = 340.0 - i as f32 * 72.5;
            let on = i == s.cat;
            if on {
                self.c.shadow(cx - 27.0, o + 236.0, 54.0, 54.0, 27.0, 0.25);
                self.c.rect(cx - 27.0, o + 236.0, 54.0, 54.0, 27.0, rgb(th.solid));
            } else {
                self.frost(cx - 27.0, o + 236.0, 54.0, 54.0, 27.0, 0.8);
            }
            self.c.icon(svg, cx, o + 263.0, 24.0, rgb(if on { 0xffffff } else { th.deep }));
            self.text(name, cx, o + 305.0, 11.0, if on { 800 } else { 500 }, th.ink, Center);
            self.hit(cx - 30.0, o + 232.0, 60.0, 84.0, Action::Cat(i));
        }
        self.frost(16.0, o + 326.0, 358.0, 108.0, 24.0, 0.8);
        self.text("اهمیت", 354.0, o + 354.0, 14.0, 600, th.ink, Right);
        self.segmented(30.0, o + 336.0, 254.0, 36.0, &["غیرضروری", "نیمه‌ضروری", "ضروری"], s.importance, Action::Importance);
        self.c.rect(32.0, o + 381.0, 326.0, 0.75, 0.0, rgba(th.ink, 0.1));
        self.c.icon(ic!("calendar"), 344.0, o + 408.0, 19.0, rgb(th.deep));
        self.text("تاریخ", 326.0, o + 408.0, 14.0, 600, th.ink, Right);
        self.text("امروز، ۲۲ آذر", 40.0, o + 408.0, 14.0, 700, th.deep, Left);

        let y0 = o + 444.0;
        let row = ((cta_y.max(y0 + 160.0) - 8.0 - y0) / 4.0).min(66.0);
        // ۱۰ یعنی «۰۰۰» و ۱۱ یعنی پاک‌کن.
        let keys: [(u8, &str); 12] = [(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (6, "6"), (7, "7"), (8, "8"), (9, "9"), (10, "000"), (0, "0"), (11, "")];
        for (i, (code, label)) in keys.into_iter().enumerate() {
            let x = 16.0 + (i % 3) as f32 * 121.0;
            let y = y0 + (i / 3) as f32 * row;
            let h = row - 6.0;
            self.c.rect(x, y, 116.0, h, h / 3.0, rgba(th.surface, 0.88));
            if code == 11 {
                self.c.icon(ic!("delete_left"), x + 58.0, y + h / 2.0, 26.0, rgb(th.ink));
            } else {
                self.text(&fa(label), x + 58.0, y + h / 2.0, 24.0, 600, th.ink, Center);
            }
            self.hit(x, y, 116.0, h, Action::Key(code));
        }
    }

    pub fn insights(&mut self, s: &Sample) {
        let th = self.th;
        let (cy, o) = (self.cy, self.cy - 56.0);
        self.text("تحلیل", 195.0, cy, 17.0, 800, th.ink, Center);
        self.round(344.0, ic!("chevron_right"), Action::Back);
        self.segmented(16.0, o + 92.0, 358.0, 40.0, &["این ماه", "۳ ماه", "۶ ماه", "یک سال", "دلخواه"], s.range, Action::Range);

        self.frost(16.0, o + 144.0, 358.0, 222.0, 28.0, 0.75);
        self.text("درآمد و هزینه", 354.0, o + 168.0, 14.0, 800, th.ink, Right);
        for (x, label, col) in [(36.0, "هزینه", th.blue), (96.0, "درآمد", th.turq)] {
            self.c.rect(x, o + 164.0, 8.0, 8.0, 4.0, rgb(col));
            self.text(label, x + 13.0, o + 168.0, 11.0, 600, th.muted, Left);
        }
        let data = [("تیر", 0.62f32, 0.38f32), ("مرداد", 0.66, 0.5), ("شهریور", 0.64, 0.34), ("مهر", 0.8, 0.55), ("آبان", 0.78, 0.3), ("آذر", 1.0, 0.45)];
        self.c.rect(34.0, o + 274.0, 322.0, 0.75, 0.0, rgba(th.ink, 0.14));
        for (i, (month, income, spend)) in data.into_iter().enumerate() {
            let x = 325.0 - i as f32 * 56.0;
            let now = i == 5;
            self.c.rect(x, o + 272.0 - 80.0 * income, 20.0, 80.0 * income, 7.0, rgba(th.turq, if now { 1.0 } else { 0.45 }));
            self.c.rect(x, o + 277.0, 20.0, 80.0 * spend, 7.0, rgba(th.blue, if now { 1.0 } else { 0.4 }));
            self.text(month, x + 10.0, o + 350.0, 10.0, if now { 800 } else { 500 }, th.muted, Center);
        }

        self.frost(16.0, o + 378.0, 358.0, 224.0, 28.0, 0.8);
        self.text("هزینه بر اساس دسته", 354.0, o + 402.0, 14.0, 800, th.ink, Right);
        self.text(&format!("{} تومان", money(12_480_000)), 36.0, o + 402.0, 12.0, 700, th.muted, Left);
        let rows = [("خوراک", ic!("cart_fill"), 42u32, th.deep), ("حمل‌ونقل", ic!("car_fill"), 23, th.blue), ("مسکن", ic!("house_fill"), 18, th.turq), ("سایر", ic!("ellipsis"), 17, th.muted)];
        for (i, (name, svg, p, hue)) in rows.into_iter().enumerate() {
            let y = o + 444.0 + i as f32 * 43.0;
            self.badge(339.0, y, 34.0, svg, hue);
            self.text(name, 312.0, y - 9.0, 13.0, 700, th.ink, Right);
            self.text(&format!("{}٪", fa(p)), 36.0, y - 9.0, 13.0, 800, th.ink, Left);
            self.c.rect(36.0, y + 7.0, 276.0, 7.0, 3.5, rgba(hue, 0.15));
            self.c.rect(312.0 - 2.76 * p as f32, y + 7.0, 2.76 * p as f32, 7.0, 3.5, rgb(hue));
        }
        for (i, (name, p, col)) in [("ضروری", 55u32, th.deep), ("نیمه‌ضروری", 27, th.blue), ("غیرضروری", 18, th.muted)].into_iter().enumerate() {
            let x = 260.0 - i as f32 * 122.0;
            self.frost(x, o + 612.0, 114.0, 66.0, 20.0, 0.8);
            self.text(&format!("{}٪", fa(p)), x + 57.0, o + 635.0, 21.0, 800, col, Center);
            self.text(name, x + 57.0, o + 661.0, 11.0, 600, th.muted, Center);
        }
    }

    pub fn debts(&mut self, s: &Sample) {
        let th = self.th;
        let (cy, o) = (self.cy, self.cy - 56.0);
        self.text("تعهدات", 366.0, cy, 22.0, 800, th.ink, Right);
        self.round(98.0, ic!("bell_fill"), Action::Soon);
        self.frost(16.0, o + 96.0, 358.0, 108.0, 28.0, 0.7);
        self.c.rect(195.0, o + 120.0, 0.75, 60.0, 0.0, rgba(th.ink, 0.12));
        for (right, label, n, col) in [(350.0, "طلب شما", 3_500_000u64, th.gain), (171.0, "بدهی شما", 18_000_000, th.due)] {
            self.text(label, right, o + 124.0, 12.0, 600, th.muted, Right);
            self.text(&money(n), right, o + 154.0, 25.0, 800, col, Right);
            self.text("تومان", right, o + 180.0, 11.0, 500, th.muted, Right);
        }
        self.segmented(16.0, o + 222.0, 358.0, 40.0, &["جاری", "تسویه‌شده", "همه"], s.filter, Action::Filter);
        if s.filter == 1 {
            self.text("هنوز تعهد تسویه‌شده‌ای ندارید", 195.0, o + 360.0, 14.0, 600, th.muted, Center);
            return;
        }
        let items = [
            ("سررسیدگذشته", th.due, "سارا", "طلب · ۱۵ آذر، ۷ روز پیش", ic!("person_fill"), 3_500_000u64, 5_000_000u64, 0.3f32, "ثبت دریافت"),
            ("پیش رو", th.muted, "وام بانک", "قسط بعدی ۱ دی، ۹ روز دیگر", ic!("creditcard_fill"), 18_000_000, 30_000_000, 0.4, "ثبت پرداخت"),
        ];
        for (i, (section, sc, name, sub, svg, left, total, f, action)) in items.into_iter().enumerate() {
            let y = o + 276.0 + i as f32 * 190.0;
            self.text(section, 366.0, y + 10.0, 13.0, 800, sc, Right);
            self.frost(16.0, y + 24.0, 358.0, 156.0, 26.0, 0.8);
            self.badge(339.0, y + 60.0, 42.0, svg, if i == 0 { th.gain } else { th.blue });
            self.text(name, 308.0, y + 49.0, 16.0, 800, th.ink, Right);
            self.text(sub, 308.0, y + 73.0, 11.0, 500, if i == 0 { th.due } else { th.muted }, Right);
            self.text(&money(left), 36.0, y + 52.0, 19.0, 800, th.ink, Left);
            self.text("مانده", 36.0, y + 75.0, 11.0, 500, th.muted, Left);
            self.c.rect(36.0, y + 100.0, 318.0, 7.0, 3.5, rgba(th.turq, 0.16));
            self.c.rect(36.0 + 318.0 * (1.0 - f), y + 100.0, 318.0 * f, 7.0, 3.5, rgb(th.deep));
            self.text(&format!("{}٪ از {}", fa((f * 100.0).round() as u32), money(total)), 354.0, y + 142.0, 12.0, 500, th.muted, Right);
            self.c.rect(32.0, y + 122.0, 112.0, 44.0, 22.0, rgba(th.turq, 0.16));
            self.text(action, 88.0, y + 144.0, 13.0, 800, th.deep, Center);
            self.hit(32.0, y + 122.0, 112.0, 44.0, Action::Soon);
        }
    }

    pub fn settings(&mut self, dark: bool) {
        let th = self.th;
        let (cy, o) = (self.cy, self.cy - 56.0);
        self.text("تنظیمات", 366.0, cy, 22.0, 800, th.ink, Right);
        self.frost(16.0, o + 92.0, 358.0, 96.0, 24.0, 0.8);
        self.c.icon(if dark { ic!("moon_fill") } else { ic!("sun_max_fill") }, 344.0, o + 118.0, 18.0, rgb(th.deep));
        self.text("ظاهر برنامه", 326.0, o + 118.0, 14.0, 700, th.ink, Right);
        self.segmented(30.0, o + 138.0, 330.0, 38.0, &["روشن", "تیره"], dark as usize, Action::Theme);
        let groups: [(&str, &[(&str, &'static str, &str, u32)]); 3] = [
            ("مدیریت", &[("دسته‌بندی‌ها", ic!("tag_fill"), "", th.deep), ("ترتیب نمایش", ic!("sort_down"), "پرکاربردترین", th.blue), ("یادآورها", ic!("bell_fill"), "۱ فعال", th.turq)]),
            ("داده‌ها", &[("پشتیبان‌گیری", ic!("tray_arrow_up_fill"), "CSV", th.blue), ("بازیابی", ic!("tray_arrow_down_fill"), "", th.deep)]),
            ("درباره", &[("راهنما", ic!("question_circle_fill"), "", th.turq), ("امانت‌داری", ic!("lock_shield_fill"), "", th.deep), ("درباره‌ی پارا", ic!("info_circle_fill"), "", th.blue)]),
        ];
        let mut y = o + 200.0;
        for (title, rows) in groups {
            self.text(title, 354.0, y + 8.0, 12.0, 800, th.muted, Right);
            y += 22.0;
            self.frost(16.0, y, 358.0, rows.len() as f32 * 48.0, 22.0, 0.8);
            for (i, (name, svg, value, hue)) in rows.iter().enumerate() {
                let cy = y + 24.0 + i as f32 * 48.0;
                self.badge(342.0, cy, 32.0, svg, *hue);
                self.text(name, 314.0, cy, 14.0, 600, th.ink, Right);
                self.c.icon(ic!("chevron_left"), 38.0, cy, 13.0, rgba(th.muted, 0.7));
                self.text(value, 54.0, cy, 12.0, 500, th.muted, Left);
                self.hit(16.0, cy - 24.0, 358.0, 48.0, Action::Soon);
                if i + 1 < rows.len() {
                    self.c.rect(32.0, cy + 24.0, 282.0, 0.75, 0.0, rgba(th.ink, 0.09));
                }
            }
            y += rows.len() as f32 * 48.0 + 12.0;
        }
    }
}

/// نمودار خرج روزانه داخل کارت؛ با اندازه‌ی کارت کش می‌آید.
pub fn card(c: &mut Canvas, f: Rect, th: Th, glass: bool) {
    let k = f.height / 128.0;
    c.text("خرج روزانه", f.x + f.width - 20.0, f.y + 22.0 * k, 13.0, 800, rgb(th.ink), Right);
    c.text("امروز ۲۴۵٬۰۰۰", f.x + 20.0, f.y + 22.0 * k, 12.0, 700, rgb(th.deep), Left);
    let step = (f.width - 42.0) / 29.0;
    for day in 1..=30usize {
        let x = f.x + f.width - 24.0 - (day - 1) as f32 * step;
        let (h, col) = match bg::DAILY.get(day - 1) {
            Some(v) => ((8.0 + 46.0 * v) * k, if day == 22 { rgb(th.deep) } else { rgba(th.turq, if glass { 0.8 } else { 0.55 }) }),
            None => (5.0, rgba(th.soft, 0.18)),
        };
        c.rect(x, f.y + 98.0 * k - h, step * 0.6, h, step * 0.3, col);
        if [1, 8, 15, 22, 30].contains(&day) {
            c.text(&fa(day), x + step * 0.3, f.y + 113.0 * k, 10.0, 600, rgb(th.muted), Center);
        }
    }
}
