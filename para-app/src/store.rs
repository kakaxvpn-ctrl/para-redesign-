//! داده‌های برنامه: تراکنش، دسته‌بندی و تعهد. همه روی خود گوشی ذخیره می‌شود.
use crate::core::{from_jalali, to_jalali};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Tx {
    pub id: u32,
    pub income: bool,
    pub amount: u64,
    pub cat: u32,
    /// ۰ غیرضروری، ۱ نیمه‌ضروری، ۲ ضروری
    pub imp: u8,
    pub day: i32,
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Cat {
    pub id: u32,
    pub name: String,
    pub icon: usize,
    pub income: bool,
    /// دسته‌های ساخته‌شده توسط خود برنامه (پرداخت و دریافت تعهد) حذف نمی‌شوند.
    pub fixed: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Debt {
    pub id: u32,
    pub name: String,
    /// `true` یعنی طلب من، `false` یعنی بدهی من
    pub owed_to_me: bool,
    pub total: u64,
    pub paid: u64,
    pub due: i32,
    /// مبلغ هر قسط؛ صفر یعنی بدون قسط
    pub installment: u64,
}

impl Debt {
    pub fn left(&self) -> u64 {
        self.total.saturating_sub(self.paid)
    }
    pub fn settled(&self) -> bool {
        self.paid >= self.total
    }
}

pub const CAT_PAY: u32 = 1;
pub const CAT_RECEIVE: u32 = 2;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Data {
    pub txs: Vec<Tx>,
    pub debts: Vec<Debt>,
    pub cats: Vec<Cat>,
    pub next: u32,
    /// ۰ جدیدترین، ۱ بیشترین مبلغ
    pub sort: u8,
    pub remind: bool,
}

impl Default for Data {
    fn default() -> Self {
        let cat = |id, name: &str, icon, income, fixed| Cat { id, name: name.into(), icon, income, fixed };
        Self {
            txs: Vec::new(),
            debts: Vec::new(),
            cats: vec![
                cat(CAT_PAY, "پرداخت تعهد", 5, false, true),
                cat(CAT_RECEIVE, "دریافت طلب", 5, true, true),
                cat(3, "خوراک", 2, false, false),
                cat(4, "حمل‌ونقل", 1, false, false),
                cat(5, "قبوض", 4, false, false),
                cat(6, "مسکن", 6, false, false),
                cat(7, "خرید", 0, false, false),
                cat(8, "سلامت", 9, false, false),
                cat(9, "سایر", 8, false, false),
                cat(10, "حقوق", 3, true, false),
                cat(11, "پاداش", 5, true, false),
                cat(12, "سایر درآمدها", 7, true, false),
            ],
            next: 100,
            sort: 0,
            remind: true,
        }
    }
}

/// بازه‌ی روزهای یک ماه شمسی: [اول، اولِ ماه بعد)
pub fn month_span(jy: i32, jm: i32) -> (i32, i32) {
    (from_jalali(jy, jm, 1), from_jalali(jy, jm + 1, 1))
}

impl Data {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Ok(s) = serde_json::to_string(self) {
            // اول در فایل موقت می‌نویسیم تا قطع شدن برق فایل اصلی را خراب نکند.
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, path);
            }
        }
    }

    fn id(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    pub fn cat(&self, id: u32) -> Option<&Cat> {
        self.cats.iter().find(|c| c.id == id)
    }

    pub fn cat_name(&self, id: u32) -> &str {
        self.cat(id).map_or("بدون دسته", |c| c.name.as_str())
    }

    pub fn cats_of(&self, income: bool) -> impl Iterator<Item = &Cat> {
        self.cats.iter().filter(move |c| c.income == income && !c.fixed)
    }

    pub fn default_cat(&self, income: bool) -> u32 {
        self.cats_of(income).next().map_or(0, |c| c.id)
    }

    pub fn upsert_tx(&mut self, mut tx: Tx) -> u32 {
        if let Some(old) = self.txs.iter_mut().find(|t| t.id == tx.id) {
            *old = tx;
            return old.id;
        }
        tx.id = self.id();
        let id = tx.id;
        self.txs.push(tx);
        id
    }

    pub fn delete_tx(&mut self, id: u32) {
        self.txs.retain(|t| t.id != id);
    }

    pub fn add_debt(&mut self, mut debt: Debt) -> u32 {
        debt.id = self.id();
        let id = debt.id;
        self.debts.push(debt);
        id
    }

    pub fn delete_debt(&mut self, id: u32) {
        self.debts.retain(|d| d.id != id);
    }

    pub fn add_cat(&mut self, name: &str, icon: usize, income: bool) -> u32 {
        let id = self.id();
        self.cats.push(Cat { id, name: name.into(), icon, income, fixed: false });
        id
    }

    /// حذف دسته؛ تراکنش‌های آن به «سایر» می‌روند.
    pub fn delete_cat(&mut self, id: u32) {
        let Some(cat) = self.cat(id).filter(|c| !c.fixed).cloned() else { return };
        self.cats.retain(|c| c.id != id);
        let other = self.cats_of(cat.income).last().map_or(0, |c| c.id);
        for t in self.txs.iter_mut().filter(|t| t.cat == id) {
            t.cat = other;
        }
    }

    /// پرداخت یا دریافت بخشی از تعهد؛ یک تراکنش هم ثبت می‌کند. مبلغِ واقعاً پذیرفته‌شده را برمی‌گرداند.
    pub fn pay(&mut self, id: u32, amount: u64, today: i32) -> u64 {
        let Some(i) = self.debts.iter().position(|d| d.id == id) else { return 0 };
        let amount = amount.min(self.debts[i].left());
        if amount == 0 {
            return 0;
        }
        let d = &mut self.debts[i];
        d.paid += amount;
        // پرداخت یک قسط کامل، سررسید را یک ماه جلو می‌برد.
        if d.installment > 0 && amount >= d.installment && !d.settled() {
            let (y, m, dd) = to_jalali(d.due);
            d.due = from_jalali(y, m + 1, dd.min(29));
        }
        let (income, name) = (d.owed_to_me, d.name.clone());
        let tx = Tx { id: 0, income, amount, cat: if income { CAT_RECEIVE } else { CAT_PAY }, imp: 2, day: today, note: name };
        self.upsert_tx(tx);
        amount
    }

    pub fn month_txs(&self, jy: i32, jm: i32) -> Vec<&Tx> {
        let (a, b) = month_span(jy, jm);
        let mut v: Vec<&Tx> = self.txs.iter().filter(|t| (a..b).contains(&t.day)).collect();
        match self.sort {
            1 => v.sort_by(|x, y| y.amount.cmp(&x.amount).then(y.id.cmp(&x.id))),
            _ => v.sort_by(|x, y| y.day.cmp(&x.day).then(y.id.cmp(&x.id))),
        }
        v
    }

    /// (درآمد، هزینه) در بازه‌ی روزها
    pub fn totals(&self, from: i32, to: i32) -> (u64, u64) {
        self.txs.iter().filter(|t| (from..to).contains(&t.day)).fold((0, 0), |(i, e), t| if t.income { (i + t.amount, e) } else { (i, e + t.amount) })
    }

    /// هزینه‌ی هر روز یک ماه
    pub fn daily(&self, jy: i32, jm: i32) -> Vec<u64> {
        let (a, b) = month_span(jy, jm);
        let mut v = vec![0u64; (b - a) as usize];
        for t in self.txs.iter().filter(|t| !t.income && (a..b).contains(&t.day)) {
            v[(t.day - a) as usize] += t.amount;
        }
        v
    }

    pub fn search(&self, q: &str) -> Vec<&Tx> {
        let q = q.trim();
        let mut v: Vec<&Tx> = self
            .txs
            .iter()
            .filter(|t| q.is_empty() || t.note.contains(q) || self.cat_name(t.cat).contains(q) || t.amount.to_string() == q)
            .collect();
        v.sort_by(|a, b| b.day.cmp(&a.day).then(b.id.cmp(&a.id)));
        v
    }

    /// تعهدهای جاری که تا `days` روز دیگر سررسید می‌شوند (یا گذشته‌اند).
    pub fn due_soon(&self, today: i32, days: i32) -> usize {
        self.debts.iter().filter(|d| !d.settled() && d.due <= today + days).count()
    }

    pub fn sorted_debts(&self, filter: usize) -> Vec<&Debt> {
        let mut v: Vec<&Debt> = self.debts.iter().filter(|d| match filter { 0 => !d.settled(), 1 => d.settled(), _ => true }).collect();
        v.sort_by_key(|d| (d.settled(), d.due, d.id));
        v
    }

    /// (طلب، بدهی) جاری
    pub fn debt_totals(&self) -> (u64, u64) {
        self.debts.iter().filter(|d| !d.settled()).fold((0, 0), |(a, b), d| if d.owed_to_me { (a + d.left(), b) } else { (a, b + d.left()) })
    }

    // ---- پشتیبان CSV ----

    pub fn to_csv(&self) -> String {
        let clean = |s: &str| s.replace([',', '\n', '\r'], " ");
        let mut out = String::from("\u{feff}kind,id,income,amount,category,importance,day,note\n");
        for t in &self.txs {
            out += &format!("T,{},{},{},{},{},{},{}\n", t.id, t.income as u8, t.amount, clean(self.cat_name(t.cat)), t.imp, t.day, clean(&t.note));
        }
        out += "kind,id,owed_to_me,total,paid,due,installment,name\n";
        for d in &self.debts {
            out += &format!("D,{},{},{},{},{},{},{}\n", d.id, d.owed_to_me as u8, d.total, d.paid, d.due, d.installment, clean(&d.name));
        }
        out
    }

    /// جایگزینی تراکنش‌ها و تعهدها با فایل پشتیبان؛ تعداد ردیف‌های خوانده‌شده.
    pub fn restore_csv(&mut self, text: &str) -> usize {
        let (mut txs, mut debts) = (Vec::new(), Vec::new());
        let mut cats = self.cats.clone();
        let mut next = self.next;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let f: Vec<&str> = line.splitn(8, ',').collect();
            if f.len() < 8 {
                continue;
            }
            match f[0] {
                "T" => {
                    let (Ok(id), Ok(amount), Ok(imp), Ok(day)) = (f[1].parse(), f[3].parse(), f[5].parse(), f[6].parse()) else { continue };
                    let income = f[2] == "1";
                    let cat = match cats.iter().find(|c| c.name == f[4] && c.income == income) {
                        Some(c) => c.id,
                        None => {
                            next += 1;
                            cats.push(Cat { id: next, name: f[4].into(), icon: 8, income, fixed: false });
                            next
                        }
                    };
                    txs.push(Tx { id, income, amount, cat, imp, day, note: f[7].into() });
                }
                "D" => {
                    let (Ok(id), Ok(total), Ok(paid), Ok(due), Ok(installment)) = (f[1].parse(), f[3].parse(), f[4].parse(), f[5].parse(), f[6].parse()) else { continue };
                    debts.push(Debt { id, name: f[7].into(), owed_to_me: f[2] == "1", total, paid, due, installment });
                }
                _ => {}
            }
        }
        let n = txs.len() + debts.len();
        if n > 0 {
            self.next = next.max(txs.iter().map(|t| t.id).chain(debts.iter().map(|d| d.id)).max().unwrap_or(0)) + 1;
            (self.txs, self.debts, self.cats) = (txs, debts, cats);
        }
        n
    }

    /// داده‌ی نمونه برای دیدن برنامه.
    pub fn demo(&mut self, today: i32) {
        let (y, m, _) = to_jalali(today);
        let c = |name: &str, d: &Data| d.cats.iter().find(|c| c.name == name).map_or(0, |c| c.id);
        let rows: [(&str, bool, u64, i32, &str, u8); 14] = [
            ("خوراک", false, 245_000, 0, "خرید روزانه", 2),
            ("حقوق", true, 28_000_000, -1, "واریز به حساب ملت", 2),
            ("حمل‌ونقل", false, 85_000, -2, "تاکسی", 1),
            ("قبوض", false, 1_200_000, -4, "قبض برق و گاز", 2),
            ("خرید", false, 3_400_000, -5, "کفش", 0),
            ("خوراک", false, 620_000, -6, "رستوران", 0),
            ("مسکن", false, 6_000_000, -8, "اجاره‌ی منزل", 2),
            ("سلامت", false, 760_000, -9, "دارو و ویزیت", 2),
            ("خوراک", false, 410_000, -11, "میوه و سبزی", 2),
            ("پاداش", true, 2_500_000, -12, "پاداش پروژه", 1),
            ("حمل‌ونقل", false, 140_000, -14, "بنزین", 1),
            ("خوراک", false, 330_000, -16, "خرید هفتگی", 2),
            ("خرید", false, 980_000, -20, "لوازم منزل", 1),
            ("خوراک", false, 275_000, -26, "نان و لبنیات", 2),
        ];
        for (cat, income, amount, ago, note, imp) in rows {
            let cat = c(cat, self);
            self.upsert_tx(Tx { id: 0, income, amount, cat, imp, day: today + ago, note: note.into() });
        }
        let _ = (y, m);
        self.add_debt(Debt { id: 0, name: "سارا".into(), owed_to_me: true, total: 5_000_000, paid: 1_500_000, due: today - 7, installment: 0 });
        self.add_debt(Debt { id: 0, name: "وام بانک".into(), owed_to_me: false, total: 30_000_000, paid: 12_000_000, due: today + 9, installment: 3_000_000 });
    }
}

