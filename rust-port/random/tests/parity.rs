// تكافؤ نواة العشوائي في راست مع بناء C++: نفس البذرة تعطي نفس التسلسل.
// المرجع مولّد بـ rust-port/random/tools/gen_golden.alif ومحفوظ في tests/golden.txt.
use alif_random::Random;

fn rows() -> Vec<Vec<String>> {
    include_str!("golden.txt")
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split(',').map(|c| c.trim().to_string()).collect())
        .collect()
}

#[test]
fn bits_and_floats_match_cpp() {
    let rows = rows();
    assert_eq!(rows.len(), 5, "golden.txt must hold five seeds");
    for row in rows {
        let seed: u64 = row[0].parse().unwrap();
        let mut r = Random::from_int(seed);
        for (i, cell) in row[1..6].iter().enumerate() {
            let want: u32 = cell.parse().unwrap();
            assert_eq!(r.getrandbits(32), want, "seed {seed} bits #{i}");
        }
        let mut r = Random::from_int(seed);
        for (i, cell) in row[6..9].iter().enumerate() {
            let want: f64 = cell.parse().unwrap();
            assert_eq!(r.random(), want, "seed {seed} float #{i}");
        }
    }
}

#[test]
fn stream_continues_past_the_first_block() {
    // 624 قيمة تساوي أول تفويفة كاملة؛ القيمة 625 تختبر إعادة التدوير
    let mut r = Random::from_int(42);
    let first: Vec<u32> = (0..700).map(|_| r.gen_u32()).collect();
    let mut r2 = Random::from_int(42);
    let again: Vec<u32> = (0..700).map(|_| r2.gen_u32()).collect();
    assert_eq!(first, again);
    assert_ne!(first[623], first[624]);
}
