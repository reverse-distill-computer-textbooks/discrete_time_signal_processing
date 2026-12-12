# A · Random Signals

## Learning goals

After this appendix you should be able to:

- Define a discrete-time random process and compute its mean, variance, autocorrelation, autocovariance and cross-correlation sequences.
- Decide whether a process is wide-sense stationary (WSS), and explain the difference between stationarity and ergodicity.
- State and prove the basic properties of correlation sequences, and use them to test whether a sequence can be an autocorrelation.
- Compute and interpret the power density spectrum, including white noise and processes with nonzero mean.
- Derive the mean, autocorrelation, cross-correlation and power spectrum of the output of an LTI system driven by a WSS input (Φ_yy = |H|²Φ_xx), and use z-transforms of correlation sequences to evaluate them.

Notation: E{·} is expectation (ensemble average); a superscript * is complex conjugation. Correlation sequences follow the convention φ_xx[m] = E{x[n+m]x*[n]} (lag m means "the first factor is m samples later").

## Random processes and ensemble statistics

**Random process.** A discrete-time random process is an indexed family of random variables {x[n]}, one for every integer n. Each experiment outcome produces a whole sequence, called a *realization* or *sample sequence*; the collection of all possible realizations with their probabilities is the *ensemble*. Signal processing usually works only with its first- and second-order averages.

**Ensemble averages.**

```text
mean                 m_x[n]      = E{x[n]}
mean-square          E{|x[n]|²}  (average power at time n)
variance             σ_x²[n]     = E{|x[n] − m_x[n]|²} = E{|x[n]|²} − |m_x[n]|²
autocorrelation      φ_xx[n, m]  = E{x[n] x*[m]}
autocovariance       γ_xx[n, m]  = E{(x[n] − m_x[n])(x[m] − m_x[m])*} = φ_xx[n, m] − m_x[n] m_x*[m]
cross-correlation    φ_xy[n, m]  = E{x[n] y*[m]}
cross-covariance     γ_xy[n, m]  = φ_xy[n, m] − m_x[n] m_y*[m]
```

Two random variables are *uncorrelated* if their covariance is zero, *orthogonal* if their correlation E{xy*} is zero, and *independent* if their joint density factors. Independent ⇒ uncorrelated, but not conversely (an example appears under white noise). For zero-mean variables, uncorrelated and orthogonal are the same.

**Stationarity.** A process is *strict-sense stationary* if every joint distribution is unchanged by a time shift. A weaker property is enough for almost everything in this book:

```text
Wide-sense stationary (WSS):
  (i)  m_x[n] = m_x            (constant mean)
  (ii) φ_xx[n + m, n] = φ_xx[m] (autocorrelation depends only on the lag m)
```

Then γ_xx[m] = φ_xx[m] − |m_x|², and σ_x² = γ_xx[0]. Two processes are *jointly* WSS if each is WSS and φ_xy[n + m, n] = φ_xy[m]. A strict-sense stationary process with finite second moments is WSS; the converse holds for Gaussian processes but not in general.

**Worked example (random-phase sinusoid).** x[n] = A cos(ω₀n + θ) with A, ω₀ fixed and θ uniform on [0, 2π).

```text
mean:   E{cos(ω₀n + θ)} = (1/2π)∫₀^{2π} cos(ω₀n + θ) dθ = 0  for every n
autocorrelation:
  E{x[n+m]x[n]} = A² E{cos(ω₀(n+m) + θ) cos(ω₀n + θ)}
               = (A²/2)[ cos(ω₀m) + E{cos(ω₀(2n+m) + 2θ)} ]   (product-to-sum)
               = (A²/2) cos(ω₀m)                               (the second expectation is 0)
```

The mean is constant and the autocorrelation depends only on m, so x[n] is WSS, with average power φ_xx[0] = A²/2. (Monte Carlo with A = 2, ω₀ = 0.7, m = 3: −1.011 vs exact −1.010.) Note that the autocorrelation does not decay: a sinusoidal component makes φ_xx[m] periodic in m.

## Ensembles and time averages

