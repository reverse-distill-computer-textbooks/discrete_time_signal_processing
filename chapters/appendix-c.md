# C · Original Practice and Answers

These are original review problems and solutions, not answers reproduced from the book.

## Quick review

- **Linear convolution:** For a=[2,1] and b=[1,3,2], the result is [2,7,7,2]; its length is 2+3−1=4, so using a shorter circular convolution generally folds terms.
- **Sampling:** A 760 Hz real cosine sampled at 1000 Hz has the same samples as a 240 Hz cosine of the same amplitude and zero initial phase. The normalized frequencies differ by a sign modulo one.
- **Prediction:** If e[n]=x[n]−0.6x[n−1], the residual filter is 1−0.6z⁻¹ and the synthesis filter is its reciprocal.

(Working for the first two: 2·[1,3,2] = [2,6,4] plus 1·[1,3,2] shifted by one = [0,1,3,2] gives [2,7,7,2]. 760/1000 = 0.76 cycles/sample ≡ 0.76 − 1 = −0.24, and cos is even, so the samples are those of a 0.24 cycles/sample, i.e. 240 Hz, cosine.)

## Worked check

**Question.** A length-7 symmetric FIR runs at 8 ksample/s. Away from response nulls, what is its group delay?

**Answer.** (7−1)/2=3 samples, or 0.375 ms. A jump of phase at a response null does not change that passband delay.

## Mixed review set (chapters 2–13)

Twenty short problems, grouped by topic and roughly in chapter order. Each answer shows enough working to check your own. Try each problem before reading its answer; the numbers were all checked by computation. Notation follows the chapter notes: ω in radians per sample, H(z) denominators written 1 − Σ a_k z^(−k) where structures are involved.

### Signals, systems and convolution (chapter 2)

**C.1 System properties.** Classify y[n] = n·x[n]: linear? time-invariant? causal? memoryless? BIBO stable?

**Answer.** Linear: a·x₁ + b·x₂ gives n(a x₁ + b x₂) = a y₁ + b y₂ ✓. Not time-invariant: shifting the input gives n·x[n − n₀], but the shifted output is (n − n₀)x[n − n₀]. Causal and memoryless: y[n] uses only x[n]. Not stable: the bounded input x[n] = u[n] gives y[n] = n·u[n], which is unbounded.

**C.2 Convolution with a geometric sequence.** Find y[n] = u[n] * (0.8)ⁿu[n] in closed form, and give y[2] and the limit as n → ∞.

**Answer.** For n ≥ 0, y[n] = Σ_{k=0}^{n} (0.8)^k = (1 − 0.8^(n+1))/(1 − 0.8) = 5(1 − 0.8^(n+1)); y[n] = 0 for n < 0. y[2] = 1 + 0.8 + 0.64 = 2.44 = 5(1 − 0.512) ✓. Limit 5, which equals the DC gain Σ h[n] = 1/(1 − 0.8).

**C.3 Periodicity.** What is the fundamental period of x[n] = cos(0.3πn) + sin(0.25πn)?

**Answer.** 0.3π = 2π·(3/20), so the first term has period 20; 0.25π = 2π·(1/8), period 8. The sum repeats after lcm(20, 8) = **40** samples. (A discrete sinusoid is periodic only when ω/2π is rational.)

### The z-transform (chapter 3)

**C.4 Inverse z-transform with an annular ROC.** X(z) = 1/((1 − 0.5z⁻¹)(1 − 2z⁻¹)) with ROC 0.5 < |z| < 2. Find x[n]. Is the corresponding system stable?

**Answer.** Partial fractions: the coefficient of 1/(1 − 0.5z⁻¹) is 1/(1 − 2z⁻¹) evaluated at z⁻¹ = 2, i.e. 1/(1 − 4) = −1/3; the coefficient of 1/(1 − 2z⁻¹) is 1/(1 − 0.5z⁻¹) evaluated at z⁻¹ = 0.5, i.e. 1/(1 − 0.25) = 4/3. (Check: −1/3 + 4/3 = 1 = X(∞).) The ROC is outside the pole at 0.5 (right-sided term) and inside the pole at 2 (left-sided term):

