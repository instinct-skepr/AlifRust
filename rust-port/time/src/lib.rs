// وحدة الوقت في راست: الجزء الحسابي وحده (تحويل الزمن إلى حقول، والتحقق من بنية الوقت).
// ما يلمس نظام التشغيل (localtime، clock_gettime، النوم) يبقى في C++.
// التكافؤ: tests/parity.rs يقارن مع الوقت.وقت() من بناء C++ بمنطقة UTC.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tm {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// الاثنين = 0، كما في قاموس الوقت في ألف
    pub wday: u32,
    /// يبدأ من 1
    pub yday: u32,
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap(y) { 29 } else { 28 },
        _ => 0,
    }
}

/// تحويل ثواني العصر إلى حقول زمن بتوقيت UTC (نفس ما يعطيه الوقت.وقت عند TZ=UTC)
pub fn from_epoch(secs: i64) -> Tm {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if month <= 2 {
        year += 1;
    }

    let yday = (1..month).map(|m| days_in_month(year, m)).sum::<u32>() + day;
    let wday = (days + 3).rem_euclid(7) as u32;

    Tm {
        year,
        month,
        day,
        hour: (rem / 3_600) as u32,
        minute: ((rem % 3_600) / 60) as u32,
        second: (rem % 60) as u32,
        wday,
        yday,
    }
}

/// نفس تحقق checktm في TimeModule.cpp برسائله العربية
pub fn check_tm(tm: &Tm) -> Result<(), &'static str> {
    if tm.month < 1 || tm.month > 12 {
        return Err("الشهر المدخل خارج النطاق السنوي");
    }
    if tm.day < 1 || tm.day > 31 {
        return Err("اليوم المدخل خارج النطاق الشهري");
    }
    if tm.hour > 23 {
        return Err("الساعة المدخلة خارج النطاق اليومي");
    }
    if tm.minute > 59 {
        return Err("الدقيقة المدخلة خارج نطاق الساعة");
    }
    if tm.second > 61 {
        return Err("الثانية المدخلة خارج نطاق الدقيقة");
    }
    if tm.yday > 365 {
        return Err("اليوم المدخل خارج نطاق السنة");
    }
    Ok(())
}
