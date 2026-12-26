// تكافؤ وحدة الرياضيات في راست مع بناء C++: نفس المدخلات تعطي نفس النتيجة.
// المرجع مولّد بـ rust-port/math/tools/gen_golden.alif ومحفوظ في tests/golden.txt.
use alif_math as m;

fn rows() -> Vec<Vec<String>> {
    include_str!("golden.txt")
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('|').map(|c| c.trim().to_string()).collect())
        .collect()
}

#[test]
fn matches_cpp_reference() {
    let rows = rows();
    assert!(rows.len() > 60, "golden.txt should hold the full battery");
    for r in rows {
        let name = r[0].as_str();
        let a: f64 = r[1].parse().unwrap_or(f64::NAN);
        let b: &str = r[2].as_str();
        let want = r[3].as_str();
        match name {
            "جيب" => assert_eq!(m::sin(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "تجيب" => assert_eq!(m::cos(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "ظل" => assert_eq!(m::tan(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "مطلقة" => assert_eq!(m::abs(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "درجة" => assert_eq!(m::degrees(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "راديان" => assert_eq!(m::radians(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "جذر" => assert_eq!(m::sqrt(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "اس" => assert_eq!(m::exp(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "لوغ" => assert_eq!(m::ln(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "حد_اعلى" => assert_eq!(m::ceil(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "حد_ادنى" => assert_eq!(m::floor(a), want.parse::<f64>().unwrap(), "{name} {a}"),
            "مسافة" => {
                let left: Vec<f64> = r[1].split(',').map(|v| v.parse().unwrap()).collect();
                let right: Vec<f64> = b.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(m::dist(&left, &right).unwrap(), want.parse::<f64>().unwrap(), "{name}");
            }
            "مضروب" => assert_eq!(m::factorial(r[1].parse::<i64>().unwrap()).unwrap(), want.parse::<u64>().unwrap(), "{name} {a}"),
            "قم_اكبر" => assert_eq!(m::gcd(r[1].parse::<i64>().unwrap(), b.parse::<i64>().unwrap()), want.parse::<i64>().unwrap(), "{name}"),
            "قم_اصغر" => assert_eq!(m::lcm(r[1].parse::<i64>().unwrap(), b.parse::<i64>().unwrap()), want.parse::<i64>().unwrap(), "{name}"),
            other => panic!("unknown function in golden: {other}"),
        }
    }
}

#[test]
fn rejects_bad_input() {
    assert!(m::factorial(-1).is_err());
    assert!(m::factorial(30).is_err(), "21! overflows u64 like the C++ overflow error");
    assert!(m::dist(&[1.0], &[1.0, 2.0]).is_err());
}
