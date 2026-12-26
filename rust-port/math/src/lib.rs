// وحدة الرياضيات في راست، منقولة من source/Modules/MathModule.cpp
// الدوال العددية نفسها من libm عبر std، والثوابت من ALIF_MATH_*.
// التكافؤ: tests/parity.rs يقارن مع قيم مولدة من بناء C++ عبر tools/gen_golden.alif.

pub const PI: f64 = std::f64::consts::PI;
pub const E: f64 = std::f64::consts::E;
pub const TAU: f64 = std::f64::consts::TAU;

pub fn sin(x: f64) -> f64 { x.sin() }
pub fn cos(x: f64) -> f64 { x.cos() }
pub fn tan(x: f64) -> f64 { x.tan() }
pub fn abs(x: f64) -> f64 { x.abs() }
pub fn sqrt(x: f64) -> f64 { x.sqrt() }
pub fn exp(x: f64) -> f64 { x.exp() }
pub fn ln(x: f64) -> f64 { x.ln() }
pub fn ceil(x: f64) -> f64 { x.ceil() }
pub fn floor(x: f64) -> f64 { x.floor() }

pub fn degrees(x: f64) -> f64 { x * (180.0 / PI) }
pub fn radians(x: f64) -> f64 { x * (PI / 180.0) }

/// مسافة إقليدية بين نقطتين بنفس البعد؛ الأبعاد المختلفة خطأ كما في الأصل
pub fn dist(a: &[f64], b: &[f64]) -> Result<f64, String> {
    if a.len() != b.len() {
        return Err("مسافة(): يجب أن يكون للنقطتين نفس عدد الإحداثيات".to_string());
    }
    let mut total = 0.0f64;
    for (x, y) in a.iter().zip(b.iter()) {
        let d = x - y;
        total += d * d;
    }
    Ok(total.sqrt())
}

/// المضروب لعدد صحيح غير سالب، مع رفض الفائض كما يرفع الأصل خطأ_فائض
pub fn factorial(n: i64) -> Result<u64, String> {
    if n < 0 {
        return Err("المضروب(): لا يُعرَّف على الأعداد السالبة".to_string());
    }
    let mut acc: u64 = 1;
    for i in 2..=n as u64 {
        acc = acc.checked_mul(i).ok_or("خطأ في المدى الرياضي")?;
    }
    Ok(acc)
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut x, mut y) = (a.abs(), b.abs());
    while y != 0 {
        let t = y;
        y = x % y;
        x = t;
    }
    x
}

pub fn lcm(a: i64, b: i64) -> i64 {
    let g = gcd(a, b);
    if g == 0 { 0 } else { (a / g * b).abs() }
}