One realization is one draw from a process. To treat a time average as an ensemble expectation requires appropriate ergodicity; stationarity alone is insufficient. For example, draw one random constant and repeat it forever. Its statistics are unchanged by shifting time, but its sample mean is the particular draw.

**Time averages.** For one realization, define

```text
⟨x[n]⟩               = lim_{L→∞} (1/(2L+1)) Σ_{n=−L}^{L} x[n]
⟨x[n+m] x*[n]⟩       = lim_{L→∞} (1/(2L+1)) Σ_{n=−L}^{L} x[n+m] x*[n]
```

A stationary process is *ergodic* (in the mean, in correlation) if these limits exist and equal the ensemble averages m_x and φ_xx[m] with probability one. Ergodicity is what justifies estimating statistics from one long record.

**The random-constant example in detail.** Let x[n] = C for all n, where C is a random variable with mean 0 and variance σ². Then m_x = 0 and φ_xx[m] = E{C²} = σ² for every m: WSS (indeed strict-sense stationary). But in any realization the time average is ⟨x[n]⟩ = C, a random number, not 0, and ⟨x[n+m]x[n]⟩ = C², not σ². So the process is stationary and not ergodic. The tell-tale sign is that γ_xx[m] = σ² does not decay with lag: samples arbitrarily far apart remain fully correlated, so averaging over time never "sees" fresh randomness.

**A practical sufficient condition (companion material).** For a WSS process, the time-average estimate of the mean converges in mean square to m_x if (1/L)Σ_{m=0}^{L−1} γ_xx[m] → 0 as L → ∞; in particular, γ_xx[m] → 0 as |m| → ∞ is enough. The random-phase sinusoid above is mean-ergodic (its time average over n of a cosine tends to 0 for ω₀ ≠ 0) even though γ_xx does not decay; the random constant is not.

**Finite-record estimates.** From L samples x[0], …, x[L−1]:

```text
sample mean            m̂_x = (1/L) Σ_{n=0}^{L−1} x[n]                       unbiased
sample variance        σ̂_x² = (1/L) Σ_{n=0}^{L−1} |x[n] − m̂_x|²             (biased; for uncorrelated samples dividing by L−1 removes the bias)
sample autocorrelation φ̂_xx[m] = (1/L) Σ_{n=0}^{L−1−m} x[n+m] x*[n],  0 ≤ m ≤ L−1
```

The 1/L autocorrelation estimate has expected value ((L − m)/L)φ_xx[m] (biased, but it is always a valid autocorrelation and has smaller variance at large lags); dividing by L − m instead gives an unbiased estimate. For white noise of variance σ², the sample mean has variance σ²/L, so its error falls like 1/√L. (See Chapters 10 and 11.)

## Properties of correlation and covariance sequences

Let x and y be jointly WSS. The following hold (proofs follow each item):

1. **Conjugate symmetry.** φ_xx[−m] = φ_xx*[m], γ_xx[−m] = γ_xx*[m], φ_xy[−m] = φ_yx*[m]. For a real process φ_xx is even.
   *Proof:* φ_xx[−m] = E{x[n−m]x*[n]}; put k = n − m: E{x[k]x*[k+m]} = (E{x[k+m]x*[k]})* = φ_xx*[m].
2. **Peak at zero lag.** φ_xx[0] = E{|x[n]|²} ≥ |φ_xx[m]| for all m, and γ_xx[0] = σ_x² ≥ |γ_xx[m]|.
   *Proof (real case):* 0 ≤ E{(x[n+m] ± x[n])²} = 2φ_xx[0] ± 2φ_xx[m]. In general use Cauchy–Schwarz: |E{x[n+m]x*[n]}|² ≤ E{|x[n+m]|²}E{|x[n]|²} = φ_xx[0]².