pub fn data_path(settings: &Option<PathBuf>) -> Option<PathBuf> {
    settings.as_ref().map(|p| p.with_file_name("data.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_flow() {
        let today = from_jalali(1405, 9, 24);
        let mut d = Data::default();
        d.demo(today);
        let (a, b) = month_span(1405, 9);
        let (inc, exp) = d.totals(a, b);
        assert!(inc > 0 && exp > 0);
        let debt = d.debts.iter().find(|x| x.name == "وام بانک").unwrap().clone();
        let before = d.txs.len();
        assert_eq!(d.pay(debt.id, 3_000_000, today), 3_000_000);
        let after = d.debts.iter().find(|x| x.id == debt.id).unwrap().clone();
        assert_eq!(after.paid, 15_000_000);
        assert!(after.due > debt.due, "قسط کامل سررسید را جلو می‌برد");
        assert_eq!(d.txs.len(), before + 1);
        assert_eq!(d.pay(debt.id, 99_000_000, today), after.left());
        assert!(d.debts.iter().find(|x| x.id == debt.id).unwrap().settled());
    }

    #[test]
    fn csv_roundtrip() {
        let mut d = Data::default();
        d.demo(from_jalali(1405, 9, 24));
        let csv = d.to_csv();
        let mut e = Data::default();
        let n = e.restore_csv(&csv);
        assert_eq!(n, d.txs.len() + d.debts.len());
        assert_eq!(e.txs.len(), d.txs.len());
        assert_eq!(e.txs.iter().map(|t| t.amount).sum::<u64>(), d.txs.iter().map(|t| t.amount).sum::<u64>());
        assert!(e.upsert_tx(Tx { id: 0, income: false, amount: 1, cat: 3, imp: 0, day: 0, note: String::new() }) > d.next);
    }

    #[test]
    fn deleting_a_category_keeps_transactions() {
        let mut d = Data::default();
        let c = d.add_cat("ورزش", 0, false);
        d.upsert_tx(Tx { id: 0, income: false, amount: 5, cat: c, imp: 0, day: 1, note: String::new() });
        d.delete_cat(c);
        assert!(d.cat(c).is_none() && d.txs[0].cat != c && d.cat(d.txs[0].cat).is_some());
        d.delete_cat(CAT_PAY);
        assert!(d.cat(CAT_PAY).is_some(), "دسته‌ی ثابت حذف نمی‌شود");
    }
}
