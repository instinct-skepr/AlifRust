// تكافؤ تحويل الزمن في راست مع الوقت.وقت() من بناء C++ بمنطقة UTC.
use alif_time as t;

fn rows() -> Vec<Vec<i64>> {
    include_str!("golden.txt")
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('|').map(|c| c.trim().parse().unwrap()).collect())
        .collect()
}

#[test]
fn fields_match_cpp_localtime_utc() {
    let rows = rows();
    assert_eq!(rows.len(), 13, "golden.txt must hold every timestamp");
    for r in rows {
        let tm = t::from_epoch(r[0]);
        assert_eq!(tm.year, r[1], "year for {}", r[0]);
        assert_eq!(tm.month as i64, r[2], "month for {}", r[0]);
        assert_eq!(tm.day as i64, r[3], "day for {}", r[0]);
        assert_eq!(tm.hour as i64, r[4], "hour for {}", r[0]);
        assert_eq!(tm.minute as i64, r[5], "minute for {}", r[0]);
        assert_eq!(tm.second as i64, r[6], "second for {}", r[0]);
        assert_eq!(tm.wday as i64, r[7], "wday for {}", r[0]);
        assert_eq!(tm.yday as i64, r[8], "yday for {}", r[0]);
    }
}

#[test]
fn leap_years_and_edges() {
    let leap = t::from_epoch(951_782_400);
    assert_eq!((leap.year, leap.month, leap.day), (2000, 2, 29));
    assert_eq!(t::from_epoch(951_782_400 + 86_400).month, 3);
    assert_eq!(t::from_epoch(-1).year, 1969);
}

#[test]
fn check_tm_matches_cpp_messages() {
    let mut tm = t::from_epoch(0);
    assert!(t::check_tm(&tm).is_ok());
    tm.month = 13;
    assert_eq!(t::check_tm(&tm), Err("الشهر المدخل خارج النطاق السنوي"));
    tm = t::from_epoch(0);
    tm.second = 62;
    assert_eq!(t::check_tm(&tm), Err("الثانية المدخلة خارج نطاق الدقيقة"));
}