3. **Cross-correlation bound.** |φ_xy[m]|² ≤ φ_xx[0]φ_yy[0] and |γ_xy[m]|² ≤ γ_xx[0]γ_yy[0] (Cauchy–Schwarz again).
4. **Mean removal.** γ_xx[m] = φ_xx[m] − |m_x|²; γ_xy[m] = φ_xy[m] − m_x m_y*.
5. **Shift invariance.** If y[n] = x[n − n₀], then m_y = m_x and φ_yy[m] = φ_xx[m]: delaying a WSS process changes none of its second-order statistics (φ_yy[m] = E{x[n+m−n₀]x*[n−n₀]} = φ_xx[m]).
6. **Long-lag behaviour (typical, not universal).** For processes with no periodic component and no random-constant component, samples far apart become uncorrelated, so γ_xx[m] → 0 and φ_xx[m] → |m_x|² as |m| → ∞. This lets you read the mean off an autocorrelation.
7. **Nonnegative definiteness.** For any complex numbers a₁, …, a_K and times n₁, …, n_K, Σᵢ Σₖ aᵢ aₖ* φ_xx[nᵢ − nₖ] = E{|Σᵢ aᵢ x[nᵢ]|²} ≥ 0. Equivalently (next section), the power spectrum is nonnegative. A sequence that violates this cannot be an autocorrelation, even if it is symmetric with its peak at 0.

**Worked example (reading an autocorrelation).** A real WSS process with no periodic component has φ_xx[m] = 9 + 4(0.5)^|m|. By property 6, |m_x|² = lim φ_xx[m] = 9, so m_x = ±3 (the sign cannot be recovered from second-order statistics). The variance is γ_xx[0] = φ_xx[0] − 9 = 4, the average power is φ_xx[0] = 13, and the correlation coefficient between samples one apart is γ_xx[1]/γ_xx[0] = 2/4 = 0.5.

## Power density spectrum and white noise

**Definition.** For a WSS process, the power density spectrum is the DTFT of its autocorrelation:

```text
Φ_xx(e^(jω)) = Σ_m φ_xx[m] e^(−jωm),        φ_xx[m] = (1/2π) ∫_{−π}^{π} Φ_xx(e^(jω)) e^(jωm) dω.
Average power: E{|x[n]|²} = φ_xx[0] = (1/2π) ∫_{−π}^{π} Φ_xx(e^(jω)) dω.
```

Similarly Γ_xx(e^(jω)) is the DTFT of γ_xx[m], and the cross power spectrum Φ_xy(e^(jω)) is the DTFT of φ_xy[m]. If m_x ≠ 0, φ_xx[m] does not decay, and Φ_xx contains an impulse at DC: Φ_xx = Γ_xx + 2π|m_x|² δ(ω) on −π < ω ≤ π (repeated with period 2π).

**Properties.**

- Φ_xx is real, because φ_xx is conjugate-symmetric (property 1).
- For a real process Φ_xx is also even in ω.
- Φ_xx(e^(jω)) ≥ 0 for all ω. (Proof in the next section: pass x through a narrow ideal band-pass filter; the output power is (1/2π)∫ over that band of Φ_xx, which must be nonnegative for every band.)
- The area under Φ_xx over a band, divided by 2π, is the power of the process in that band; this is why Φ_xx is called a power density.
- Φ_xy is complex in general; Φ_yx(e^(jω)) = Φ_xy*(e^(jω)).

**Worked example (exponential autocorrelation).** φ_xx[m] = σ² a^|m| with real |a| < 1.

```text
Φ_xx = σ² [ Σ_{m≥0} a^m e^(−jωm) + Σ_{m≥1} a^m e^(jωm) ]
     = σ² [ 1/(1 − a e^(−jω)) + a e^(jω)/(1 − a e^(jω)) ]
     = σ² [ (1 − a e^(jω)) + a e^(jω)(1 − a e^(−jω)) ] / |1 − a e^(−jω)|²
     = σ² (1 − a²) / (1 − 2a cos ω + a²).
```

For a > 0 it peaks at ω = 0 (value σ²(1 + a)/(1 − a), a low-pass process); for a < 0 it peaks at ω = π (a high-pass process). With σ² = 4, a = 0.5: Φ_xx = 3/(1.25 − cos ω), equal to 12 at ω = 0 and 4/3 at ω = π; a numerical DTFT of the truncated sequence agreed at seven test frequencies.

