//! Separate finite acquisition from the quantizer's own error.
fn step(previous: f64, x: f64, a: f64, levels: u32) -> (f64, u32, f64, f64) {
    assert!((0.0..=1.0).contains(&a) && levels >= 2);
    let y = a * previous + (1.0 - a) * x;
    let l = f64::from(levels);
    let code = (l * y).floor().clamp(0.0, l - 1.0) as u32;
    let decoded = (f64::from(code) + 0.5) / l;
    (y, code, y - x, decoded - y)
}
fn main() {
    let (mut traces, mut points) = (0, 0);
    for (p, q) in [(0_i32, 1_i32), (1, 4), (3, 4), (1, 1)] {
        let a = f64::from(p) / f64::from(q);
        for word in 0..3125 {
            let xs: [i32; 5] = std::array::from_fn(|k| word / 5_i32.pow(k as u32) % 5);
            let mut last = 0.0;
            for (k, &x) in xs.iter().enumerate() {
                let target = f64::from(x) / 4.0;
                let n = k as u32 + 1;
                let (y, code, e_acq, e_quant) = step(last, target, a, 8);
                let sum: i32 = xs[..=k].iter().enumerate().map(|(j, &x)| {
                    p.pow(k as u32 - j as u32) * q.pow(j as u32) * x
                }).sum();
                let numerator = (q - p) * sum;
                let denominator = 4 * q.pow(n);
                assert_eq!(y, f64::from(numerator) / f64::from(denominator));
                assert_eq!(code, (8 * numerator / denominator).min(7) as u32);
                assert!(e_quant.abs() <= 1.0 / 16.0);
                assert_eq!(e_acq + e_quant, (f64::from(code) + 0.5) / 8.0 - target);
                points += 1;
                last = y;
            }
            traces += 1;
        }
    }
    assert_eq!((traces, points), (12500, 62500));
    let (_, code, e, _) = step(0.0, 0.5, 1.0 / 8192.0, 4096);
    assert_eq!(code, 2047);
    assert!(e.abs() < 0.5 / 4096.0);
    println!("12,500 traces; 62,500 samples; acquisition and quantization verified separately");
    println!("2 us, tau 0.25 us: {:.3} LSB before quantization", 4096.0 * (-8.0_f64).exp());
    println!("Half-LSB acquisition budget does not imply equal code: 2047 versus 2048");
}
