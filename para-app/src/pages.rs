//! صفحه‌های برنامه. هر صفحه با داده‌ی واقعی کشیده می‌شود و ناحیه‌های لمسی را ثبت می‌کند.
use crate::bg;
use crate::core::{date_text, day_month, fa, from_jalali, money, month_len, to_jalali, weekday, words, MONTHS, WEEK};
use crate::paint::{rgb, rgba, Align, Align::*, Canvas};
use crate::store::{month_span, Data, Tx};
use crate::ui::Action;
use liquid_rust::Rect;

macro_rules! ic {
    ($n:literal) => {
        include_str!(concat!("../assets/icons/", $n, ".svg"))
    };
}
pub(crate) use ic;

/// آیکون‌هایی که برای دسته‌بندی می‌شود برگزید.
pub const ICONS: [&str; 16] = [
    ic!("bag_fill"), ic!("car_fill"), ic!("cart_fill"), ic!("briefcase_fill"), ic!("doc_text_fill"), ic!("creditcard_fill"), ic!("house_fill"), ic!("tag_fill"),
    ic!("ellipsis"), ic!("heart_fill"), ic!("gift_fill"), ic!("gamecontroller_fill"), ic!("airplane"), ic!("bolt_fill"), ic!("tram_fill"), ic!("person_fill"),
];
pub const IMP: [&str; 3] = ["غیرضروری", "نیمه‌ضروری", "ضروری"];

/// رنگ‌های حالت روشن و تیره.
pub const TINTS: [u32; 16] = [0xff9500, 0x007aff, 0xff3b30, 0x34c759, 0xaf52de, 0xff2d55, 0x5ac8fa, 0x8e8e93, 0xffcc00, 0x30b0c7, 0x5856d6, 0xa2845e, 0xff6482, 0x32ade6, 0x00c7be, 0xbf5af2];

#[derive(Clone, Copy)]
pub struct Th {
    pub ink: u32,
    pub muted: u32,
    pub deep: u32,
    pub turq: u32,
    pub blue: u32,
    pub gain: u32,
    pub due: u32,
    pub soft: u32,
    pub surface: u32,
    pub solid: u32,
}

static PALETTE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// ۰ فیروزه‌ای و آبی، ۱ نقره‌ای و سفید
pub fn set_palette(p: usize) {
    PALETTE.store(p, std::sync::atomic::Ordering::Relaxed);
}
pub fn palette() -> usize {
    PALETTE.load(std::sync::atomic::Ordering::Relaxed)
}