**White noise.** A zero-mean WSS process is *white* if its samples are uncorrelated:

```text
φ_xx[m] = σ_x² δ[m]       ⇔       Φ_xx(e^(jω)) = σ_x²  for all ω.
```

The name comes from the flat spectrum: every frequency carries the same power density. Whiteness is a second-order statement. It does **not** require independence or any particular distribution. Example: let w[n] be independent zero-mean, unit-variance Gaussian samples and x[n] = w[n]w[n−1]. Then E{x[n]} = 0, E{x[n]²} = 1, and for any k ≠ 0, E{x[n]x[n−k]} contains some w factor exactly once, so it is 0: x is white. But x[n] and x[n−1] share w[n−1] and are dependent: E{x[n]²x[n−1]²} = E{w[n]²}E{w[n−1]⁴}E{w[n−2]²} = 3 ≠ E{x[n]²}E{x[n−1]²} = 1 (simulation over 10⁶ samples gave 2.98 and 1.00). When the samples are independent and identically distributed with zero mean, the process is called i.i.d. white noise; Gaussian white noise is automatically i.i.d.

Typical uses: quantization-noise models (Chapters 4 and 6, variance Δ²/12 for step Δ), the input of AR/ARMA models (Chapter 11) and system identification (below).

## Lag statistics and filtering

For real centered wide-sense stationary x, rₓ[k]=E{x[n]x[n−k]} depends only on lag; rₓ[0] is the average power. White noise has zero nonzero-lag covariance but is not necessarily independent. Stable LTI filtering scales the power spectral density by squared response magnitude. Even white excitation may yield adjacent outputs that share inputs and are therefore correlated.

(For a real WSS process, rₓ[k] = E{x[n]x[n−k]} = E{x[n′+k]x[n′]} with n′ = n − k, so rₓ[k] is the same sequence as φ_xx[k] above.)

**Setup.** A stable LTI system with impulse response h[n] (Σ|h[n]| < ∞) has a WSS input x[n]:

```text
y[n] = Σ_k h[k] x[n − k].
```

**Output mean.** Expectation is linear, so

```text
m_y = E{y[n]} = Σ_k h[k] E{x[n − k]} = m_x Σ_k h[k] = m_x H(e^(j0)).
```

The mean is constant: only the DC gain matters.

**Output autocorrelation.** Using the lag convention,

```text
φ_yy[n+m, n] = E{ Σ_k h[k] x[n+m−k] · Σ_r h*[r] x*[n−r] }
             = Σ_k Σ_r h[k] h*[r] φ_xx[m − k + r]          (depends only on m ⇒ y is WSS)
Put l = k − r:
φ_yy[m] = Σ_l φ_xx[m − l] c_hh[l],      c_hh[l] = Σ_r h*[r] h[l + r]
```

c_hh[l] is the *deterministic autocorrelation* of h; it equals h[l] * h*[−l], so its DTFT is C_hh(e^(jω)) = H(e^(jω))H*(e^(jω)) = |H(e^(jω))|². Since φ_yy = φ_xx * c_hh, the convolution theorem gives the central result:

```text
Φ_yy(e^(jω)) = |H(e^(jω))|² Φ_xx(e^(jω)).
Output power: E{|y[n]|²} = (1/2π) ∫_{−π}^{π} |H(e^(jω))|² Φ_xx(e^(jω)) dω.
White input (variance σ_x²): φ_yy[m] = σ_x² c_hh[m],  E{|y|²} = σ_x² Σₙ |h[n]|²   (Parseval).
```

Phase of H is invisible in Φ_yy: two filters with the same |H| produce outputs with identical second-order statistics.

**Proof that Φ_xx ≥ 0.** Let H be an ideal band-pass filter with gain 1 for ω_a < |ω| < ω_a + Δ and 0 elsewhere. Then E{|y|²} = (1/2π)∫_{band} Φ_xx dω ≥ 0. Since this holds for every ω_a and every Δ > 0, Φ_xx cannot be negative on any interval.