```text
x[n] = −(1/3)(0.5)ⁿ u[n] − (4/3) 2ⁿ u[−n−1]
```

The ROC contains the unit circle, so the system is stable (but not causal). A numerical sum of x[n]z^(−n) at z = e^(j0.7) reproduced X(z).

**C.5 From difference equation to response.** For y[n] = 0.5y[n−1] + x[n] − x[n−1] (causal), give H(z), its pole and zero, and the gain at ω = 0 and ω = π. What kind of filter is it?

**Answer.** H(z) = (1 − z⁻¹)/(1 − 0.5z⁻¹), ROC |z| > 0.5. Zero at z = 1, pole at z = 0.5. H(e^(j0)) = 0; H(e^(jπ)) = (1 + 1)/(1 + 0.5) = 1.333. A first-order high-pass (DC blocker).

### Sampling and multirate (chapter 4)

**C.6 Aliasing on reconstruction.** x_c(t) = cos(2π·300t) + cos(2π·700t) is sampled at 1000 Hz and reconstructed with an ideal low-pass filter cutting off at 500 Hz. What comes out?

**Answer.** The 700 Hz component gives cos(1.4πn) = cos(2πn − 0.6πn) = cos(0.6πn), identical to the samples of a 300 Hz cosine. The reconstructed signal is **2cos(2π·300t)**: the two components add coherently. To avoid this, an anti-aliasing filter must remove content above 500 Hz before sampling.

**C.7 Decimation and interpolation filters.** (a) A discrete signal has energy up to ω = 0.4π. Can it be downsampled by M = 3 without aliasing? If not, what pre-filter is needed, and where does the band edge land after decimation? (b) What filter follows an upsampler with L = 4?

**Answer.** (a) Downsampling by M needs the band limited to π/M = 0.333π; 0.4π exceeds it, so aliasing would occur. Pre-filter with an ideal low-pass of cutoff π/3 (gain 1); after downsampling the frequency axis stretches by 3, so the band edge π/3 moves to π. (b) Upsampling by 4 compresses the spectrum and creates images centred at multiples of 2π/4; remove them with a low-pass of cutoff π/4 and gain **4** (the gain restores the amplitude, since inserting zeros divides the average level by L).

### Transform analysis of LTI systems (chapter 5)

**C.8 Minimum-phase and all-pass decomposition.** Write H(z) = 1 − 2z⁻¹ as H_min(z)·H_ap(z). Compare the partial energies of h and h_min.

**Answer.** The zero at z = 2 is outside the unit circle. Reflect it to 1/2: H_min(z) = 2 − z⁻¹ = 2(1 − 0.5z⁻¹) has the same magnitude (|1 − 2e^(−jω)| = |2 − e^(−jω)| for all ω; e.g. both equal 3 at ω = π). Then

```text
H_ap(z) = (1 − 2z⁻¹)/(2 − z⁻¹) = −(z⁻¹ − 0.5)/(1 − 0.5z⁻¹),   |H_ap(e^(jω))| = 1
```

Partial energies Σ_{k≤n} h²: h = [1, −2] gives [1, 5]; h_min = [2, −1] gives [4, 5]. The minimum-phase sequence concentrates its energy earliest, as it must.

**C.9 Linear-phase type.** Classify h = [1, 2, −2, −1] (n = 0…3). Which zeros are forced, and could it be a low-pass filter? What is its group delay?

**Answer.** h[n] = −h[3 − n] (antisymmetric) with even length 4: **type IV**. Forced zero at z = 1: H(1) = 1 + 2 − 2 − 1 = 0, while H(−1) = 1 − 2 − 2 + 1 = −2 ≠ 0. So it cannot be a low-pass filter (zero gain at DC) but can be high-pass or a differentiator. Group delay M/2 = 1.5 samples.

### Structures and finite precision (chapter 6)

