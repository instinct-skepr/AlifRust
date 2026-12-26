// سرعة دوال الرياضيات في راست وحدها (بدون مفسّر): نانوثانية لكل نداء.
use alif_math as m;
use std::time::Instant;

fn bench(name: &str, f: impl Fn(f64) -> f64) {
    let n = 5_000_000u32;
    let mut acc = 0.0f64;
    let mut x = 0.5f64;
    let t = Instant::now();
    for _ in 0..n {
        acc += f(x);
        x += 0.000001;
    }
    let d = t.elapsed();
    println!("{name}: {:.2} ns/call (acc {:.6})", d.as_nanos() as f64 / n as f64, acc);
}

fn main() {
    bench("جيب", m::sin);
    bench("جذر", m::sqrt);
    bench("لوغ", m::ln);
    bench("اس", m::exp);
    bench("درجة", m::degrees);
}