**Input–output cross-correlation.**

```text
φ_yx[m] = E{y[n+m] x*[n]} = Σ_k h[k] E{x[n+m−k] x*[n]} = Σ_k h[k] φ_xx[m − k] = (h * φ_xx)[m]
Φ_yx(e^(jω)) = H(e^(jω)) Φ_xx(e^(jω)).
White input: φ_yx[m] = σ_x² h[m].
```

The last line is the basis of *system identification*: drive an unknown stable system with white noise, cross-correlate output with input, and you obtain a scaled copy of h[n]. Unlike Φ_yy, the cross spectrum keeps the phase of H.

**Worked example (moving average of white noise).** Unit-variance white x through h = [1/4, 1/2, 1/4] (n = 0, 1, 2). Then c_hh = h * h[−n] = [0.0625, 0.25, 0.375, 0.25, 0.0625] at l = −2…2, so φ_yy[0] = 0.375, φ_yy[±1] = 0.25, φ_yy[±2] = 0.0625, and φ_yy[m] = 0 for |m| ≥ 3. Outputs up to two samples apart share inputs and are correlated; outputs three or more apart share none and are uncorrelated. Spectrum: |H(e^(jω))|² = cos⁴(ω/2), since H(e^(jω)) = e^(−jω)(1 + cos ω)/2 = e^(−jω)cos²(ω/2).

**Worked example (first-order recursive filter, by time-domain sums).** y[n] = a y[n−1] + x[n], |a| < 1, x white with variance σ², so h[n] = aⁿu[n].

```text
c_hh[m] = Σ_{r≥0} a^r a^(r+|m|) = a^|m| / (1 − a²)
φ_yy[m] = σ² a^|m| / (1 − a²)
σ_y²   = σ² / (1 − a²)                      (a = 0.8, σ² = 1: 2.778)
φ_yx[m] = σ² aᵐ u[m]
```

The zero at negative lag reflects causality: the output cannot be correlated with future inputs. The script below checks these values by simulation (estimates land within about 0.05 of the exact values):

```python
import numpy as np

rng = np.random.default_rng(3)
a, L = 0.8, 200_000
x = rng.standard_normal(L)            # white, variance 1
y = np.zeros(L)
for n in range(1, L):
    y[n] = a * y[n - 1] + x[n]
y, x = y[1000:], x[1000:]             # drop the start-up transient

def xcorr(u, v, m):                    # estimate of E{u[n+m] v[n]}, m >= 0
    return np.mean(u[m:] * v[:len(v) - m])

print([float(round(xcorr(y, y, m), 2)) for m in range(4)])  # exact 2.78 2.22 1.78 1.42
print([float(round(xcorr(y, x, m), 2)) for m in range(3)])  # exact 1.00 0.80 0.64
print(float(round(np.mean(y[:-1] * x[1:]), 2)))             # lag -1: exact 0
```

**Nonzero-mean input.** Split x = m_x + x̃ with x̃ zero-mean. Then y = m_x H(e^(j0)) + ỹ, with ỹ the response to x̃, and φ_yy[m] = |m_y|² + γ_yy[m], where γ_yy is computed from γ_xx exactly as above.

## z-transform of correlation sequences

When the autocovariance decays exponentially, its z-transform

```text
Φ_xx(z) = Σ_m φ_xx[m] z^(−m)
```

converges in an annulus that contains the unit circle (for zero mean), and Φ_xx(e^(jω)) is its value on |z| = 1. Conjugate symmetry φ_xx[−m] = φ_xx*[m] gives Φ_xx(z) = Φ_xx*(1/z*); so poles and zeros come in pairs p and 1/p*. For real processes Φ_xx(z) = Φ_xx(1/z), and real poles come in pairs a, 1/a, with the ROC |a| < |z| < 1/|a| between them.

**Filtering in the z-domain.** From φ_yy = φ_xx * c_hh and c_hh[l] = h[l] * h*[−l]:

```text
C_hh(z) = H(z) H*(1/z*)                 (real h: H(z) H(z⁻¹))
Φ_yy(z) = H(z) H*(1/z*) Φ_xx(z)
Φ_yx(z) = H(z) Φ_xx(z)
```

On the unit circle 1/z* = z, so H(z)H*(1/z*) becomes |H(e^(jω))|², recovering Φ_yy = |H|²Φ_xx. A causal stable H with poles inside the unit circle contributes poles at p_k (inside) through H(z) and at 1/p_k* (outside) through H*(1/z*).

**Worked example (AR(1) autocorrelation by partial fractions).** White input, variance σ², through H(z) = 1/(1 − az⁻¹), real |a| < 1.

```text
Φ_yy(z) = σ² / [(1 − az⁻¹)(1 − az)],          ROC |a| < |z| < 1/|a|
Rewrite 1 − az = −az(1 − a⁻¹z⁻¹):
Φ_yy(z) = σ² (−a⁻¹z⁻¹) / [(1 − az⁻¹)(1 − a⁻¹z⁻¹)]
Pole a   (z⁻¹ = 1/a): A₁ = σ²(−a⁻²)/(1 − a⁻²) = σ²/(1 − a²)
Pole 1/a (z⁻¹ = a):   A₂ = σ²(−1)/(1 − a²)     = −σ²/(1 − a²)
Φ_yy(z) = [σ²/(1 − a²)] [ 1/(1 − az⁻¹) − 1/(1 − a⁻¹z⁻¹) ]
```

The pole a lies inside the ROC's inner boundary, so its term is right-sided: aᵐu[m]. The pole 1/a lies outside the ROC, so its term is left-sided: −1/(1 − a⁻¹z⁻¹) ⟷ a^(−m)u[−m−1] (Chapter 3 pair with the minus sign absorbed). Together φ_yy[m] = σ²a^|m|/(1 − a²), the same answer as the time-domain sum. (Numerically, the two-sided series with a = 0.6 at z = 1.2e^(j0.4) matches the rational form to 6×10⁻¹⁶.)

**Spectral factorization (companion material).** Conversely, a rational power spectrum that is positive on the unit circle can be split as Φ_xx(z) = σ² H_min(z) H_min*(1/z*) with H_min causal, stable and minimum-phase (poles and zeros inside the unit circle). The process can then be modelled as white noise through H_min, and 1/H_min is a causal stable *whitening filter*. (Links: Chapters 5 and 11.)

## Worked check

**Question.** Unit-variance centered white noise enters y[n]=(x[n]+x[n−1])/2. Find rᵧ[0] and rᵧ[1].

**Answer.** The squared weights give rᵧ[0]=1/2. Adjacent outputs share one input with weight product 1/4, so rᵧ[1]=1/4.

(In the notation above: h = [1/2, 1/2], c_hh[0] = 1/4 + 1/4 = 1/2 and c_hh[1] = (1/2)(1/2) = 1/4, while rᵧ[m] = 0 for |m| ≥ 2; Φ_yy = |H|² = cos²(ω/2).)

## Common mistakes / exam traps

- **Stationary ⇒ ergodic.** False: the random constant is stationary but not ergodic. Ergodicity needs the correlation between distant samples to fade (or at least its average over lag to vanish).
- **White ⇒ independent.** False: whiteness only says samples are uncorrelated. Independence is a stronger, distribution-level property (true automatically for Gaussian white noise).
- **Lag convention.** φ_xx[m] = E{x[n+m]x*[n]} vs E{x[n]x*[n+m]} differ by conjugation (no difference for real processes). Cross-correlations are not symmetric: φ_xy[−m] = φ_yx*[m], not φ_xy[m].
- **Forgetting the mean.** Φ_xx then contains an impulse at ω = 0, and φ_xx[m] → |m_x|² instead of 0. Compute variances from γ, not φ.
- **Output power for white input.** σ_y² = σ_x² Σ|h[n]|², not σ_x²(Σh[n])²; the latter is the DC power gain, which applies to the mean: m_y = m_x Σh[n].
- **Using H instead of |H|².** Φ_yy = |H|²Φ_xx (phase lost); Φ_yx = HΦ_xx (phase kept).
- **z-domain product.** Φ_yy(z) = H(z)H(1/z)Φ_xx(z) for real h, not H(z)²Φ_xx(z). The ROC is an annulus around |z| = 1, so inverse transforms are two-sided.
- **Invalid autocorrelations.** Symmetric with a peak at 0 is necessary but not sufficient; check Φ_xx ≥ 0.