**C.10 Stability by the step-down recursion.** For A(z) = 1 − 0.6z⁻¹ + 0.25z⁻², find the reflection coefficients and decide whether 1/A(z) is stable.

**Answer.** In the convention A = 1 − Σ α_m z^(−m): α₁ = 0.6, α₂ = −0.25. k₂ = −0.25; α₁⁽¹⁾ = (0.6 + (−0.25)(0.6))/(1 − 0.0625) = 0.45/0.9375 = 0.48 = k₁. Both |k| < 1: stable. Check: z² − 0.6z + 0.25 has roots 0.3 ± j0.4, radius 0.5.

**C.11 Round-off noise.** y[n] = 0.5y[n−1] + x[n] is implemented with 8-bit two's-complement fractions (B = 7) and the product rounded. Find the output noise variance and RMS in units of Δ.

**Answer.** Δ = 2⁻⁷, σ_e² = Δ²/12 = 2⁻¹⁴/12 = 5.09·10⁻⁶. Noise gain Σ(0.5)^(2n) = 1/(1 − 0.25) = 4/3, so σ_f² = 6.78·10⁻⁶ and the RMS is 2.60·10⁻³ = Δ/3 (since √((4/3)/12) = 1/3).

### Filter design (chapter 7)

**C.12 Bilinear transform with prewarping.** Design a first-order digital low-pass with its 3 dB point at ω = π/4 from H_c(s) = Ω_c/(s + Ω_c) using the bilinear transform with T = 2. Check the gain at ω = 0 and π/4.

**Answer.** Prewarp: Ω_c = (2/T)tan(ω_c/2) = tan(π/8) = 0.41421. Substitute s = (1 − z⁻¹)/(1 + z⁻¹):

```text
H(z) = 0.41421(1 + z⁻¹) / [(1 − z⁻¹) + 0.41421(1 + z⁻¹)] = 0.29289(1 + z⁻¹)/(1 − 0.41421z⁻¹)
```

At ω = 0: 0.29289·2/(1 − 0.41421) = 1 ✓. At ω = π/4: |H| = 0.70711 (−3.01 dB) ✓. The zero at z = −1 comes from s = ∞.

**C.13 Kaiser window design.** A low-pass needs a peak approximation error δ = 0.001 and a transition width Δω = 0.1π. Find the Kaiser β and the order M.

**Answer.** A = −20 log₁₀ δ = 60 dB. Since A > 50, β = 0.1102(A − 8.7) = 0.1102·51.3 = 5.653. M = (A − 8)/(2.285 Δω) = 52/(2.285·0.31416) = 72.44 → **M = 73** (length 74). Check the designed response afterwards; the formula is an estimate (typically within ±2).

### The DFT and its computation (chapters 8–9)

**C.14 A 4-point DFT, Parseval, and circular convolution.** (a) Compute the 4-point DFT of x = [1, 2, 0, 1] and check Parseval. (b) Compute the 4-point circular convolution of x with [1, 1, 0, 0] and compare with the linear convolution.

**Answer.** (a) W₄ = e^(−j2π/4) = −j. X[k] = Σ x[n](−j)^(kn):

```text
X[0] = 1 + 2 + 0 + 1          = 4
X[1] = 1 + 2(−j) + 0 + 1(j)   = 1 − j
X[2] = 1 − 2 + 0 − 1          = −2
X[3] = 1 + 2(j) + 0 + 1(−j)   = 1 + j
```

Parseval: Σ|x|² = 1 + 4 + 0 + 1 = 6; (1/N)Σ|X|² = (16 + 2 + 4 + 2)/4 = 6 ✓. X[3] = X[1]* because x is real. (b) Linear convolution: [1, 3, 2, 1, 1] (length 4 + 2 − 1 = 5). The 4-point circular result folds the fifth sample onto n = 0: **[2, 3, 2, 1]**. Zero-padding both to N ≥ 5 would make them agree.

