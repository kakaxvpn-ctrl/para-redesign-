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
