//! هسته‌ی برنامه: منطق خالص، بدون هیچ وابستگی گرافیکی.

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

/// روز از ۱۹۷۰/۱/۱ میلادی ← تاریخ میلادی.
fn civil(days: i64) -> (i64, usize, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as usize, d)
}

fn days_of(gy: i64, gm: i64, gd: i64) -> i64 {
    let y = gy - i64::from(gm <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if gm > 2 { gm - 3 } else { gm + 9 }) + 2) / 5 + gd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// روز شماره‌ی `days` (از ۱۹۷۰) به‌صورت (سال، ماه، روز) شمسی.
pub fn to_jalali(days: i32) -> (i32, i32, i32) {
    let (y, m, d) = civil(i64::from(days));
    let (jy, jm, jd) = jalali(y, m, d);
    (jy as i32, jm as i32, jd as i32)
}

/// تاریخ شمسی به شماره‌ی روز؛ روزِ بیرون از ماه به ماه بعد می‌رود.
pub fn from_jalali(jy: i32, jm: i32, jd: i32) -> i32 {
    let (jy, jm) = (jy + (jm - 1).div_euclid(12), (jm - 1).rem_euclid(12) + 1);
    let mut days = days_of(i64::from(jy) + 621, 3, 21) as i32 + (jm - 1) * 31 - (jm - 7).max(0) + jd - 1;
    for _ in 0..60 {
        match to_jalali(days).cmp(&(jy, jm, jd)) {
            std::cmp::Ordering::Less => days += 1,
            std::cmp::Ordering::Greater => days -= 1,
            std::cmp::Ordering::Equal => break,
        }
    }
    days
}

pub fn month_len(jy: i32, jm: i32) -> i32 {
    from_jalali(jy, jm + 1, 1) - from_jalali(jy, jm, 1)
}

/// ۰ شنبه … ۶ جمعه
pub fn weekday(days: i32) -> i32 {
    (days + 5).rem_euclid(7)
}

pub const MONTHS: [&str; 12] = ["فروردین", "اردیبهشت", "خرداد", "تیر", "مرداد", "شهریور", "مهر", "آبان", "آذر", "دی", "بهمن", "اسفند"];
pub const WEEK: [&str; 7] = ["ش", "ی", "د", "س", "چ", "پ", "ج"];

/// امروز به وقت ایران (+۳:۳۰).
pub fn today() -> i32 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    ((secs + 12600) / 86400) as i32
}

/// «۱۴۰۵/۰۹/۲۴»
pub fn date_text(days: i32) -> String {
    let (y, m, d) = to_jalali(days);
    fa(format!("{y}/{m:02}/{d:02}"))
}

/// «۲۴ آذر»
pub fn day_month(days: i32) -> String {
    let (_, m, d) = to_jalali(days);
    format!("{} {}", fa(d), MONTHS[m as usize - 1])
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
    fn calendar() {
        let d = from_jalali(1405, 9, 24);
        assert_eq!(to_jalali(d), (1405, 9, 24));
        assert_eq!(to_jalali(d + 7), (1405, 10, 1));
        assert_eq!(month_len(1405, 9), 30);
        assert_eq!(month_len(1405, 1), 31);
        assert_eq!(month_len(1404, 12), 29);
        assert_eq!(month_len(1403, 12), 30);
        assert_eq!(from_jalali(1405, 13, 1), from_jalali(1406, 1, 1));
        assert_eq!(weekday(from_jalali(1405, 9, 24)), 3); // سه‌شنبه
        for n in 20000..20400 {
            let (y, m, dd) = to_jalali(n);
            assert_eq!(from_jalali(y, m, dd), n);
        }
    }

    #[test]
    fn dates() {
        assert_eq!(jalali(2026, 12, 13), (1405, 9, 22));
        assert_eq!(jalali(2026, 3, 21), (1405, 1, 1));
    }
}

/// قسط ماهانه‌ی وام با سود مرکب؛ `annual` درصد سالانه است.
pub fn loan_installment(principal: u64, annual: f64, months: u32) -> u64 {
    if months == 0 || principal == 0 {
        return 0;
    }
    let (p, n, r) = (principal as f64, f64::from(months), annual / 1200.0);
    let m = if r.abs() < 1e-12 { p / n } else { p * r / (1.0 - (1.0 + r).powf(-n)) };
    m.round() as u64
}

#[cfg(test)]
mod loan_tests {
    use super::*;
    #[test]
    fn installment() {
        assert_eq!(loan_installment(12_000, 0.0, 12), 1_000);
        // ۱۰۰ میلیون، ۲۳٪ سالانه، ۱۲ ماه
        let m = loan_installment(100_000_000, 23.0, 12);
        assert!((9_400_000..9_500_000).contains(&m), "{m}");
        assert_eq!(loan_installment(0, 10.0, 12), 0);
    }
}