**C.15 Block convolution.** An FIR filter of length P = 65 is applied to a long signal with 256-point FFTs. How many new output samples does each block produce in overlap-add and in overlap-save?

**Answer.** Overlap-add: input blocks of length L with L + P − 1 ≤ 256, so L = 192; each block's 256-point output overlaps the next by P − 1 = 64 samples, and 192 new samples are completed per block. Overlap-save: each 256-point block overlaps the previous one by 64 input samples; the first 64 outputs of each circular convolution are corrupted by wrap-around and discarded, leaving the same 192 valid samples.

**C.16 FFT and Goertzel counts.** (a) Compare complex multiplications of a direct 1024-point DFT and a radix-2 FFT. (b) For the Goertzel algorithm computing bin k = 10 of a 200-point DFT, what is the real feedback coefficient?

**Answer.** (a) Direct: N² = 1 048 576 (N(N − 1) if trivial factors are skipped, still about 10⁶). Radix-2: (N/2)log₂N = 512·10 = 5120, about 205 times fewer. (b) The Goertzel recursion v[n] = 2cos(2πk/N)v[n−1] − v[n−2] + x[n] uses 2cos(2π·10/200) = 2cos(0.1π) = **1.9021**, one real multiplication per sample; it pays off when only a few bins (fewer than about log₂N) are needed.

### Spectral analysis with the DFT (chapter 10)

**C.17 Window length for resolution.** Two sinusoids 50 Hz apart are sampled at 8 kHz. Roughly what window length resolves them with a rectangular window and with a Hann window? What is the bin spacing of a 1024-point DFT, and does zero-padding to 4096 help resolve them?

**Answer.** The frequency separation is Δω = 2π·50/8000 = 0.0125π rad/sample. Resolution needs the separation to be at least about the main-lobe width: rectangular 4π/L ⇒ L ≥ 4π/(0.0125π) = 320; Hann 8π/L ⇒ L ≥ 640. A 1024-point DFT has bins 8000/1024 = 7.8125 Hz apart. Zero-padding only samples the same windowed spectrum more densely; it does not narrow the main lobe, so it does not improve resolution (it does make peaks easier to locate).

### Parametric modelling (chapter 11)

**C.18 Levinson–Durbin by hand.** Autocorrelation values r[0] = 1, r[1] = 0.5, r[2] = 0.1. Find the order-2 predictor coefficients, reflection coefficients, and prediction error power.

**Answer.**

```text
order 1:  k1 = r[1]/r[0] = 0.5,  a1(1) = 0.5,  E1 = r[0](1 − k1²) = 0.75
order 2:  k2 = (r[2] − a1(1) r[1]) / E1 = (0.1 − 0.25)/0.75 = −0.2
          a1(2) = a1(1) − k2 a1(1) = 0.5 + 0.1 = 0.6,   a2(2) = k2 = −0.2
          E2 = E1(1 − k2²) = 0.75 · 0.96 = 0.72
```

Check with the normal equations [1 0.5; 0.5 1][0.6; −0.2] = [0.5; 0.1] ✓, and E₂ = r[0] − a₁r[1] − a₂r[2] = 1 − 0.3 + 0.02 = 0.72 ✓. Both |k| < 1, so the all-pole model 1/(1 − 0.6z⁻¹ + 0.2z⁻²) is stable (the same step-down test as C.10).

### Hilbert transforms (chapter 12)

**C.19 Ideal Hilbert transformer.** Give the ideal discrete Hilbert transformer's frequency response and impulse response, evaluate h[1], h[2], h[3], and state the analytic signal of cos(ω₀n).

**Answer.** H(e^(jω)) = −j for 0 < ω < π and +j for −π < ω < 0. Its impulse response is

```text
h[n] = (2/π) sin²(πn/2)/n   for n ≠ 0,   h[0] = 0
h[1] = 2/π = 0.6366,   h[2] = 0,   h[3] = 2/(3π) = 0.2122
```