impl Th {
    pub fn of(dark: bool) -> Self {
        if palette() == 3 {
            return if dark {
                Self { ink: 0xf1ead9, muted: 0xa49b85, deep: 0x6fcf9f, turq: 0x4fb88a, blue: 0xe0795a, gain: 0x6fcf9f, due: 0xff8a7a, soft: 0xc9bfa6, surface: 0x1d1b14, solid: 0x2f8f6a }
            } else {
                Self { ink: 0x1c1a14, muted: 0x6b6455, deep: 0x0b5d45, turq: 0x0e7a5c, blue: 0xa8401f, gain: 0x0b6b4d, due: 0xb3261e, soft: 0x8a7f66, surface: 0xfffdf6, solid: 0x0b5d45 }
            };
        }
        if palette() == 2 {
            return if dark {
                Self { ink: 0xffffff, muted: 0x9b9ba1, deep: 0x0a84ff, turq: 0x64d2ff, blue: 0x0a84ff, gain: 0x32d74b, due: 0xff6961, soft: 0x767680, surface: 0x1c1c1e, solid: 0x0a84ff }
            } else {
                Self { ink: 0x000000, muted: 0x6c6c70, deep: 0x0062cc, turq: 0x5ac8fa, blue: 0x007aff, gain: 0x1e8e3e, due: 0xd70015, soft: 0x767680, surface: 0xffffff, solid: 0x007aff }
            };
        }
        if palette() == 1 {
            return if dark {
                Self { ink: 0xeef1f4, muted: 0xa3adb7, deep: 0xc4ccd4, turq: 0x9aa6b2, blue: 0x8190a0, gain: 0x6fcf9f, due: 0xff8f84, soft: 0xcdd5dd, surface: 0x2a323a, solid: 0x56626e }
            } else {
                Self { ink: 0x1d252d, muted: 0x66717c, deep: 0x3f4c59, turq: 0x8e9ba8, blue: 0x5f6d7b, gain: 0x2f7a5a, due: 0xb04a40, soft: 0x3b4753, surface: 0xffffff, solid: 0x46525e }
            };
        }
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
    Debts,
    Settings,
    Insights,
    Search,
    Record,
    DebtForm,
    Pay,
    Cats,
    CatForm,
    PickCat,
    Date,
    Text,
    Budgets,
    Goals,
    Recs,
    Loan,
    Amount,
    Info(u8),
}

impl Page {
    pub fn is_tab(self) -> bool {
        matches!(self, Page::Book | Page::Debts | Page::Settings)
    }
    /// صفحه‌هایی که فهرست پیمایشی دارند
    pub fn scrolls(self) -> bool {
        matches!(self, Page::Book | Page::Debts | Page::Settings | Page::Insights | Page::Search | Page::Cats | Page::PickCat | Page::Budgets | Page::Goals | Page::Recs | Page::Loan | Page::Info(_))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Note,
    DebtName,
    CatName,
    Search,
    GoalName,
}

#[derive(Clone, Default)]
pub struct Draft {
    pub id: Option<u32>,
    pub income: bool,
    pub amount: u64,
    pub cat: u32,
    pub imp: u8,
    pub day: i32,
    pub note: String,
}

#[derive(Clone, Default)]
pub struct DebtDraft {
    pub owed_to_me: bool,
    pub name: String,
    pub amount: u64,
    pub due: i32,
    pub count: u32,
}

#[derive(Clone, Default)]
pub struct CatDraft {
    pub id: Option<u32>,
    pub name: String,
    pub icon: usize,
    pub income: bool,
}

/// وضعیت صفحه‌ها (انتخاب‌ها و پیش‌نویس‌ها).
pub struct St {
    pub today: i32,
    pub jy: i32,
    pub jm: i32,
    pub range: usize,
    pub filter: usize,
    pub draft: Draft,
    pub debt: DebtDraft,
    pub pay_id: u32,
    pub pay_amount: u64,
    pub cat: CatDraft,
    pub cat_income: bool,
    pub text: String,
    pub text_target: Target,
    pub digits: bool,
    pub query: String,
    pub date_for_debt: bool,
    pub date_y: i32,
    pub date_m: i32,
    pub armed: Option<Action>,
    pub fps_on: bool,
    pub amt: AmtCtx,
    /// مبلغ وام، سود سالانه (درصد)، مدت (ماه)
    pub loan: [u64; 3],
    /// صفحه‌ی ثبت برای ساختن تراکنش تکرارشونده است
    pub rec_mode: bool,
}

/// زمینه‌ی صفحه‌ی ورود عدد: ۰ سقف بودجه، ۱ واریز به هدف، ۲ مبلغ هدف تازه، ۳ تا ۵ مقدارهای وام
#[derive(Clone, Default)]
pub struct AmtCtx {
    pub kind: u8,
    pub id: u32,
    pub title: String,
    pub sub: String,
}

pub struct Doc<'a> {
    pub c: Canvas<'a>,
    pub hits: &'a mut Vec<(Rect, Action)>,
    pub th: Th,
    pub d: &'a Data,
    pub s: &'a St,
    /// جابه‌جایی عمودی محتوا و بازه‌ی دیدنی صفحه
    pub oy: f32,
    pub lo: f32,
    pub hi: f32,
    /// پیشرفت انیمیشن ورود، ۰ تا ۱
    pub k: f32,
    pub cy: f32,
    pub view_h: f32,
    pub bottom: f32,
    /// پایان محتوای پیمایشی
    pub end: f32,
}

impl Doc<'_> {
    fn on(&self, y: f32, h: f32) -> bool {
        y + self.oy + h >= self.lo && y + self.oy <= self.hi
    }
    fn text(&mut self, s: &str, x: f32, y: f32, size: f32, weight: u16, col: u32, align: Align) -> f32 {
        if !self.on(y - 24.0, 48.0) {
            return 0.0;
        }
        self.c.text(s, x, y + self.oy, size, weight, rgb(col), align)
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, col: tiny_skia::Color) {
        if self.on(y, h) {
            self.c.rect(x, y + self.oy, w, h, r, col);
        }
    }
    fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let r = if palette() == 3 { r.min(6.0) } else if palette() == 2 { r.min(h / 2.0).min(18.0) } else { r };
        if self.on(y - 20.0, h + 40.0) {
            self.c.card(x, y + self.oy, w, h, r, if self.th.surface == 0xffffff { 0.84 } else { 0.9 });
        }
    }
    fn icon(&mut self, svg: &'static str, cx: f32, cy: f32, size: f32, col: tiny_skia::Color) {
        if self.on(cy - size, size * 2.0) {
            self.c.icon(svg, cx, cy + self.oy, size, col);
        }
    }
    /// ناحیه‌ی لمسی؛ بیرون از بازه‌ی دیدنی بریده می‌شود.
    fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, a: Action) {
        let (top, bot) = ((y + self.oy).max(self.lo), (y + self.oy + h).min(self.hi));
        if bot > top {
            self.hits.push((Rect::new(x, top, w, bot - top), a));
        }
    }
    /// خط باریک افقی (خط‌کشی دفتر)
    fn rule(&mut self, x: f32, y: f32, w: f32, thick: f32, alpha: f32) {
        let ink = self.th.ink;
        self.rect(x, y, w, thick, 0.0, rgba(ink, alpha));
    }
    fn badge(&mut self, cx: f32, cy: f32, size: f32, svg: &'static str, hue: u32) {
        if palette() == 3 {
            // مهرِ دفتر: قاب نازک و آیکون هم‌رنگ
            let hue = if hue == 0xffffff { self.th.ink } else { hue };
            self.rect(cx - size / 2.0, cy - size / 2.0, size, size, 6.0, rgba(hue, 0.10));
            if self.on(cy - size, size * 2.0) {
                self.c.border(cx - size / 2.0, cy - size / 2.0 + self.oy, size, size, 6.0, rgba(hue, 0.7));
            }
            self.icon(svg, cx, cy, size * 0.52, rgb(hue));
            return;
        }
        if palette() == 2 {
            self.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.26, rgb(hue));
            self.icon(svg, cx, cy, size * 0.56, rgb(0xffffff));
            return;
        }
        self.rect(cx - size / 2.0, cy - size / 2.0, size, size, size * 0.32, rgba(hue, 0.15));
        self.icon(svg, cx, cy, size * 0.52, rgb(hue));
    }
    fn ease(&self) -> f32 {
        crate::motion::grow(self.k)
    }

    /// دکمه‌ی گرد کوچک
    pub fn round(&mut self, cx: f32, svg: &'static str, a: Action) {
        let cy = self.cy;
        if palette() == 3 {
            self.c.card(cx - 19.0, cy - 19.0, 38.0, 38.0, 8.0, 1.0);
            self.c.icon(svg, cx, cy, 18.0, rgb(self.th.ink));
            self.hits.push((Rect::new(cx - 24.0, cy - 24.0, 48.0, 48.0), a));
            return;
        }
        if palette() == 2 {
            self.c.rect(cx - 18.0, cy - 18.0, 36.0, 36.0, 18.0, rgba(0x767680, 0.14));
            self.c.icon(svg, cx, cy, 18.0, rgb(self.th.blue));
            self.hits.push((Rect::new(cx - 24.0, cy - 24.0, 48.0, 48.0), a));
            return;
        }
        self.c.card(cx - 22.0, cy - 22.0, 44.0, 44.0, 22.0, 0.85);
        self.c.icon(svg, cx, cy, 20.0, rgb(self.th.deep));
        self.hits.push((Rect::new(cx - 24.0, cy - 24.0, 48.0, 48.0), a));
    }
    fn small(&mut self, cx: f32, cy: f32, svg: &'static str, a: Action) {
        if palette() == 3 {
            if self.on(cy - 20.0, 40.0) {
                self.c.card(cx - 17.0, cy - 17.0 + self.oy, 34.0, 34.0, 8.0, 1.0);
            }
            self.icon(svg, cx, cy, 16.0, rgb(self.th.ink));
            self.hit(cx - 22.0, cy - 22.0, 44.0, 44.0, a);
            return;
        }
        self.rect(cx - 18.0, cy - 18.0, 36.0, 36.0, 18.0, rgba(self.th.soft, 0.1));
        self.icon(svg, cx, cy, 17.0, rgb(self.th.ink));
        self.hit(cx - 22.0, cy - 22.0, 44.0, 44.0, a);
    }
    fn segmented(&mut self, x: f32, y: f32, w: f32, h: f32, labels: &[&str], on: usize, action: fn(usize) -> Action) {
        let th = self.th;
        if palette() == 3 {
            // زبانه‌های دفتر: خط‌کش پایین و زیرخطِ ضخیم برای انتخاب‌شده
            self.rule(x, y + h - 1.0, w, 1.0, 0.25);
            let cell = w / labels.len() as f32;
            for (i, l) in labels.iter().enumerate() {
                let cx = x + w - cell * (i as f32 + 1.0);
                self.text(l, cx + cell / 2.0, y + h / 2.0 - 2.0, 14.0, if i == on { 800 } else { 600 }, if i == on { th.ink } else { th.muted }, Center);
                if i == on {
                    self.rect(cx + cell * 0.18, y + h - 3.0, cell * 0.64, 3.0, 1.5, rgb(th.solid));
                }
                self.hit(cx, y, cell, h, action(i));
            }
            return;
        }
        if palette() == 2 {
            self.rect(x, y, w, h, 9.0, rgba(0x767680, 0.14));
            let cell = (w - 4.0) / labels.len() as f32;
            for (i, l) in labels.iter().enumerate() {
                let cx = x + w - 2.0 - cell * (i as f32 + 1.0);
                if i == on {
                    self.rect(cx, y + 2.0, cell, h - 4.0, 7.0, if self.c.dark { rgb(0x636366) } else { rgb(0xffffff) });
                }
                self.text(l, cx + cell / 2.0, y + h / 2.0, 13.0, if i == on { 800 } else { 600 }, th.ink, Center);
                self.hit(cx, y, cell, h, action(i));
            }
            return;
        }
        self.card(x, y, w, h, h / 2.0);
        self.rect(x, y, w, h, h / 2.0, rgba(th.soft, 0.07));
        let cell = (w - 6.0) / labels.len() as f32;
        for (i, l) in labels.iter().enumerate() {
            let cx = x + w - 3.0 - cell * (i as f32 + 1.0);
            if i == on {
                self.rect(cx, y + 3.0, cell, h - 6.0, (h - 6.0) / 2.0, rgb(th.solid));
            }
            self.text(l, cx + cell / 2.0, y + h / 2.0, 13.0, if i == on { 800 } else { 500 }, if i == on { 0xffffff } else { th.muted }, Center);
            self.hit(cx, y, cell, h, action(i));
        }
    }
    pub fn header(&mut self, title: &str, back: bool) {
        let th = self.th;
        if palette() == 3 {
            // سرصفحه‌ی دفتر: عنوان درشت و خط دوتایی زیرش
            if back {
                self.text(title, 195.0, self.cy - 2.0, 19.0, 800, th.ink, Center);
                self.round(344.0, ic!("chevron_right"), Action::Back);
            } else {
                self.text(title, 366.0, self.cy - 2.0, 32.0, 800, th.ink, Right);
            }
            self.rule(24.0, self.cy + 26.0, 342.0, 2.0, 0.85);
            self.rule(24.0, self.cy + 31.0, 342.0, 0.75, 0.5);
            self.round(46.0, ic!("paintbrush_fill"), Action::Tune);
            return;
        }
        if back {
            self.text(title, 195.0, self.cy, 17.0, 800, th.ink, Center);
            self.round(344.0, ic!("chevron_right"), Action::Back);
        } else {
            self.text(title, 366.0, self.cy + if palette() == 2 { 4.0 } else { 0.0 }, if palette() == 2 { 30.0 } else { 22.0 }, 800, th.ink, Right);
        }
        self.round(46.0, ic!("paintbrush_fill"), Action::Tune);
    }
    fn amount_block(&mut self, y: f32, amount: u64, size: f32) {
        let th = self.th;
        let w = self.text(&money(amount), 218.0, y, size, 800, th.ink, Center);
        self.text("تومان", 208.0 - w / 2.0, y + 8.0, 14.0, 500, th.muted, Right);
        if amount > 0 {
            self.text(&format!("{} تومان", words(amount)), 195.0, y + size * 0.62, 12.0, 600, th.deep, Center);
        }
    }
    /// صفحه‌کلید عددی؛ ۱۰ یعنی «۰۰۰» و ۱۱ پاک‌کن.
    fn keypad(&mut self, y0: f32, row: f32) {
        let th = self.th;
        let keys: [(u8, &str); 12] = [(1, "1"), (2, "2"), (3, "3"), (4, "4"), (5, "5"), (6, "6"), (7, "7"), (8, "8"), (9, "9"), (10, "000"), (0, "0"), (11, "")];
        for (i, (code, label)) in keys.into_iter().enumerate() {
            let (x, y, h) = (16.0 + (i % 3) as f32 * 121.0, y0 + (i / 3) as f32 * row, row - 6.0);
            self.c.card(x, y, 116.0, h, h / 3.0, 0.88);
            if code == 11 {
                self.c.icon(ic!("delete_left"), x + 58.0, y + h / 2.0, 24.0, rgb(th.ink));
            } else {
                self.c.text(&fa(label), x + 58.0, y + h / 2.0, 23.0, 600, rgb(th.ink), Center);
            }
            self.hits.push((Rect::new(x, y, 116.0, h), Action::Key(code)));
        }
    }
    /// ردیف برچسب و مقدار داخل کارت
    fn field(&mut self, y: f32, svg: &'static str, label: &str, value: &str, action: Action) {
        let th = self.th;
        self.c.icon(svg, 344.0, y + 22.0, 19.0, rgb(th.deep));
        self.c.text(label, 322.0, y + 22.0, 14.0, 600, rgb(th.ink), Right);
        self.c.text(value, 40.0, y + 22.0, 14.0, 700, rgb(th.deep), Left);
        self.c.icon(ic!("chevron_left"), 28.0, y + 22.0, 12.0, rgba(th.muted, 0.7));
        self.hits.push((Rect::new(16.0, y, 358.0, 44.0), action));
    }

    // ------------------------------------------------------------------ دفتر

    pub fn tx_row(&mut self, y: f32, t: &Tx) {
        let th = self.th;
        if palette() == 3 {
            let ci = self.d.cat(t.cat).map_or(8, |c| c.icon).min(15);
            let hue = if t.income { th.gain } else { th.blue };
            self.badge(344.0, y + 30.0, 38.0, ICONS[ci], hue);
            let name = self.d.cat_name(t.cat).to_string();
            let wn = self.text(&name, 318.0, y + 22.0, 16.0, 700, th.ink, Right);
            let sub = match (t.note.is_empty(), t.income) {
                (true, true) => "درآمد".to_string(),
                (true, false) => IMP[t.imp as usize % 3].to_string(),
                (false, true) => t.note.clone(),
                (false, false) => format!("{} · {}", t.note, IMP[t.imp as usize % 3]),
            };
            self.text(&sub, 318.0, y + 44.0, 11.0, 500, th.muted, Right);
            let amount = format!("{} {}", if t.income { "+" } else { "−" }, money(t.amount));
            let wa = self.text(&amount, 26.0, y + 24.0, 16.0, 800, if t.income { th.gain } else { th.ink }, Left);
            // نقطه‌چین راهنما بین نام و مبلغ
            let (from, to) = (26.0 + wa + 10.0, 318.0 - wn - 10.0);
            let mut x = from;
            while x < to {
                self.rect(x, y + 28.0, 1.5, 1.5, 0.75, rgba(th.ink, 0.3));
                x += 6.0;
            }
            self.rule(16.0, y + 62.0, 358.0, 0.75, 0.13);
            self.hit(16.0, y, 358.0, 64.0, Action::EditTx(t.id));
            return;
        }
        self.card(16.0, y, 358.0, 64.0, 22.0);
        let icon = ICONS[self.d.cat(t.cat).map_or(8, |c| c.icon).min(15)];
        let hue = if palette() == 2 { if t.income { 0x34c759 } else { TINTS[self.d.cat(t.cat).map_or(8, |c| c.icon).min(15)] } } else if t.income { th.gain } else { th.blue };
        self.badge(341.0, y + 32.0, 42.0, icon, hue);
        self.text(self.d.cat_name(t.cat), 310.0, y + 22.0, 15.0, 700, th.ink, Right);
        let sub = match (t.note.is_empty(), t.income) {
            (true, true) => "درآمد".to_string(),
            (true, false) => IMP[t.imp as usize % 3].to_string(),
            (false, true) => t.note.clone(),
            (false, false) => format!("{} · {}", t.note, IMP[t.imp as usize % 3]),
        };
        self.text(&sub, 310.0, y + 44.0, 11.0, 500, th.muted, Right);
        self.text(&format!("{} {}", if t.income { "+" } else { "−" }, money(t.amount)), 32.0, y + 32.0, 15.0, 800, if t.income { th.gain } else { th.ink }, Left);
        self.hit(16.0, y, 358.0, 64.0, Action::EditTx(t.id));
    }

    /// حلقه‌ی نموداری؛ از بالا و خلاف جهت ساعت (راست‌به‌چپ) پر می‌شود.
    fn ring(&mut self, cx: f32, cy: f32, r: f32, thick: f32, part: f32, col: tiny_skia::Color) {
        if !self.on(cy - r - thick, 2.0 * (r + thick)) || part <= 0.0 {
            return;
        }
        let n = (part * 96.0).ceil().max(2.0) as usize;
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 - part.min(1.0) * std::f32::consts::TAU * i as f32 / n as f32;
                (cx + r * a.cos(), cy + self.oy + r * a.sin())
            })
            .collect();
        self.c.path(&pts, thick, col, None);
    }

    /// یک ردیف تراکنش درون کارتِ گروه (آیکون گرد و رنگی)
    fn tx_line(&mut self, y: f32, t: &Tx, sep: bool) {
        let th = self.th;
        let ci = self.d.cat(t.cat).map_or(8, |c| c.icon).min(15);
        let hue = if t.income { 0x34c759 } else { TINTS[ci] };
        self.rect(327.0, y + 11.0, 38.0, 38.0, 19.0, rgb(hue));
        self.icon(ICONS[ci], 346.0, y + 30.0, 20.0, rgb(0xffffff));
        self.text(self.d.cat_name(t.cat), 312.0, y + 23.0, 15.0, 700, th.ink, Right);
        let sub = match (t.note.is_empty(), t.income) {
            (true, true) => "درآمد".to_string(),
            (true, false) => IMP[t.imp as usize % 3].to_string(),
            (false, true) => t.note.clone(),
            (false, false) => format!("{} · {}", t.note, IMP[t.imp as usize % 3]),
        };
        self.text(&sub, 312.0, y + 43.0, 11.0, 500, th.muted, Right);
        self.text(&format!("{}{}", if t.income { "+" } else { "−" }, money(t.amount)), 34.0, y + 30.0, 15.0, 800, if t.income { th.gain } else { th.ink }, Left);
        if sep {
            self.rect(34.0, y + 59.25, 272.0, 0.75, 0.0, rgba(th.ink, 0.09));
        }
        self.hit(16.0, y, 358.0, 60.0, Action::EditTx(t.id));
    }

    /// گروهی از تراکنش‌ها در یک کارت؛ ارتفاع را برمی‌گرداند.
    fn tx_group(&mut self, y: f32, txs: &[&Tx]) -> f32 {
        let h = txs.len() as f32 * 60.0;
        self.card(16.0, y, 358.0, h, 22.0);
        for (i, t) in txs.iter().enumerate() {
            self.tx_line(y + i as f32 * 60.0, t, i + 1 < txs.len());
        }
        h
    }

    pub fn book(&mut self) {
        let (th, s) = (self.th, self.s);
        let (a, b) = month_span(s.jy, s.jm);
        let (inc, exp) = self.d.totals(a, b);
        self.text(&format!("{} {}", MONTHS[s.jm as usize - 1], fa(s.jy)), 195.0, 24.0, 18.0, 800, th.ink, Center);
        self.small(318.0, 24.0, ic!("chevron_right"), Action::MonthStep(-1));
        self.small(72.0, 24.0, ic!("chevron_left"), Action::MonthStep(1));
        if palette() == 3 {
            // دفتر کل: مانده‌ی ماه با خط دوتایی، و دو ستون «ورودی» و «خروجی»
            let bal = inc as i64 - exp as i64;
            self.text("مانده‌ی ماه", 366.0, 62.0, 13.0, 700, th.muted, Right);
            let n = self.text(&format!("{}{}", if bal < 0 { "−" } else { "" }, money(bal.unsigned_abs())), 366.0, 100.0, 46.0, 800, if bal < 0 { th.due } else { th.ink }, Right);
            self.text("تومان", 356.0 - n, 108.0, 14.0, 600, th.muted, Right);
            self.rule(24.0, 122.0, 342.0, 2.0, 0.85);
            self.rule(24.0, 127.0, 342.0, 0.75, 0.5);
            self.rect(195.0, 138.0, 0.75, 48.0, 0.0, rgba(th.ink, 0.25));
            for (right, svg, label, amount, col) in [(366.0, ic!("arrow_down_left"), "ورودی", inc, th.gain), (183.0, ic!("arrow_up_right"), "خروجی", exp, th.blue)] {
                self.badge(right - 18.0, 162.0, 32.0, svg, col);
                self.text(label, right - 44.0, 152.0, 12.0, 600, th.muted, Right);
                self.text(&money(amount), right - 44.0, 174.0, 17.0, 800, th.ink, Right);
            }
        } else {
            // حلقه‌ی سهم خرج از درآمد در سمت راست، مانده و دو قرص آماری در سمت چپ
            let bal = inc as i64 - exp as i64;
            let ratio = if inc == 0 { if exp > 0 { 1.0 } else { 0.0 } } else { (exp as f32 / inc as f32).min(1.0) };
            let (cx, cy, r) = (282.0, 134.0, 60.0);
            self.ring(cx, cy, r, 15.0, 1.0, rgba(th.soft, 0.18));
            self.ring(cx, cy, r, 15.0, ratio, rgb(if exp > inc { th.due } else { th.blue }));
            self.text(&format!("{}٪", fa((ratio * 100.0).round() as usize)), cx, cy - 8.0, 28.0, 800, th.ink, Center);
            self.text("خرج‌شده", cx, cy + 18.0, 11.0, 600, th.muted, Center);
            self.text("مانده‌ی ماه", 196.0, 80.0, 12.0, 600, th.muted, Right);
            self.text(&format!("{}{}", if bal < 0 { "−" } else { "" }, money(bal.unsigned_abs())), 196.0, 106.0, 25.0, 800, if bal < 0 { th.due } else { th.ink }, Right);
            for (i, (label, amount, col)) in [("درآمد", inc, th.gain), ("هزینه", exp, th.blue)].into_iter().enumerate() {
                let py = 128.0 + i as f32 * 40.0;
                self.rect(24.0, py, 172.0, 32.0, 16.0, rgba(col, 0.13));
                self.rect(176.0, py + 12.0, 8.0, 8.0, 4.0, rgb(col));
                self.text(label, 166.0, py + 16.0, 12.0, 600, th.muted, Right);
                self.text(&money(amount), 38.0, py + 16.0, 13.0, 800, th.ink, Left);
            }
            // نوار سهم دسته‌ها
            let mut cats: Vec<(u32, u64)> = Vec::new();
            for t in self.d.month_txs(s.jy, s.jm).into_iter().filter(|t| !t.income) {
                match cats.iter_mut().find(|c| c.0 == t.cat) {
                    Some(c) => c.1 += t.amount,
                    None => cats.push((t.cat, t.amount)),
                }
            }
            cats.sort_by(|a, b| b.1.cmp(&a.1));
            self.rect(24.0, 222.0, 342.0, 10.0, 5.0, rgba(th.soft, 0.16));
            if exp > 0 {
                let mut x = 366.0;
                for (i, (cat, v)) in cats.iter().enumerate() {
                    let w = 342.0 * *v as f32 / exp as f32;
                    let hue = TINTS[self.d.cat(*cat).map_or(8, |c| c.icon).min(15)];
                    self.rect(x - w + 1.0, 222.0, (w - 2.0).max(2.0), 10.0, 5.0, rgb(hue));
                    if i < 3 {
                        let lx = 366.0 - i as f32 * 116.0;
                        self.rect(lx - 8.0, 246.0, 8.0, 8.0, 4.0, rgb(hue));
                        let name = self.d.cat_name(*cat).to_string();
                        self.text(&format!("{} {}٪", name, fa((100.0 * *v as f32 / exp as f32).round() as usize)), lx - 14.0, 250.0, 11.0, 600, th.muted, Right);
                    }
                    x -= w;
                }
            } else {
                self.text("هنوز هزینه‌ای در این ماه ثبت نشده", 366.0, 250.0, 11.0, 600, th.muted, Right);
            }
        }
        // کارت خرج روزانه؛ شیشه یا بلور از طرف Ui کشیده می‌شود.
        let (card_y, y0) = if palette() == 3 { (198.0, 342.0) } else { (276.0, 420.0) };
        self.hit(16.0, card_y, 358.0, 128.0, Action::Go(Page::Insights));
        let mut y = y0;
        let due = self.d.due_soon(s.today, 7);
        if self.d.remind && due > 0 {
            self.card(16.0, y, 358.0, 44.0, 22.0);
            self.icon(ic!("bell_fill"), 344.0, y + 22.0, 18.0, rgb(th.due));
            self.text(&format!("{} تعهد نزدیک یا گذشته از سررسید", fa(due)), 322.0, y + 22.0, 13.0, 700, th.ink, Right);
            self.icon(ic!("chevron_left"), 30.0, y + 22.0, 12.0, rgba(th.muted, 0.7));
            self.hit(16.0, y, 358.0, 44.0, Action::GoTab(Page::Debts));
            y += 56.0;
        }
        let txs = self.d.month_txs(s.jy, s.jm);
        if txs.is_empty() {
            self.icon(ic!("book"), 195.0, y + 50.0, 40.0, rgba(th.muted, 0.5));
            self.text("هنوز تراکنشی در این ماه ثبت نشده", 195.0, y + 96.0, 14.0, 600, th.muted, Center);
            y += 130.0;
        } else if palette() != 3 {
            let mut i = 0;
            while i < txs.len() {
                let day = txs[i].day;
                let mut j = i + 1;
                if self.d.sort != 1 {
                    while j < txs.len() && txs[j].day == day {
                        j += 1;
                    }
                } else {
                    j = txs.len();
                }
                let label = if self.d.sort == 1 {
                    "بیشترین مبلغ".to_string()
                } else {
                    match s.today - day {
                        0 => "امروز".to_string(),
                        1 => "دیروز".to_string(),
                        _ => day_month(day),
                    }
                };
                self.text(&label, 354.0, y + 8.0, 13.0, 800, th.muted, Right);
                let spent: u64 = txs[i..j].iter().filter(|t| !t.income).map(|t| t.amount).sum();
                if spent > 0 && self.d.sort != 1 {
                    self.text(&format!("−{}", money(spent)), 36.0, y + 8.0, 12.0, 700, th.muted, Left);
                }
                y += 24.0;
                y += self.tx_group(y, &txs[i..j]) + 14.0;
                i = j;
            }
        } else if self.d.sort == 1 {
            self.text("بیشترین مبلغ", 366.0, y + 10.0, 13.0, 800, th.muted, Right);
            y += 24.0;
            for t in txs {
                self.tx_row(y, t);
                y += 72.0;
            }
        } else {
            let mut last = i32::MIN;
            for t in txs {
                if t.day != last {
                    last = t.day;
                    let label = match s.today - t.day {
                        0 => "امروز".to_string(),
                        1 => "دیروز".to_string(),
                        _ => day_month(t.day),
                    };
                    y += if y > y0 + 3.0 { 6.0 } else { 0.0 };
                    self.text(&label, 366.0, y + 10.0, 13.0, 800, th.muted, Right);
                    y += 24.0;
                }
                self.tx_row(y, t);
                y += 72.0;
            }
        }
        self.end = y + 190.0;
    }

    // ------------------------------------------------------------------ ثبت تراکنش

    pub fn record(&mut self, cta_y: f32) {
        let (th, s) = (self.th, self.s);
        let dr = &s.draft;
        let o = self.cy - 56.0;
        self.header(if s.rec_mode { "تراکنش تکرارشونده" } else if dr.id.is_some() { "ویرایش تراکنش" } else { "ثبت تراکنش" }, true);
        if dr.id.is_some() {
            self.round(98.0, ic!("trash_fill"), Action::Delete);
        }
        self.segmented(85.0, o + 84.0, 220.0, 40.0, &["هزینه", "درآمد"], dr.income as usize, Action::Kind);
        self.amount_block(o + 160.0, dr.amount, 46.0);
        // دسته‌ها: انتخاب‌شده اول
        let mut ids: Vec<u32> = self.d.cats_of(dr.income).map(|c| c.id).collect();
        if let Some(p) = ids.iter().position(|&i| i == dr.cat) {
            ids.swap(0, p);
        }
        ids.truncate(4);
        for i in 0..5 {
            let cx = 340.0 - i as f32 * 72.5;
            let (svg, name, id) = match ids.get(i) {
                Some(&id) => (ICONS[self.d.cat(id).map_or(8, |c| c.icon).min(15)], self.d.cat_name(id).to_string(), Some(id)),
                None => (ic!("ellipsis"), "بیشتر".to_string(), None),
            };
            let on = id == Some(dr.cat);
            if on {
                self.c.shadow(cx - 26.0, o + 214.0, 52.0, 52.0, 26.0, 0.25);
                self.c.rect(cx - 26.0, o + 214.0, 52.0, 52.0, 26.0, rgb(th.solid));
            } else {
                self.c.card(cx - 26.0, o + 214.0, 52.0, 52.0, 26.0, 0.88);
            }
            self.c.icon(svg, cx, o + 240.0, 23.0, rgb(if on { 0xffffff } else { th.deep }));
            self.c.text(&name, cx, o + 281.0, 11.0, if on { 800 } else { 500 }, rgb(th.ink), Center);
            self.hits.push((Rect::new(cx - 30.0, o + 210.0, 60.0, 84.0), id.map_or(Action::Go(Page::PickCat), Action::Cat)));
        }
        let mut y = o + 304.0;
        let rows = if dr.income { 2.0 } else { 3.0 };
        self.c.card(16.0, y, 358.0, rows * 46.0 + 6.0, 24.0, 0.86);
        y += 3.0;
        if !dr.income {
            self.c.text("اهمیت", 354.0, y + 23.0, 14.0, 600, rgb(th.ink), Right);
            let (x, w) = (24.0, 250.0);
            self.c.rect(x, y + 6.0, w, 34.0, 17.0, rgba(th.soft, 0.08));
            let cell = (w - 4.0) / 3.0;
            for i in 0..3 {
                let cx = x + w - 2.0 - cell * (i as f32 + 1.0);
                let on = dr.imp as usize == i;
                if on {
                    self.c.rect(cx, y + 8.0, cell, 30.0, 15.0, rgb(th.solid));
                }
                self.c.text(IMP[i], cx + cell / 2.0, y + 23.0, 12.0, if on { 800 } else { 500 }, rgb(if on { 0xffffff } else { th.muted }), Center);
                self.hits.push((Rect::new(cx, y + 4.0, cell, 38.0), Action::Importance(i)));
            }
            y += 46.0;
        }
        self.field(y, ic!("calendar"), "تاریخ", &date_text(dr.day), Action::PickDate(false));
        y += 46.0;
        let note = if dr.note.is_empty() { "افزودن".to_string() } else { dr.note.chars().take(16).collect() };
        self.field(y, ic!("doc_text_fill"), "یادداشت", &note, Action::Field(Target::Note));
        let y0 = o + 304.0 + rows * 46.0 + 16.0;
        let row = ((cta_y - 6.0 - y0) / 4.0).clamp(40.0, 62.0);
        self.keypad(y0, row);
    }

    // ------------------------------------------------------------------ تحلیل

    pub fn insights(&mut self) {
        let (th, s, e) = (self.th, self.s, self.ease());
        let months = [1, 3, 6, 12][s.range.min(3)];
        self.segmented(16.0, 4.0, 358.0, 40.0, &["این ماه", "۳ ماه", "۶ ماه", "یک سال"], s.range, Action::Range);
        // میله‌ها: آخرین ماه‌ها
        let n = if months == 12 { 12 } else { 6 };
        let bars: Vec<(i32, i32, u64, u64)> = (0..n)
            .map(|i| {
                let m = s.jm - (n as i32 - 1 - i as i32);
                let (y, m) = (s.jy + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1);
                let (a, b) = month_span(y, m);
                let (inc, exp) = self.d.totals(a, b);
                (y, m, inc, exp)
            })
            .collect();
        let peak = bars.iter().map(|b| b.2.max(b.3)).max().unwrap_or(0).max(1) as f32;
        self.card(16.0, 56.0, 358.0, 222.0, 28.0);
        self.text("درآمد و هزینه", 354.0, 80.0, 14.0, 800, th.ink, Right);
        for (x, label, col) in [(36.0, "هزینه", th.blue), (96.0, "درآمد", th.turq)] {
            self.rect(x, 76.0, 8.0, 8.0, 4.0, rgb(col));
            self.text(label, x + 13.0, 80.0, 11.0, 600, th.muted, Left);
        }
        self.rect(34.0, 186.0, 322.0, 0.75, 0.0, rgba(th.ink, 0.14));
        let slot = 322.0 / n as f32;
        let bw = (slot * 0.5).min(24.0);
        for (i, (_, m, inc, exp)) in bars.iter().enumerate() {
            let x = 356.0 - slot * (i as f32 + 0.5) - bw / 2.0;
            let now = i == n - 1;
            let (hi, he) = (80.0 * *inc as f32 / peak * e, 80.0 * *exp as f32 / peak * e);
            self.rect(x, 184.0 - hi, bw, hi.max(if *inc > 0 { 2.0 } else { 0.0 }), bw / 3.0, rgba(th.turq, if now { 1.0 } else { 0.45 }));
            self.rect(x, 189.0, bw, he.max(if *exp > 0 { 2.0 } else { 0.0 }), bw / 3.0, rgba(th.blue, if now { 1.0 } else { 0.4 }));
            self.text(MONTHS[*m as usize - 1], x + bw / 2.0, 266.0, if n == 12 { 8.0 } else { 10.0 }, if now { 800 } else { 500 }, th.muted, Center);
        }
        // دسته‌ها و اهمیت در بازه‌ی انتخابی
        let from_m = s.jm - (months - 1);
        let (fy, fm) = (s.jy + (from_m - 1).div_euclid(12), (from_m - 1).rem_euclid(12) + 1);
        let (a, b) = (from_jalali(fy, fm, 1), month_span(s.jy, s.jm).1);
        let exp: Vec<&Tx> = self.d.txs.iter().filter(|t| !t.income && (a..b).contains(&t.day)).collect();
        let total: u64 = exp.iter().map(|t| t.amount).sum();
        self.card(16.0, 292.0, 358.0, 232.0, 28.0);
        self.text("هزینه بر اساس دسته", 354.0, 316.0, 14.0, 800, th.ink, Right);
        self.text(&format!("{} تومان", money(total)), 36.0, 316.0, 12.0, 700, th.muted, Left);
        let mut by: Vec<(u32, u64)> = Vec::new();
        for t in &exp {
            match by.iter_mut().find(|x| x.0 == t.cat) {
                Some(x) => x.1 += t.amount,
                None => by.push((t.cat, t.amount)),
            }
        }
        by.sort_by(|x, y| y.1.cmp(&x.1));
        if by.is_empty() {
            self.text("در این بازه هزینه‌ای ثبت نشده", 195.0, 410.0, 13.0, 600, th.muted, Center);
        }
        let hues = [th.deep, th.blue, th.turq, th.muted];
        for (i, (cat, amount)) in by.iter().take(4).enumerate() {
            let y = 358.0 + i as f32 * 42.0;
            let p = *amount as f32 / total.max(1) as f32;
            let hue = hues[i];
            self.badge(339.0, y, 32.0, ICONS[self.d.cat(*cat).map_or(8, |c| c.icon).min(15)], hue);
            self.text(self.d.cat_name(*cat), 314.0, y - 8.0, 13.0, 700, th.ink, Right);
            self.text(&format!("{}٪", fa((p * 100.0).round() as u32)), 36.0, y - 8.0, 13.0, 800, th.ink, Left);
            self.rect(36.0, y + 8.0, 278.0, 7.0, 3.5, rgba(hue, 0.15));
            self.rect(314.0 - 278.0 * p * e, y + 8.0, 278.0 * p * e, 7.0, 3.5, rgb(hue));
        }
        self.text("میزان اهمیت خرج‌ها", 366.0, 548.0, 13.0, 800, th.muted, Right);
        for (i, name) in ["ضروری", "نیمه‌ضروری", "غیرضروری"].into_iter().enumerate() {
            let imp = 2 - i as u8;
            let part: u64 = exp.iter().filter(|t| t.imp == imp).map(|t| t.amount).sum();
            let p = (part as f32 / total.max(1) as f32 * 100.0).round() as u32;
            let x = 260.0 - i as f32 * 122.0;
            self.card(x, 562.0, 114.0, 66.0, 20.0);
            self.text(&format!("{}٪", fa(p)), x + 57.0, 585.0, 21.0, 800, [th.deep, th.blue, th.muted][i], Center);
            self.text(name, x + 57.0, 611.0, 11.0, 600, th.muted, Center);
        }
        // مقایسه با ماه قبل
        let (py, pm) = if s.jm == 1 { (s.jy - 1, 12) } else { (s.jy, s.jm - 1) };
        let (a, b) = month_span(s.jy, s.jm);
        let (pa, pb) = month_span(py, pm);
        let (_, now) = self.d.totals(a, b);
        let (_, before) = self.d.totals(pa, pb);
        let days = (b - a).max(1) as u64;
        let seen = (s.today - a + 1).clamp(1, days as i32) as u64;
        self.text("مقایسه با ماه قبل", 366.0, 658.0, 13.0, 800, th.muted, Right);
        self.card(16.0, 672.0, 358.0, 112.0, 20.0);
        let (delta, up) = if before == 0 { (0, false) } else { (((now as f64 - before as f64).abs() / before as f64 * 100.0).round() as u32, now > before) };
        let verdict = if before == 0 { "ماه قبل داده‌ای نیست".to_string() } else if now == before { "برابر ماه قبل".to_string() } else if delta > 500 { "چند برابر ماه قبل".to_string() } else { format!("{}٪ {} ماه قبل", fa(delta), if up { "بیشتر از" } else { "کمتر از" }) };
        self.text(&verdict, 348.0, 700.0, 16.0, 800, if before > 0 && up { th.due } else { th.gain }, Right);
        self.text(&format!("{} در برابر {}", money(now), money(before)), 348.0, 724.0, 12.0, 500, th.muted, Right);
        self.rule(32.0, 742.0, 326.0, 0.75, 0.13);
        self.text(&format!("میانگین خرج روزانه: {} تومان", money(now / seen)), 348.0, 766.0, 13.0, 700, th.ink, Right);
        self.end = 800.0 + 40.0;
    }

    // ------------------------------------------------------------------ قابلیت‌های تازه

    /// نوار پیشرفت با رنگ هشدار: سبز، کهربایی، قرمز
    fn meter(&mut self, y: f32, ratio: f32) {
        let th = self.th;
        let hue = if ratio > 1.0 { th.due } else if ratio > 0.8 { 0xb8892b } else { th.gain };
        self.rect(36.0, y, 318.0, 8.0, 4.0, rgba(th.ink, 0.1));
        self.rect(354.0 - 318.0 * ratio.clamp(0.0, 1.0), y, 318.0 * ratio.clamp(0.0, 1.0), 8.0, 4.0, rgb(hue));
    }

    pub fn budgets(&mut self) {
        let (th, s) = (self.th, self.s);
        let (limit, spent) = self.d.budget_totals(s.jy, s.jm);
        self.card(16.0, 4.0, 358.0, 96.0, 18.0);
        self.text(&format!("سقف کل {} {}", MONTHS[s.jm as usize - 1], fa(s.jy)), 354.0, 26.0, 13.0, 700, th.muted, Right);
        if limit == 0 {
            self.text("برای هر دسته سقف خرج تعیین کنید", 354.0, 62.0, 15.0, 700, th.ink, Right);
        } else {
            self.text(&format!("{} از {} تومان", money(spent), money(limit)), 354.0, 54.0, 16.0, 800, th.ink, Right);
            self.meter(74.0, spent as f32 / limit as f32);
        }
        let mut y = 114.0;
        let cats: Vec<_> = self.d.cats_of(false).filter(|c| !c.fixed).collect();
        for c in cats {
            let (lim, used) = (self.d.limit_of(c.id), self.d.spent(c.id, s.jy, s.jm));
            self.card(16.0, y, 358.0, 78.0, 16.0);
            self.badge(339.0, y + 26.0, 34.0, ICONS[c.icon.min(15)], th.deep);
            self.text(&c.name, 312.0, y + 26.0, 15.0, 700, th.ink, Right);
            if lim == 0 {
                self.text("سقف تعیین نشده", 36.0, y + 26.0, 12.0, 500, th.muted, Left);
                self.text(&format!("خرج ماه: {}", money(used)), 312.0, y + 56.0, 12.0, 500, th.muted, Right);
            } else {
                let left = lim as i64 - used as i64;
                self.text(&if left >= 0 { format!("{} مانده", money(left as u64)) } else { format!("{} بیشتر", money(left.unsigned_abs())) }, 36.0, y + 26.0, 13.0, 800, if left >= 0 { th.gain } else { th.due }, Left);
                self.meter(y + 50.0, used as f32 / lim as f32);
                self.text(&format!("{} از {}", money(used), money(lim)), 312.0, y + 68.0, 11.0, 500, th.muted, Right);
            }
            self.hit(16.0, y, 358.0, 78.0, Action::OpenBudget(c.id));
            y += 88.0;
        }
        self.end = y + 120.0;
    }

    pub fn goals(&mut self) {
        let th = self.th;
        let mut y = 8.0;
        if self.d.goals.is_empty() {
            self.icon(ic!("flag_fill"), 195.0, 90.0, 38.0, rgba(th.muted, 0.5));
            self.text("هنوز هدفی نساخته‌اید", 195.0, 138.0, 15.0, 700, th.muted, Center);
            self.text("برای سفر، خرید بزرگ یا صندوق اضطراری پس‌انداز کنید", 195.0, 164.0, 12.0, 500, th.muted, Center);
            y = 190.0;
        }
        let goals = self.d.goals.clone();
        for g in goals {
            let p = g.saved as f32 / g.target.max(1) as f32;
            self.card(16.0, y, 358.0, 112.0, 16.0);
            self.text(&g.name, 354.0, y + 26.0, 16.0, 800, th.ink, Right);
            self.text(&format!("{}٪", fa((p * 100.0).round() as u32)), 36.0, y + 26.0, 18.0, 800, if p >= 1.0 { th.gain } else { th.ink }, Left);
            self.meter(y + 46.0, p);
            self.text(&format!("{} از {} تومان", money(g.saved), money(g.target)), 354.0, y + 74.0, 12.0, 600, th.muted, Right);
            let armed = self.s.armed == Some(Action::DelGoal(g.id));
            self.small(52.0, y + 90.0, ic!("trash"), Action::DelGoal(g.id));
            if armed {
                self.text("دوباره بزنید", 84.0, y + 90.0, 11.0, 700, th.due, Left);
            }
            if p < 1.0 {
                self.text("واریز به هدف", 354.0, y + 98.0, 12.0, 800, th.deep, Right);
            } else {
                self.text("به هدف رسیدید", 354.0, y + 98.0, 12.0, 800, th.gain, Right);
            }
            self.hit(16.0, y, 240.0, 112.0, if p < 1.0 { Action::OpenDeposit(g.id) } else { Action::Soon });
            y += 122.0;
        }
        self.end = y + 120.0;
    }

    pub fn recs(&mut self) {
        let th = self.th;
        let mut y = 8.0;
        if self.d.recs.is_empty() {
            self.icon(ic!("repeat"), 195.0, 90.0, 38.0, rgba(th.muted, 0.5));
            self.text("تراکنش تکرارشونده‌ای نیست", 195.0, 138.0, 15.0, 700, th.muted, Center);
            self.text("اجاره، قسط، حقوق یا اشتراک را یک بار تعریف کنید", 195.0, 164.0, 12.0, 500, th.muted, Center);
            y = 190.0;
        }
        let recs = self.d.recs.clone();
        for r in recs {
            self.card(16.0, y, 358.0, 72.0, 14.0);
            let icon = ICONS[self.d.cat(r.cat).map_or(8, |c| c.icon).min(15)];
            self.badge(341.0, y + 36.0, 38.0, icon, if r.income { th.gain } else { th.blue });
            let name = if r.note.is_empty() { self.d.cat_name(r.cat).to_string() } else { r.note.clone() };
            self.text(&name, 314.0, y + 26.0, 15.0, 700, th.ink, Right);
            self.text(&format!("هر ماه، روز {}", fa(r.dom)), 314.0, y + 50.0, 12.0, 500, th.muted, Right);
            self.text(&format!("{} {}", if r.income { "+" } else { "−" }, money(r.amount)), 100.0, y + 26.0, 14.0, 800, if r.income { th.gain } else { th.ink }, Left);
            let armed = self.s.armed == Some(Action::DelRec(r.id));
            self.small(52.0, y + 50.0, ic!("trash"), Action::DelRec(r.id));
            if armed {
                self.text("دوباره بزنید", 84.0, y + 50.0, 11.0, 700, th.due, Left);
            }
            y += 82.0;
        }
        self.end = y + 120.0;
    }

    pub fn loan(&mut self) {
        let (th, s) = (self.th, self.s);
        let [amount, rate, months] = s.loan;
        let m = crate::core::loan_installment(amount, rate as f64, months as u32);
        let total = m * months;
        let interest = total.saturating_sub(amount);
        self.card(16.0, 4.0, 358.0, 150.0, 18.0);
        self.text("قسط ماهانه", 354.0, 28.0, 13.0, 700, th.muted, Right);
        let n = self.text(&money(m), 354.0, 78.0, 44.0, 800, th.ink, Right);
        self.text("تومان", 344.0 - n, 86.0, 14.0, 600, th.muted, Right);
        self.rule(32.0, 104.0, 326.0, 0.75, 0.15);
        self.text(&format!("جمع بازپرداخت: {}", money(total)), 354.0, 126.0, 12.0, 600, th.ink, Right);
        self.text(&format!("سود: {}", money(interest)), 36.0, 126.0, 12.0, 700, th.due, Left);
        let rows = [
            ("مبلغ وام", format!("{} تومان", money(amount)), ic!("money_circle")),
            ("سود سالانه", format!("{}٪", fa(rate)), ic!("percent")),
            ("مدت بازپرداخت", format!("{} ماه", fa(months)), ic!("calendar")),
        ];
        let mut y = 172.0;
        self.card(16.0, y, 358.0, 150.0, 14.0);
        for (i, (label, value, svg)) in rows.into_iter().enumerate() {
            let cy = y + 25.0 + i as f32 * 50.0;
            self.icon(svg, 342.0, cy, 19.0, rgb(th.deep));
            self.text(label, 318.0, cy, 14.0, 600, th.ink, Right);
            self.text(&value, 44.0, cy, 14.0, 800, th.deep, Left);
            self.icon(ic!("chevron_left"), 28.0, cy, 12.0, rgba(th.muted, 0.7));
            if i < 2 {
                self.rule(32.0, cy + 25.0, 326.0, 0.75, 0.1);
            }
            self.hit(16.0, cy - 25.0, 358.0, 50.0, Action::LoanEdit(i as u8));
        }
        y += 170.0;
        self.text("محاسبه با سود مرکب و اقساط مساوی است.", 195.0, y + 14.0, 11.0, 500, th.muted, Center);
        self.text("هزینه‌های جانبی بانک جدا حساب می‌شود.", 195.0, y + 32.0, 11.0, 500, th.muted, Center);
        self.end = y + 150.0;
    }

    pub fn amount_page(&mut self, cta_y: f32) {
        let (th, s) = (self.th, self.s);
        let o = self.cy - 56.0;
        self.header(&s.amt.title, true);
        if !s.amt.sub.is_empty() {
            self.c.card(16.0, o + 84.0, 358.0, 64.0, 14.0, 1.0);
            self.text(&s.amt.sub, 195.0, o + 116.0, 16.0, 800, th.ink, Center);
        }
        let plain = s.amt.kind == 4 || s.amt.kind == 5;
        if plain {
            let w = self.text(&fa(s.pay_amount), 218.0, o + 214.0, 46.0, 800, th.ink, Center);
            self.text(if s.amt.kind == 4 { "درصد" } else { "ماه" }, 208.0 - w / 2.0, o + 222.0, 14.0, 500, th.muted, Right);
        } else {
            self.amount_block(o + 214.0, s.pay_amount, 46.0);
        }
        let y0 = o + 312.0;
        let row = ((cta_y - 6.0 - y0) / 4.0).clamp(38.0, 62.0);
        self.keypad(y0, row);
    }

    // ------------------------------------------------------------------ تعهدات

    pub fn debts(&mut self) {
        let (th, s, e) = (self.th, self.s, self.ease());
        let (owed, owe) = self.d.debt_totals();
        self.card(16.0, 4.0, 358.0, 108.0, 28.0);
        self.rect(195.0, 28.0, 0.75, 60.0, 0.0, rgba(th.ink, 0.12));
        for (right, label, n, col) in [(350.0, "طلب شما", owed, th.gain), (171.0, "بدهی شما", owe, th.due)] {
            self.text(label, right, 32.0, 12.0, 600, th.muted, Right);
            self.text(&money((n as f64 * 1.0) as u64), right, 62.0, 25.0, 800, col, Right);
            self.text("تومان", right, 88.0, 11.0, 500, th.muted, Right);
        }
        self.segmented(16.0, 126.0, 358.0, 40.0, &["جاری", "تسویه‌شده", "همه"], s.filter, Action::Filter);
        let mut y = 184.0;
        let list = self.d.sorted_debts(s.filter);
        if list.is_empty() {
            self.icon(ic!("creditcard_fill"), 195.0, y + 50.0, 40.0, rgba(th.muted, 0.5));
            self.text(if s.filter == 1 { "هنوز تعهد تسویه‌شده‌ای ندارید" } else { "تعهدی ثبت نشده است" }, 195.0, y + 96.0, 14.0, 600, th.muted, Center);
        }
        for dbt in list {
            let late = !dbt.settled() && dbt.due < s.today;
            let sub = if dbt.settled() {
                "تسویه‌شده".to_string()
            } else {
                let left = dbt.due - s.today;
                let when = match left {
                    0 => "امروز".to_string(),
                    n if n < 0 => format!("{} روز پیش", fa(-n)),
                    n => format!("{} روز دیگر", fa(n)),
                };
                format!("{} · {}، {}", if dbt.owed_to_me { "طلب" } else { "بدهی" }, day_month(dbt.due), when)
            };
            self.card(16.0, y, 358.0, 160.0, 26.0);
            self.badge(339.0, y + 36.0, 42.0, if dbt.owed_to_me { ic!("person_fill") } else { ic!("creditcard_fill") }, if dbt.owed_to_me { th.gain } else { th.blue });
            self.text(&dbt.name, 308.0, y + 26.0, 16.0, 800, th.ink, Right);
            self.text(&sub, 308.0, y + 49.0, 11.0, 500, if late { th.due } else { th.muted }, Right);
            self.text(&money(dbt.left()), 36.0, y + 28.0, 19.0, 800, th.ink, Left);
            self.text("مانده", 36.0, y + 51.0, 11.0, 500, th.muted, Left);
            let f = dbt.paid as f32 / dbt.total.max(1) as f32;
            self.rect(36.0, y + 76.0, 318.0, 7.0, 3.5, rgba(th.turq, 0.16));
            self.rect(354.0 - 318.0 * f * e, y + 76.0, 318.0 * f * e, 7.0, 3.5, rgb(th.deep));
            self.text(&format!("{}٪ از {}", fa((f * 100.0).round() as u32), money(dbt.total)), 354.0, y + 98.0, 12.0, 500, th.muted, Right);
            if !dbt.settled() {
                self.rect(32.0, y + 108.0, 150.0, 40.0, 20.0, rgba(0xffffff, if self.c.dark { 0.08 } else { 0.5 }));
                self.c.border(32.0, y + 108.0 + self.oy, 150.0, 40.0, 20.0, rgba(if self.c.dark { 0xffffff } else { 0x000000 }, 0.12));
                self.text(if dbt.owed_to_me { "ثبت دریافت" } else { "ثبت پرداخت" }, 107.0, y + 128.0, 13.0, 800, th.deep, Center);
                self.hit(32.0, y + 108.0, 150.0, 40.0, Action::PayDebt(dbt.id));
            }
            let armed = s.armed == Some(Action::DelDebt(dbt.id));
            self.rect(300.0, y + 108.0, 56.0, 40.0, 20.0, rgba(if armed { th.due } else { th.soft }, if armed { 0.2 } else { 0.1 }));
            self.icon(ic!("trash"), 328.0, y + 128.0, 18.0, rgb(if armed { th.due } else { th.muted }));
            self.hit(300.0, y + 108.0, 56.0, 40.0, Action::DelDebt(dbt.id));
            y += 172.0;
        }
        self.end = y + 190.0;
    }

    pub fn debt_form(&mut self, cta_y: f32) {
        let (th, s) = (self.th, self.s);
        let dd = &s.debt;
        let o = self.cy - 56.0;
        self.header("تعهد جدید", true);
        self.segmented(55.0, o + 84.0, 280.0, 40.0, &["بدهی من", "طلب من"], dd.owed_to_me as usize, Action::DebtType);
        let mut y = o + 138.0;
        self.c.card(16.0, y, 358.0, 142.0, 24.0, 0.86);
        let name = if dd.name.is_empty() { "افزودن".to_string() } else { dd.name.chars().take(16).collect() };
        self.field(y + 3.0, ic!("person_fill"), if dd.owed_to_me { "از چه کسی" } else { "به چه کسی" }, &name, Action::Field(Target::DebtName));
        self.field(y + 49.0, ic!("calendar"), "سررسید", &date_text(dd.due), Action::PickDate(true));
        // تعداد قسط
        let yy = y + 95.0;
        self.c.icon(ic!("arrow_right_arrow_left"), 344.0, yy + 22.0, 19.0, rgb(th.deep));
        self.c.text("تعداد قسط", 322.0, yy + 22.0, 14.0, 600, rgb(th.ink), Right);
        for (cx, svg, d) in [(60.0, ic!("chevron_right"), -1), (140.0, ic!("chevron_left"), 1)] {
            self.c.rect(cx - 17.0, yy + 5.0, 34.0, 34.0, 17.0, rgba(th.soft, 0.1));
            self.c.icon(svg, cx, yy + 22.0, 15.0, rgb(th.ink));
            self.hits.push((Rect::new(cx - 22.0, yy, 44.0, 44.0), Action::Count(d)));
        }
        let label = if dd.count <= 1 { "یکجا".to_string() } else { fa(dd.count) };
        self.c.text(&label, 100.0, yy + 22.0, 15.0, 800, rgb(th.deep), Center);
        y += 142.0 + 14.0;
        self.amount_block(y + 34.0, dd.amount, 40.0);
        if dd.count > 1 && dd.amount > 0 {
            self.text(&format!("هر قسط {} تومان", money(dd.amount.div_ceil(u64::from(dd.count)))), 195.0, y + 82.0, 12.0, 600, th.muted, Center);
        }
        let y0 = y + 96.0;
        let row = ((cta_y - 6.0 - y0) / 4.0).clamp(38.0, 58.0);
        self.keypad(y0, row);
    }

    pub fn pay(&mut self, cta_y: f32) {
        let (th, s) = (self.th, self.s);
        let Some(dbt) = self.d.debts.iter().find(|x| x.id == s.pay_id) else { return };
        let o = self.cy - 56.0;
        self.header(if dbt.owed_to_me { "ثبت دریافت" } else { "ثبت پرداخت" }, true);
        self.c.card(16.0, o + 84.0, 358.0, 80.0, 24.0, 0.86);
        self.badge(339.0, o + 124.0, 42.0, if dbt.owed_to_me { ic!("person_fill") } else { ic!("creditcard_fill") }, th.deep);
        self.text(&dbt.name, 308.0, o + 112.0, 16.0, 800, th.ink, Right);
        self.text(&format!("مانده: {} تومان", money(dbt.left())), 308.0, o + 136.0, 12.0, 500, th.muted, Right);
        self.amount_block(o + 214.0, s.pay_amount, 46.0);
        let mut chips = vec![("کل مانده", 0)];
        if dbt.installment > 0 {
            chips.push(("یک قسط", 1));
        }
        for (i, (name, code)) in chips.into_iter().enumerate() {
            let x = 255.0 - i as f32 * 120.0;
            self.c.rect(x, o + 262.0, 110.0, 34.0, 17.0, rgba(th.turq, 0.16));
            self.c.text(name, x + 55.0, o + 279.0, 13.0, 800, rgb(th.deep), Center);
            self.hits.push((Rect::new(x, o + 258.0, 110.0, 42.0), Action::PayQuick(code)));
        }
        let y0 = o + 312.0;
        let row = ((cta_y - 6.0 - y0) / 4.0).clamp(38.0, 62.0);
        self.keypad(y0, row);
    }

    // ------------------------------------------------------------------ دسته‌ها

    pub fn cats(&mut self) {
        let (th, s) = (self.th, self.s);
        self.segmented(55.0, 4.0, 280.0, 40.0, &["هزینه", "درآمد"], s.cat_income as usize, Action::CatTab);
        let mut y = 58.0;
        let list: Vec<_> = self.d.cats_of(s.cat_income).collect();
        for c in list {
            self.card(16.0, y, 358.0, 56.0, 20.0);
            self.badge(339.0, y + 28.0, 36.0, ICONS[c.icon.min(15)], th.deep);
            self.text(&c.name, 308.0, y + 28.0, 15.0, 700, th.ink, Right);
            let used = self.d.txs.iter().filter(|t| t.cat == c.id).count();
            self.text(&format!("{} تراکنش", fa(used)), 40.0, y + 28.0, 12.0, 500, th.muted, Left);
            self.icon(ic!("chevron_left"), 26.0, y + 28.0, 12.0, rgba(th.muted, 0.7));
            self.hit(16.0, y, 358.0, 56.0, Action::EditCat(c.id));
            y += 64.0;
        }
        self.end = y + 190.0;
    }

    pub fn pick_cat(&mut self) {
        let (th, s) = (self.th, self.s);
        let cats: Vec<_> = self.d.cats_of(s.draft.income).collect();
        for (i, c) in cats.iter().enumerate() {
            let (x, y) = (266.0 - (i % 3) as f32 * 124.0, 8.0 + (i / 3) as f32 * 104.0);
            let on = c.id == s.draft.cat;
            if on {
                self.c.rect(x, y + self.oy, 116.0, 96.0, 22.0, rgb(th.solid));
            } else {
                self.card(x, y, 116.0, 96.0, 22.0);
            }
            self.icon(ICONS[c.icon.min(15)], x + 58.0, y + 36.0, 28.0, rgb(if on { 0xffffff } else { th.deep }));
            self.text(&c.name, x + 58.0, y + 72.0, 13.0, 700, if on { 0xffffff } else { th.ink }, Center);
            self.hit(x, y, 116.0, 96.0, Action::Cat(c.id));
        }
        let n = cats.len();
        let (x, y) = (266.0 - (n % 3) as f32 * 124.0, 8.0 + (n / 3) as f32 * 104.0);
        self.card(x, y, 116.0, 96.0, 22.0);
        self.icon(ic!("plus"), x + 58.0, y + 36.0, 26.0, rgb(th.deep));
        self.text("دسته‌ی جدید", x + 58.0, y + 72.0, 13.0, 700, th.deep, Center);
        self.hit(x, y, 116.0, 96.0, Action::NewCat);
        self.end = y + 96.0 + 40.0;
    }

    pub fn cat_form(&mut self) {
        let (th, s) = (self.th, self.s);
        let cd = &s.cat;
        let o = self.cy - 56.0;
        self.header(if cd.id.is_some() { "ویرایش دسته" } else { "دسته‌ی جدید" }, true);
        if cd.id.is_some() {
            self.round(98.0, ic!("trash_fill"), Action::Delete);
        }
        let mut y = o + 84.0;
        if cd.id.is_none() {
            self.segmented(55.0, y, 280.0, 40.0, &["هزینه", "درآمد"], cd.income as usize, Action::CatKind);
            y += 54.0;
        }
        self.c.card(16.0, y, 358.0, 50.0, 22.0, 0.86);
        let name = if cd.name.is_empty() { "نام دسته".to_string() } else { cd.name.clone() };
        self.c.icon(ic!("tag_fill"), 344.0, y + 25.0, 19.0, rgb(th.deep));
        self.c.text(&name, 322.0, y + 25.0, 15.0, 700, rgb(if cd.name.is_empty() { th.muted } else { th.ink }), Right);
        self.hits.push((Rect::new(16.0, y, 358.0, 50.0), Action::Field(Target::CatName)));
        y += 66.0;
        self.c.text("آیکون", 366.0, y, 13.0, 800, rgb(th.muted), Right);
        y += 18.0;
        for i in 0..16 {
            let (x, yy) = (312.0 - (i % 4) as f32 * 86.0, y + (i / 4) as f32 * 66.0);
            let on = i == cd.icon;
            if on {
                self.c.rect(x - 28.0, yy, 56.0, 56.0, 18.0, rgb(th.solid));
            } else {
                self.c.card(x - 28.0, yy, 56.0, 56.0, 18.0, 0.88);
            }
            self.c.icon(ICONS[i], x, yy + 28.0, 24.0, rgb(if on { 0xffffff } else { th.deep }));
            self.hits.push((Rect::new(x - 30.0, yy - 2.0, 60.0, 60.0), Action::Icon(i)));
        }
    }

    // ------------------------------------------------------------------ تاریخ

    pub fn date(&mut self) {
        let (th, s) = (self.th, self.s);
        let o = self.cy - 56.0;
        self.header("انتخاب تاریخ", true);
        self.text(&format!("{} {}", MONTHS[s.date_m as usize - 1], fa(s.date_y)), 195.0, o + 110.0, 18.0, 800, th.ink, Center);
        self.c.icon(ic!("chevron_right"), 318.0, o + 110.0, 17.0, rgb(th.ink));
        self.hits.push((Rect::new(280.0, o + 84.0, 60.0, 52.0), Action::DateMonth(-1)));
        self.c.icon(ic!("chevron_left"), 72.0, o + 110.0, 17.0, rgb(th.ink));
        self.hits.push((Rect::new(40.0, o + 84.0, 60.0, 52.0), Action::DateMonth(1)));
        self.c.card(16.0, o + 150.0, 358.0, 6.0 * 52.0 + 54.0, 26.0, 0.86);
        for (i, w) in WEEK.iter().enumerate() {
            self.c.text(w, 339.0 - i as f32 * 48.0, o + 174.0, 12.0, 700, rgb(th.muted), Center);
        }
        let first = from_jalali(s.date_y, s.date_m, 1);
        let chosen = if s.date_for_debt { s.debt.due } else { s.draft.day };
        for d in 0..month_len(s.date_y, s.date_m) {
            let day = first + d;
            let slot = weekday(first) + d;
            let (col, row) = (slot % 7, slot / 7);
            let (cx, cy) = (339.0 - col as f32 * 48.0, o + 208.0 + row as f32 * 50.0);
            if day == chosen {
                self.c.rect(cx - 21.0, cy - 21.0, 42.0, 42.0, 21.0, rgb(th.solid));
            } else if day == s.today {
                self.c.border(cx - 21.0, cy - 21.0, 42.0, 42.0, 21.0, rgb(th.turq));
            }
            self.c.text(&fa(d + 1), cx, cy, 15.0, if day == chosen { 800 } else { 600 }, rgb(if day == chosen { 0xffffff } else { th.ink }), Center);
            self.hits.push((Rect::new(cx - 24.0, cy - 24.0, 48.0, 48.0), Action::DateDay(day)));
        }
        let _ = to_jalali(0);
    }

    // ------------------------------------------------------------------ جستجو

    pub fn search(&mut self) {
        let (th, s) = (self.th, self.s);
        self.card(16.0, 4.0, 358.0, 50.0, 25.0);
        self.icon(ic!("search"), 344.0, 29.0, 20.0, rgb(th.deep));
        let empty = s.query.is_empty();
        self.text(if empty { "جستجو در یادداشت، دسته یا مبلغ" } else { &s.query }, 318.0, 29.0, 14.0, if empty { 500 } else { 700 }, if empty { th.muted } else { th.ink }, Right);
        self.hit(16.0, 4.0, 358.0, 50.0, Action::Field(Target::Search));
        let found = self.d.search(&s.query);
        let mut y = 70.0;
        if found.is_empty() {
            self.text("چیزی پیدا نشد", 195.0, y + 40.0, 14.0, 600, th.muted, Center);
        } else {
            self.text(&format!("{} نتیجه", fa(found.len())), 366.0, y + 4.0, 12.0, 700, th.muted, Right);
            y += 22.0;
        }
        for t in found.into_iter().take(80) {
            self.tx_row(y, t);
            y += 72.0;
        }
        self.end = y + 60.0;
    }

    // ------------------------------------------------------------------ تنظیمات

    pub fn settings(&mut self, dark: bool) {
        let (th, d) = (self.th, self.d);
        self.card(16.0, 4.0, 358.0, 96.0, 24.0);
        self.icon(if dark { ic!("moon_fill") } else { ic!("sun_max_fill") }, 344.0, 30.0, 18.0, rgb(th.deep));
        self.text("ظاهر برنامه", 326.0, 30.0, 14.0, 700, th.ink, Right);
        self.segmented(30.0, 50.0, 330.0, 38.0, &["روشن", "تیره"], dark as usize, Action::Theme);
        let sort = if d.sort == 0 { "جدیدترین" } else { "بیشترین مبلغ" };
        let remind = if d.remind { "روشن" } else { "خاموش" };
        type Row = (&'static str, &'static str, String, u32, Action);
        let groups: Vec<(&str, Vec<Row>)> = vec![
            ("ترجیحات", vec![
                ("ترتیب نمایش", ic!("sort_down"), sort.into(), th.blue, Action::Sort),
                ("یادآور سررسید", ic!("bell_fill"), remind.into(), th.turq, Action::Remind),
                ("نمایش FPS", ic!("bolt_fill"), if self.s.fps_on { "روشن" } else { "خاموش" }.into(), th.blue, Action::Fps),
            ]),
            ("داده‌ها", vec![
                ("پشتیبان‌گیری", ic!("tray_arrow_up_fill"), "CSV".into(), th.blue, Action::Backup),
                ("بازیابی", ic!("tray_arrow_down_fill"), String::new(), th.deep, Action::Restore),
                ("داده‌ی نمونه", ic!("gift_fill"), String::new(), th.turq, Action::Demo),
                ("پاک کردن همه‌چیز", ic!("trash_fill"), if self.s.armed == Some(Action::Wipe) { "دوباره بزنید".into() } else { String::new() }, th.due, Action::Wipe),
            ]),
            ("درباره", vec![
                ("راهنما", ic!("question_circle_fill"), String::new(), th.turq, Action::Go(Page::Info(0))),
                ("امانت‌داری", ic!("lock_shield_fill"), String::new(), th.deep, Action::Go(Page::Info(1))),
                ("درباره‌ی پارا", ic!("info_circle_fill"), String::new(), th.blue, Action::Go(Page::Info(2))),
            ]),
        ];
        // کاشی‌های ابزار مالی، دو ستون
        self.text("ابزار مالی", 354.0, 122.0, 12.0, 800, th.muted, Right);
        let tiles: [(&str, &'static str, String, u32, Action); 6] = [
            ("دسته‌بندی‌ها", ic!("tag_fill"), format!("{} دسته", fa(d.cats.len())), 0xff9500, Action::Go(Page::Cats)),
            ("بودجه", ic!("chart_pie_fill"), format!("{} سقف", fa(d.budgets.len())), 0x007aff, Action::Go(Page::Budgets)),
            ("اهداف", ic!("flag_fill"), format!("{} هدف", fa(d.goals.len())), 0x34c759, Action::Go(Page::Goals)),
            ("تکرارشونده‌ها", ic!("repeat"), format!("{} مورد", fa(d.recs.len())), 0xaf52de, Action::Go(Page::Recs)),
            ("محاسبه‌گر وام", ic!("percent"), "قسط ماهانه".into(), 0xff2d55, Action::Go(Page::Loan)),
            ("تحلیل ماه", ic!("chart_bar_alt_fill"), "مقایسه و میانگین".into(), 0x5ac8fa, Action::Go(Page::Insights)),
        ];
        for (i, (name, svg, sub, hue, action)) in tiles.into_iter().enumerate() {
            let (col, row) = ((i % 2) as f32, (i / 2) as f32);
            let (x, ty) = (16.0 + (1.0 - col) * 183.0, 138.0 + row * 100.0);
            self.card(x, ty, 175.0, 92.0, 22.0);
            self.badge(x + 175.0 - 32.0, ty + 30.0, 38.0, svg, hue);
            self.text(name, x + 175.0 - 16.0, ty + 62.0, 14.0, 800, th.ink, Right);
            self.text(&sub, x + 175.0 - 16.0, ty + 79.0, 11.0, 500, th.muted, Right);
            self.hit(x, ty, 175.0, 92.0, action);
        }
        let mut y: f32 = 138.0 + 300.0 + 12.0;
        for (title, rows) in groups {
            self.text(title, 354.0, y + 8.0, 12.0, 800, th.muted, Right);
            y += 22.0;
            self.card(16.0, y, 358.0, rows.len() as f32 * 48.0, 22.0);
            let n = rows.len();
            for (i, (name, svg, value, hue, action)) in rows.into_iter().enumerate() {
                let cy = y + 24.0 + i as f32 * 48.0;
                self.badge(342.0, cy, 32.0, svg, hue);
                self.text(name, 314.0, cy, 14.0, 600, if hue == th.due { th.due } else { th.ink }, Right);
                self.icon(ic!("chevron_left"), 38.0, cy, 13.0, rgba(th.muted, 0.7));
                self.text(&value, 54.0, cy, 12.0, 500, th.muted, Left);
                self.hit(16.0, cy - 24.0, 358.0, 48.0, action);
                if i + 1 < n {
                    self.rect(32.0, cy + 24.0, 282.0, 0.75, 0.0, rgba(th.ink, 0.09));
                }
            }
            y += n as f32 * 48.0 + 14.0;
        }
        self.end = y + 190.0;
    }

    pub fn info(&mut self, kind: u8) {
        let th = self.th;
        let (title, body): (&str, &[&str]) = match kind {
            0 => ("راهنما", &[
                "دفتر مالی: با دکمه‌ی «ثبت تراکنش» هر هزینه یا درآمد را بنویسید. روی هر ردیف بزنید تا ویرایش یا حذف شود.",
                "تعهدات: وام، قسط و طلب‌ها را با سررسید ثبت کنید. «ثبت پرداخت» هم تعهد را کم می‌کند و هم یک هزینه در دفتر می‌نویسد.",
                "تحلیل: نمودار شش‌ماهه، سهم هر دسته و اهمیت خرج‌ها.",
                "حباب بالای دفتر: صفحه را از بالا به پایین بکشید تا خلاصه‌ی ماه مثل یک قطره‌ی مایع باز شود.",
                "قلم‌مو: شیشه‌ی مایع، جای دکمه‌ها و پس‌زمینه را تنظیم کنید.",
            ]),
            1 => ("امانت‌داری", &[
                "همه‌ی اطلاعات فقط روی همین گوشی ذخیره می‌شود و به هیچ سرور یا اینترنتی فرستاده نمی‌شود.",
                "برای نگه‌داری امن‌تر، از «پشتیبان‌گیری» یک فایل CSV بسازید. با «بازیابی» همان فایل جایگزین اطلاعات فعلی می‌شود.",
                "با پاک کردن داده‌های برنامه یا حذف آن، اطلاعات از بین می‌رود؛ پیش از آن پشتیبان بگیرید.",
            ]),
            _ => ("درباره‌ی پارا", &[
                "پارا دفتر مالی شخصی و آفلاین است.",
                "نوشته شده با Rust. شیشه‌ی مایع با کتابخانه‌ی liquid-rust، فونت دستخط، آیکون‌ها از Framework7 و نشان ارزها از cryptocurrency-icons.",
                "نسخه‌ی ۰٫۸",
            ]),
        };
        let _ = title;
        let mut y = 4.0;
        for p in body {
            let mut line = String::new();
            let mut lines = Vec::new();
            for w in p.split(' ') {
                if line.chars().count() + w.chars().count() > 34 {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line += w;
            }
            lines.push(line);
            let h = lines.len() as f32 * 24.0 + 24.0;
            self.card(16.0, y, 358.0, h, 22.0);
            for (i, l) in lines.iter().enumerate() {
                self.text(l, 350.0, y + 24.0 + i as f32 * 24.0, 13.0, 500, th.ink, Right);
            }
            y += h + 12.0;
        }
        self.end = y + 190.0;
    }

    // ------------------------------------------------------------------ کیبورد فارسی

    pub fn text_page(&mut self, kb_y: f32, title: &str) {
        let (th, s) = (self.th, self.s);
        let o = self.cy - 56.0;
        self.header(title, true);
        self.c.card(16.0, o + 84.0, 358.0, 64.0, 22.0, 0.86);
        let empty = s.text.is_empty();
        self.c.text(if empty { "بنویسید…" } else { &s.text }, 346.0, o + 116.0, 16.0, if empty { 500 } else { 700 }, rgb(if empty { th.muted } else { th.ink }), Right);
        let rows: [&str; 3] = if s.digits { ["۱۲۳۴۵۶۷۸۹۰", "-/:.،؟!()٪", ""] } else { ["ضصثقفغعهخحجچ", "شسیبلاتنمکگ", "ظطزرذدپوئژآ"] };
        for (r, row) in rows.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            let n = chars.len() as f32;
            let total = n * 29.0 + (n - 1.0) * 3.0;
            let right = (390.0 + total) / 2.0;
            for (i, ch) in chars.iter().enumerate() {
                let x = right - 29.0 - i as f32 * 32.0;
                let y = kb_y + r as f32 * 50.0;
                self.c.card(x, y, 29.0, 44.0, 9.0, 0.9);
                self.c.text(&ch.to_string(), x + 14.5, y + 22.0, 18.0, 600, rgb(th.ink), Center);
                self.hits.push((Rect::new(x - 1.5, y - 3.0, 32.0, 50.0), Action::Char(*ch)));
            }
        }
        let y = kb_y + 150.0;
        let mode = if s.digits { "ابج" } else { "۱۲۳" };
        for (x, w, label, a) in [(330.0, 44.0, mode, Action::Digits), (60.0, 50.0, "", Action::DelChar)] {
            self.c.card(x, y, w, 44.0, 12.0, 0.9);
            if a == Action::DelChar {
                self.c.icon(ic!("delete_left"), x + w / 2.0, y + 22.0, 22.0, rgb(th.ink));
            } else {
                self.c.text(label, x + w / 2.0, y + 22.0, 14.0, 800, rgb(th.deep), Center);
            }
            self.hits.push((Rect::new(x, y - 3.0, w, 50.0), a));
        }
        self.c.card(118.0, y, 204.0, 44.0, 12.0, 0.9);
        self.c.text("فاصله", 220.0, y + 22.0, 13.0, 600, rgb(th.muted), Center);
        self.hits.push((Rect::new(118.0, y - 3.0, 204.0, 50.0), Action::Space));
    }
}