## Cheat sheet

```text
DEFINITIONS   m_x = E{x[n]};  φ_xx[m] = E{x[n+m]x*[n]};  γ_xx[m] = φ_xx[m] − |m_x|²;  σ_x² = γ_xx[0]
              φ_xy[m] = E{x[n+m]y*[n]};  γ_xy[m] = φ_xy[m] − m_x m_y*
WSS           constant mean + φ depends only on lag
ERGODIC       time averages = ensemble averages (needs fading correlation; stationarity is not enough)
PROPERTIES    φ_xx[−m] = φ_xx*[m];  |φ_xx[m]| ≤ φ_xx[0];  |φ_xy[m]|² ≤ φ_xx[0]φ_yy[0];  φ_xx[m] → |m_x|²
SPECTRUM      Φ_xx(e^(jω)) = Σ φ_xx[m]e^(−jωm), real, ≥ 0;  E{|x|²} = (1/2π)∫Φ_xx dω
              σ²a^|m| ⟷ σ²(1 − a²)/(1 − 2a cos ω + a²)
WHITE         φ = σ²δ[m] ⟷ Φ = σ² (uncorrelated, not necessarily independent)
LTI OUTPUT    m_y = m_x H(e^(j0))
              φ_yy = φ_xx * c_hh,  c_hh[l] = Σ h*[r]h[l+r]     Φ_yy = |H|² Φ_xx
              φ_yx = h * φ_xx                                  Φ_yx = H Φ_xx
              white input: φ_yy = σ²c_hh, σ_y² = σ²Σ|h|², φ_yx[m] = σ²h[m]
z-DOMAIN      Φ_yy(z) = H(z)H*(1/z*)Φ_xx(z)  (real h: H(z)H(z⁻¹));  Φ_yx(z) = H(z)Φ_xx(z)
              poles in pairs p, 1/p*;  ROC is an annulus containing |z| = 1
AR(1)         y = a y[n−1] + w:  φ_yy[m] = σ_w² a^|m|/(1 − a²)
```

## Practice problems

**1.** Let x[n] = A cos(ω₀n), where ω₀ is fixed and A is a random variable with mean 0 and variance σ_A². Is x[n] WSS? Is it WSS if instead x[n] = A cos(ω₀n + θ) with θ uniform on [0, 2π) and independent of A?

**Solution.** First case: m_x[n] = E{A}cos(ω₀n) = 0, but E{x[n+m]x[n]} = σ_A² cos(ω₀(n+m))cos(ω₀n) = (σ_A²/2)[cos(ω₀m) + cos(ω₀(2n+m))], which depends on n, so x is not WSS (unless ω₀ is 0 or π). Second case: by independence, E{x[n+m]x[n]} = E{A²}·E{cos(ω₀(n+m)+θ)cos(ω₀n+θ)} = (σ_A²/2)cos(ω₀m), and the mean is 0, so it is WSS. Its time autocorrelation in one realization is (A²/2)cos(ω₀m), which depends on the drawn A, so it is not ergodic in correlation when A is genuinely random.

**2.** A real WSS process with no periodic component has φ_xx[m] = 4(0.5)^|m| + 1. Find |m_x|, σ_x², the average power and Φ_xx(e^(jω)).

**Solution.** |m_x|² = lim φ_xx[m] = 1, so |m_x| = 1. γ_xx[m] = 4(0.5)^|m|, so σ_x² = 4. Average power φ_xx[0] = 5. Using the exponential pair with σ² = 4, a = 0.5, and adding the DC impulse:

