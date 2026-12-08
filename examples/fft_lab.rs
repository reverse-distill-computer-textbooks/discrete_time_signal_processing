//! No-dependency radix-2 FFT with direct DFT, inverse and Parseval checks.
use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default)]
struct C { re: f64, im: f64 }
impl C {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn unit(angle: f64) -> Self { Self::new(angle.cos(), angle.sin()) }
    fn conjugate(self) -> Self { Self::new(self.re, -self.im) }
    fn power(self) -> f64 { self.re * self.re + self.im * self.im }
    fn scale(self, s: f64) -> Self { Self::new(self.re * s, self.im * s) }
}
impl Add for C {
    type Output = C;
    fn add(self, b: C) -> C { C::new(self.re + b.re, self.im + b.im) }
}
impl Sub for C {
    type Output = C;
    fn sub(self, b: C) -> C { C::new(self.re - b.re, self.im - b.im) }
}
impl Mul for C {
    type Output = C;
    fn mul(self, b: C) -> C {
        C::new(self.re * b.re - self.im * b.im, self.re * b.im + self.im * b.re)
    }
}
fn dft(x: &[C]) -> Vec<C> {
    (0..x.len()).map(|k| {
        x.iter().enumerate().fold(C::default(), |acc, (j, &v)| {
            acc + v * C::unit(-TAU * k as f64 * j as f64 / x.len() as f64)
        })
    }).collect()
}
fn fft(x: &[C]) -> Result<Vec<C>, &'static str> {
    if !x.len().is_power_of_two() { return Err("expected nonempty power-of-two length"); }
    if x.len() == 1 { return Ok(x.to_vec()); }
    let even: Vec<_> = x.iter().step_by(2).copied().collect();
    let odd: Vec<_> = x.iter().skip(1).step_by(2).copied().collect();
    let even = fft(&even)?;
    let odd = fft(&odd)?;
    let mut y = vec![C::default(); x.len()];
    for (k, (a, b)) in even.into_iter().zip(odd).enumerate() {
        let t = b * C::unit(-TAU * k as f64 / x.len() as f64);
        y[k] = a + t;
        y[k + x.len()/2] = a - t;
    }
    Ok(y)
}
fn ifft(x: &[C]) -> Result<Vec<C>, &'static str> {
    let conj: Vec<_> = x.iter().map(|&v| v.conjugate()).collect();
    Ok(fft(&conj)?.into_iter().map(|v| v.conjugate().scale(1.0 / x.len() as f64)).collect())
}
fn verify(x: &[C]) {
    let y = fft(x).unwrap();
    for (&a, b) in y.iter().zip(dft(x)) { assert!((a - b).power() < 1e-18); }
    for (&a, b) in x.iter().zip(ifft(&y).unwrap()) { assert!((a - b).power() < 1e-18); }
    let before: f64 = x.iter().map(|&v| v.power()).sum();
    let after: f64 = y.iter().map(|&v| v.power()).sum();
    assert!((before - after / x.len() as f64).abs() < 1e-8);
}
fn main() {
    let mut cases = 0;
    for n in [1, 2, 4, 8] {
        for word in 0..3usize.pow(n) {
            let x: Vec<_> = (0..n).map(|j| C::new(((word/3usize.pow(j)) % 3) as f64 - 1.0, 0.0)).collect();
            verify(&x);
            cases += 1;
        }
    }
    for n in [16, 32, 64, 128] {
        for seed in 0..11 {
            let x: Vec<_> = (0..n).map(|i| C::new(
                (((i * (seed + 1) + 3) % 17) as f64 - 8.0) / 8.0,
                (((i * i + seed * 7) % 13) as f64 - 6.0) / 6.0
            )).collect();
            verify(&x);
            cases += 1;
        }
    }
    assert_eq!(cases, 6698);
    assert!(fft(&[]).is_err() && fft(&[C::default(); 3]).is_err());
    let tone: Vec<_> = (0..16).map(|i| C::unit(TAU * 3.0 * f64::from(i) / 16.0)).collect();
    for (k, v) in fft(&tone).unwrap().into_iter().enumerate() {
        let expected = C::new(if k == 3 { 16.0 } else { 0.0 }, 0.0);
        assert!((v - expected).power() < 1e-18);
    }
    println!("6,698 traces: direct DFT, inverse round trip, Parseval; tone at bin 3");
}
