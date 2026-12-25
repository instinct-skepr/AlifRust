// قياس سرعة النواة في راست وحدها (بدون مفسّر): نانوثانية لكل سحب.
use alif_random::Random;
use std::time::Instant;

fn main() {
    let n = 10_000_000u32;
    let mut r = Random::from_int(42);
    let t = Instant::now();
    let mut acc = 0u32;
    for _ in 0..n {
        acc = acc.wrapping_add(r.gen_u32());
    }
    let d = t.elapsed();
    println!("gen_u32: {} ns/draw (acc {acc})", d.as_nanos() as f64 / n as f64);

    let mut r = Random::from_int(42);
    let t = Instant::now();
    let mut acc = 0.0f64;
    for _ in 0..n {
        acc += r.random();
    }
    let d = t.elapsed();
    println!("random: {} ns/call (acc {acc})", d.as_nanos() as f64 / n as f64);
}