```text
Φ_xx(e^(jω)) = 3/(1.25 − cos ω) + 2π δ(ω),   −π < ω ≤ π.
```

Check: (1/2π)∫3/(1.25 − cos ω)dω = γ_xx[0] = 4, and the impulse contributes 1; total 5 ✓.

**3.** White noise of variance 2 is applied to the first difference y[n] = x[n] − x[n−1]. Find φ_yy[m], Φ_yy(e^(jω)) and the output power two ways.

**Solution.** h = [1, −1]; c_hh[0] = 2, c_hh[±1] = −1, else 0. So φ_yy[0] = 4, φ_yy[±1] = −2, zero otherwise. Φ_yy = 2|1 − e^(−jω)|² = 2(2 − 2cos ω) = 4(1 − cos ω): zero at DC, maximum 8 at ω = π (the difference is a high-pass filter). Power: φ_yy[0] = 4, and (1/2π)∫4(1 − cos ω)dω = 4 ✓. Adjacent outputs are negatively correlated (coefficient −2/4 = −0.5) because they share x[n−1] with opposite signs.

**4.** y[n] = 0.8y[n−1] + w[n] with w white, variance 1, and the system causal. Find σ_y², φ_yy[m], Φ_yy(e^(jω)) and φ_yw[m].

**Solution.** h[n] = 0.8ⁿu[n]. σ_y² = 1/(1 − 0.64) = 2.778; φ_yy[m] = 0.8^|m|/0.36; Φ_yy = 1/|1 − 0.8e^(−jω)|² = 1/(1.64 − 1.6 cos ω) (equal to 25 at ω = 0 and 1/3.24 ≈ 0.309 at ω = π); numerical integration of Φ_yy over (−π, π] divided by 2π gives 2.778 ✓. φ_yw[m] = h[m] = 0.8ᵐu[m]. All four were checked against a simulation (see the script above).

**5.** Which of the following can be the autocorrelation of a real WSS process? (a) δ[m] + 0.6(δ[m−1] + δ[m+1]); (b) δ[m] + 0.4(δ[m−1] + δ[m+1]); (c) (0.5)ᵐu[m]; (d) φ[0] = 1, φ[±2] = 1.5, zero elsewhere.

**Solution.** (a) Φ = 1 + 1.2cos ω, which is −0.2 at ω = π: negative, so not valid (despite being even with its peak at 0). (b) Φ = 1 + 0.8cos ω ≥ 0.2 > 0: valid (e.g. white noise through a suitable 2-tap FIR filter). (c) Not even in m: invalid. (d) |φ[2]| > φ[0]: violates property 2, invalid.

**6.** A filter's input is corrupted by rounding noise modelled as white, zero mean, variance Δ²/12 with Δ = 2⁻⁷. The noise passes through H(z) = 1/(1 − 0.9z⁻¹) (causal). Find the output noise variance and the noise power gain in dB.

**Solution.** σ_e² = 2⁻¹⁴/12 = 5.086×10⁻⁶. Power gain Σh[n]² = Σ0.81ⁿ = 1/(1 − 0.81) = 5.263, i.e. 10·log₁₀(5.263) = 7.21 dB. Output variance = 5.086×10⁻⁶ × 5.263 = 2.677×10⁻⁵. (Poles near the unit circle amplify noise strongly; see Chapter 6.)

**7.** x[n] = 3 + w[n], where w is white with unit variance, drives the causal filter y[n] = 0.5y[n−1] + x[n]. Find m_y, σ_y², φ_yy[m] and the average output power.

**Solution.** H(e^(j0)) = 1/(1 − 0.5) = 2, so m_y = 3·2 = 6. The fluctuating part: σ_y² = 1/(1 − 0.25) = 4/3 and γ_yy[m] = (4/3)(0.5)^|m|. Therefore φ_yy[m] = 36 + (4/3)(0.5)^|m| and the average power is 36 + 4/3 ≈ 37.33. A simulation of 3×10⁵ samples gave mean 6.002, variance 1.338 and φ̂_yy[1] = 36.69 against the exact 36.667 ✓.
