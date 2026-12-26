// سرعة تحويل الزمن في راست وحدها: نانوثانية لكل تحويل.
use alif_time::from_epoch;
use std::time::Instant;

fn main() {
    let n = 5_000_000i64;
    let mut acc = 0i64;
    let t = Instant::now();
    for i in 0..n {
        let tm = from_epoch(1_700_000_000 + i);
        acc += tm.year + tm.day as i64 + tm.yday as i64;
    }
    let d = t.elapsed();
    println!("from_epoch: {:.2} ns/call (acc {acc})", d.as_nanos() as f64 / n as f64);
}