(odd-indexed samples only, antisymmetric, not causal, not absolutely summable). The Hilbert transform of cos(ω₀n) is sin(ω₀n), so the analytic signal is cos(ω₀n) + j sin(ω₀n) = e^(jω₀n), whose spectrum is zero for negative frequencies. A practical approximation is a windowed, delayed type III or type IV FIR.

### Cepstrum and homomorphic deconvolution (chapter 13)

**C.20 Cepstrum of an echo.** x[n] = δ[n] + 0.5δ[n − 100]. Find the complex cepstrum x̂[n] and the real cepstrum c[n] at n = 100, 200, 300.

**Answer.** X(z) = 1 + 0.5z^(−100). Since |0.5| < 1, use log(1 + u) = u − u²/2 + u³/3 − … with u = 0.5z^(−100):

```text
X̂(z) = Σ_{k≥1} (−1)^(k+1) (0.5^k / k) z^(−100k)
x̂[100] = 0.5,   x̂[200] = −0.125,   x̂[300] = 0.0417
```

x̂ is causal (x is minimum phase), so the real cepstrum, the even part of x̂, is c[n] = x̂[n]/2 for n > 0: c[100] = 0.25, c[200] = −0.0625, c[300] = 0.0208. The cepstral peaks at multiples of the echo delay are what lets a "lifter" remove the echo (homomorphic deconvolution).

## Common mistakes / exam traps

- **ROC decides the inverse.** The same X(z) has different inverses for different ROCs (C.4); a pole outside the ROC gives a left-sided term.
- **Aliasing direction.** A real tone at f above fs/2 appears at |f − m·fs| for the integer m that brings it into [0, fs/2] (C.6).
- **Interpolation gain.** The image-rejection filter after upsampling by L has gain L (C.7).
- **Linear-phase types fix zeros:** type II has a zero at z = −1, type III at both ±1, type IV at z = 1 (C.9).
- **Prewarp first,** then design the analog filter (C.12).
- **Circular vs linear convolution:** an N-point DFT product computes circular convolution; pad to at least the linear length (C.14).
- **Zero-padding is interpolation of the spectrum, not extra resolution** (C.17).
- **Cepstrum of an echo** needs |a| < 1 for the simple series; the peaks alternate in sign and fall off as a^k/k (C.20).

## Cheat sheet

```text
Convolution length: Lx + Lh − 1;  geometric sum Σ_{k=0}^{n} a^k = (1 − a^(n+1))/(1 − a)
Discrete sinusoid periodic ⇔ ω/2π rational;  period of a sum = lcm of periods
ROC: right-sided → outside outermost pole; left-sided → inside innermost; stable ⇔ unit circle in ROC
Downsample by M: need bandwidth ≤ π/M;  upsample by L: low-pass cutoff π/L, gain L
Min-phase: reflect outside zeros z0 → 1/z0* (with gain |z0|); all-pass = H/H_min
Linear phase: delay M/2; type I none, II z=−1, III z=±1, IV z=1 forced zeros
Bilinear: Ω = (2/T)tan(ω/2), s = (2/T)(1 − z⁻¹)/(1 + z⁻¹)
Kaiser: A = −20log δ;  β = 0.1102(A−8.7) (A>50), 0.5842(A−21)^0.4 + 0.07886(A−21) (21≤A≤50), 0 (A<21)
        M = (A − 8)/(2.285 Δω)
DFT: W_N = e^(−j2π/N); Parseval Σ|x|² = (1/N)Σ|X|²;  OLA/OLS: L = N − P + 1 new samples per block
FFT radix-2: (N/2)log2 N complex multiplies;  Goertzel coefficient 2cos(2πk/N)
Main-lobe widths: rectangular 4π/L, Hann/Hamming 8π/L, Blackman 12π/L
Levinson: k_i = (r[i] − Σ a_j(i−1) r[i−j]) / E_{i−1};  E_i = E_{i−1}(1 − k_i²)
Hilbert: H = −j sgn(ω);  h[n] = (2/π)sin²(πn/2)/n
Echo cepstrum: x̂[kN0] = (−1)^(k+1) a^k / k
```