/// نمودار خرج روزانه داخل کارت؛ با اندازه‌ی کارت کش می‌آید.
pub fn card(c: &mut Canvas, f: Rect, th: Th, glass: bool, daily: &[u64], mark: Option<usize>, k: f32) {
    let kh = f.height / 128.0;
    let total: u64 = daily.iter().sum();
    c.text("خرج روزانه", f.x + f.width - 20.0, f.y + 22.0 * kh, 13.0, 800, rgb(th.ink), Right);
    let note = match mark {
        Some(i) => format!("امروز {}", money(daily.get(i).copied().unwrap_or(0))),
        None => format!("مجموع {}", money(total)),
    };
    c.text(&note, f.x + 20.0, f.y + 22.0 * kh, 12.0, 700, rgb(th.deep), Left);
    let n = daily.len().max(2);
    let step = (f.width - 42.0) / (n - 1) as f32;
    let peak = daily.iter().copied().max().unwrap_or(0).max(1) as f32;
    for (i, v) in daily.iter().enumerate() {
        let x = f.x + f.width - 24.0 - i as f32 * step;
        let future = mark.is_some_and(|m| i > m);
        let (h, col) = if future {
            (5.0, rgba(th.soft, 0.18))
        } else {
            ((6.0 + 48.0 * *v as f32 / peak * k) * kh, if mark == Some(i) { rgb(th.deep) } else { rgba(th.turq, if glass { 0.8 } else { 0.6 }) })
        };
        c.rect(x, f.y + 98.0 * kh - h, step * 0.6, h, step * 0.3, col);
        let day = i + 1;
        if [1, 8, 15, 22, n].contains(&day) {
            c.text(&fa(day), x + step * 0.3, f.y + 113.0 * kh, 10.0, 600, rgb(th.muted), Center);
        }
    }
    let _ = bg::NAMES;
}
