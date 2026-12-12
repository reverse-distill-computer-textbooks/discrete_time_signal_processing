# B · Continuous-Time Filters

Chapter 7 designs IIR digital filters by transforming an analog prototype (impulse invariance or the bilinear transform). This appendix collects what you need to know about those prototypes: the Butterworth, Chebyshev (types I and II) and elliptic approximations, how to find the order that meets a specification, and where the poles and zeros go.

## Learning goals

- Translate a low-pass specification (Ωp, Ap, Ωs, As) into the discrimination d and the ratio Ωs/Ωp, and compute the minimum order for Butterworth, Chebyshev and elliptic designs.
- Write the squared magnitude of each family, state its ripple and monotonicity properties, and derive the Butterworth order formula.
- Locate Butterworth poles on a circle and Chebyshev I poles on an ellipse; obtain H(s) from the left-half-plane poles; find Chebyshev II zeros.
- Scale a normalized prototype in frequency and convert it to high-pass or band-pass form before mapping it to discrete time.

## Match the prototype to requirements

A Butterworth magnitude is maximally flat at DC for the lowpass prototype. Chebyshev Type I trades passband ripple for a sharper transition. Elliptic designs permit ripple in both bands and have finite stopband transmission zeros. Compare group delay too if pulse shape matters.

**The specification.** A low-pass requirement on |H(jΩ)| is written as

```text
passband   0 ≤ Ω ≤ Ωp :   attenuation ≤ Ap dB     (|H| ≥ 10^(−Ap/20))
stopband   Ω ≥ Ωs     :   attenuation ≥ As dB     (|H| ≤ 10^(−As/20))
transition Ωp < Ω < Ωs:   unconstrained
```

Two derived numbers control every order formula:

```text
discrimination   d = √[ (10^(As/10) − 1) / (10^(Ap/10) − 1) ]      (large: hard)
selectivity      k = Ωp/Ωs < 1,  or its reciprocal Ωs/Ωp > 1     (close to 1: hard)
```

Example used throughout: Ap = 1 dB at Ωp = 2π·1000 rad/s, As = 40 dB at Ωs = 2π·2500 rad/s. Then 10^0.1 − 1 = 0.258925, 10⁴ − 1 = 9999, so d = √(9999/0.258925) = 196.51 and Ωs/Ωp = 2.5.

**The squared-magnitude method.** All four classical families are defined by a squared magnitude of the form

```text
|H(jΩ)|² = 1 / (1 + ε² F²(Ω))
```

where F is a polynomial (Butterworth, Chebyshev I) or a rational function (Chebyshev II, elliptic). To get H(s), replace Ω by s/j to form H(s)H(−s) = 1/(1 + ε²F²(s/j)), find its poles (they come in pairs s and −s, symmetric about the jΩ axis), and assign the left-half-plane ones to H(s) so the filter is causal and stable. Zeros on the jΩ axis appear in H(s)H(−s) as double zeros; one of each goes to H(s).

**Choosing among families** (same specification):

```text
family        passband        stopband        order for the example   phase / group delay
Butterworth   monotonic, flat monotonic       6                       smoothest of the four
Chebyshev I   equiripple      monotonic       4                       more delay variation
Chebyshev II  monotonic       equiripple      4                       better than type I in passband
elliptic      equiripple      equiripple      3                       most nonlinear near the edge
```

Elliptic gives the lowest order for given (Ap, As, Ωp, Ωs); Butterworth the highest. When pulse shape matters (data, audio transients), compare group delay: a lower-order elliptic design can still be the wrong choice.

## Butterworth filters

**Definition.** The order-N Butterworth low-pass with cutoff Ωc has

```text
|H(jΩ)|² = 1 / (1 + (Ω/Ωc)^(2N))
```

**Properties (each follows directly from the formula).**

- |H(j0)| = 1 and |H(jΩc)|² = 1/2: the cutoff is the −3.01 dB point for every N.
- Maximally flat at Ω = 0: expanding 1/(1 + x^(2N)) = 1 − x^(2N) + …, the first 2N − 1 derivatives of |H|² with respect to Ω vanish at Ω = 0.
- Monotonically decreasing for Ω > 0; for Ω ≫ Ωc, |H| ≈ (Ωc/Ω)^N, a roll-off of 20N dB per decade (6N dB per octave).

**Pole locations.** H(s)H(−s) = 1/(1 + (s/(jΩc))^(2N)). Its poles satisfy (s/(jΩc))^(2N) = −1 = e^(jπ(2k−1)), so

```text
s_k = Ωc · e^( jπ(2k + N − 1)/(2N) ),     k = 1, 2, …, 2N
```

These are 2N points equally spaced (by π/N) on a circle of radius Ωc, symmetric about both axes; none lies on the jΩ axis. The N with k = 1, …, N lie in the left half-plane and form H(s) = Ωc^N / Π_{k=1}^{N}(s − s_k).

**Normalized polynomials** (Ωc = 1, denominator of H(s) = 1/D(s)):

```text
N=1:  s + 1
N=2:  s² + 1.4142 s + 1
N=3:  s³ + 2 s² + 2 s + 1                 = (s + 1)(s² + s + 1)
N=4:  s⁴ + 2.6131 s³ + 3.4142 s² + 2.6131 s + 1
N=5:  s⁵ + 3.2361 s⁴ + 5.2361 s³ + 5.2361 s² + 3.2361 s + 1
```

**Order formula — derivation.** Require the attenuation at the two band edges:

```text
1 + (Ωp/Ωc)^(2N) ≤ 10^(Ap/10)    ⇒  (Ωp/Ωc)^(2N) ≤ 10^(Ap/10) − 1
1 + (Ωs/Ωc)^(2N) ≥ 10^(As/10)    ⇒  (Ωs/Ωc)^(2N) ≥ 10^(As/10) − 1
divide:  (Ωs/Ωp)^(2N) ≥ d²       ⇒  N ≥ log d / log(Ωs/Ωp)
```

Round N up. Any Ωc in the interval

```text
Ωp / (10^(Ap/10) − 1)^(1/(2N))  ≤  Ωc  ≤  Ωs / (10^(As/10) − 1)^(1/(2N))
```

meets both edges; the lower end meets the passband exactly (extra stopband margin), the upper end the stopband exactly.

### Worked example B.1: Butterworth order and poles

For the running example: N ≥ log(196.51)/log(2.5) = 2.2934/0.39794 = 5.763, so **N = 6**.

Cutoff interval (in Hz, dividing by 2π): 1000/(0.258925)^(1/12) = 1119.2 Hz up to 2500/(9999)^(1/12) = 1160.4 Hz. Choosing Ωc = 2π·1119.2 rad/s (passband met exactly), the stopband attenuation is 10 log₁₀(1 + (2500/1119.2)¹²) = 41.9 dB, so 1.9 dB of margin.

Poles: angles π(2k + 5)/12 for k = 1…6 give 105°, 135°, 165°, 195°, 225°, 255°. With Ωc = 7032 rad/s:

```text
Ωc·e^(±j105°) = −1820 ± j6792
Ωc·e^(±j135°) = −4972 ± j4972
Ωc·e^(±j165°) = −6792 ± j1820      (rad/s)
```

Each conjugate pair gives one real quadratic s² + 2Ωc sin(φ)s + Ωc², where φ is the pole's angle from the jΩ axis (15°, 45°, 75°), so the three factors have s-coefficients 0.5176Ωc, 1.4142Ωc and 1.9319Ωc.

**Small check (N = 3, Ωc = 1).** Angles π(2k + 2)/6 for k = 1, 2, 3: 120°, 180°, 240°, i.e. poles −0.5 ± j0.866 and −1. (s + 1)(s² + s + 1) = s³ + 2s² + 2s + 1, matching the table. At Ω = 2: |H|² = 1/(1 + 64), attenuation 18.1 dB.

## Chebyshev Type I filters

**Chebyshev polynomials.**

```text
T_N(x) = cos(N arccos x)       |x| ≤ 1   (oscillates between −1 and +1)
T_N(x) = cosh(N arccosh x)     |x| > 1   (grows like (2x)^N / 2)
T_0 = 1, T_1 = x, T_{N+1}(x) = 2x T_N(x) − T_{N−1}(x)
T_2 = 2x² − 1,  T_3 = 4x³ − 3x,  T_4 = 8x⁴ − 8x² + 1
```

The recursion follows from cos((N+1)θ) + cos((N−1)θ) = 2cos θ cos(Nθ).

**Definition.**

```text
|H(jΩ)|² = 1 / (1 + ε² T_N²(Ω/Ωp))
```

**Properties.**

- In the passband |Ω| ≤ Ωp, T_N² oscillates between 0 and 1, so |H|² oscillates between 1 (where T_N = 0) and 1/(1 + ε²) (where T_N = ±1): **equiripple**, with more ripples the higher N. The ripple in dB is Ap = 10 log₁₀(1 + ε²), so ε = √(10^(Ap/10) − 1).
- At Ω = Ωp, |H|² = 1/(1 + ε²) exactly: here Ωp is the ripple edge, not the 3 dB point.
- DC value: T_N(0) = 0 for N odd (|H(j0)| = 1) and ±1 for N even (|H(j0)| = 1/√(1 + ε²)).
- Beyond Ωp the response falls monotonically; T_N grows faster than x^N, so the transition is sharper than Butterworth of the same order.

**Order formula.** At the stopband edge we need 1 + ε²T_N²(Ωs/Ωp) ≥ 10^(As/10), i.e. T_N(Ωs/Ωp) ≥ d (using ε² = 10^(Ap/10) − 1). Since Ωs/Ωp > 1, T_N = cosh(N arccosh(·)) and

```text
N ≥ arccosh(d) / arccosh(Ωs/Ωp)
```

**Pole locations.** The poles satisfy 1 + ε²T_N²(s/(jΩp)) = 0. Writing s/(jΩp) = cos(w) with complex w = u + jv and solving T_N = cos(Nw) = ±j/ε gives, for the left-half-plane poles,

```text
v = (1/N) arcsinh(1/ε),     θ_k = (2k − 1)π/(2N),   k = 1, …, N
s_k = Ωp [ −sinh(v) sin θ_k  +  j cosh(v) cos θ_k ]
```

So the poles lie on an **ellipse** with semi-minor axis Ωp sinh v (real direction) and semi-major axis Ωp cosh v (imaginary direction). A handy construction: the real part of each pole is that of the corresponding Butterworth pole on a circle of radius Ωp sinh v, and the imaginary part is that of the Butterworth pole on a circle of radius Ωp cosh v. The numerator constant is chosen so that H(j0) = 1 for N odd and 1/√(1 + ε²) for N even.

### Worked example B.2: Chebyshev I order and poles

**Order for the running example.** arccosh(196.51)/arccosh(2.5) = 5.9739/1.5668 = 3.813, so **N = 4**. Check with the polynomials: T₃(2.5) = 4(15.625) − 7.5 = 55 < 196.5 (fails), T₄(2.5) = 8(39.0625) − 8(6.25) + 1 = 263.5 ≥ 196.5 (meets). Attenuation at Ωs: N = 3 gives 10 log₁₀(1 + 0.258925·55²) = 28.9 dB; N = 4 gives 42.5 dB.

**Poles of a normalized third-order, 1 dB design** (Ωp = 1):

```text
ε = √0.258925 = 0.50885
v = (1/3) arcsinh(1/0.50885) = (1/3) arcsinh(1.96523) = 0.47599
sinh v = 0.49417,  cosh v = 1.11544
θ = 30°, 90°, 150°:
s_1,3 = −0.49417·sin 30° ± j1.11544·cos 30° = −0.2471 ± j0.9660
s_2   = −0.49417·sin 90°                    = −0.4942
D(s) = (s + 0.4942)(s² + 0.4942 s + 0.9942) = s³ + 0.9883 s² + 1.2384 s + 0.4913
H(s) = 0.4913 / D(s)              (N odd ⇒ H(j0) = 1)
```

Checks (computed from H(s) and from the defining formula, which agree): |H(j0.5)| and |H(j1)| are both exactly −1.00 dB (ripple troughs: T₃(0.5) = −1, T₃(1) = 1), |H(j1.5)| = −13.4 dB, |H(j2)| = −22.5 dB. Compare the third-order Butterworth with Ωc = 1 at Ω = 2: −18.1 dB.

## Chebyshev Type II filters

Also called inverse Chebyshev. Replace the passband ripple by stopband ripple:

```text
|H(jΩ)|² = 1 / ( 1 + 1/(ε² T_N²(Ωs/Ω)) )   =   ε²T_N²(Ωs/Ω) / (1 + ε²T_N²(Ωs/Ω))
```

**Properties.**

- Monotonic, maximally flat-like passband (|H(j0)| = 1).
- Equiripple stopband: for Ω ≥ Ωs, Ωs/Ω ≤ 1, so T_N² oscillates in [0, 1] and |H|² ≤ ε²/(1 + ε²). Setting this equal to 10^(−As/10) gives ε = 1/√(10^(As/10) − 1). Here Ωs is the stopband edge.
- **Zeros on the jΩ axis** where T_N(Ωs/Ω) = 0, i.e. Ωs/Ω = cos θ_k:

```text
Ω_zk = Ωs / cos θ_k,    θ_k = (2k − 1)π/(2N)
```

  For N odd one θ_k equals π/2, giving a zero at infinity.
- **Poles:** if p_k are the left-half-plane poles of a type I design with Ωp = 1 and the same ε (now the stopband ε), the type II poles are s_k = Ωs/p_k (reciprocals, then scaled). Why: substituting Ω → Ωs/Ω in the type I formula and taking 1 − |H|² turns a type I response into a type II response, and Ω → Ωs/Ω maps each pole p to Ωs/p.
- **Same order formula** as type I: N ≥ arccosh(d)/arccosh(Ωs/Ωp). Type II meets the stopband edge exactly and has margin in the passband.

### Worked example B.3: third-order Chebyshev II, As = 40 dB

Normalize Ωs = 1. ε = 1/√9999 = 0.0100005. v = (1/3)arcsinh(99.995) = 1.76610, sinh v = 2.83849, cosh v = 3.00949.

```text
type I poles (same ε):  −1.4192 ± j2.6063,  −2.8385
reciprocals:            −0.1611 ∓ j0.2959,  −0.3523      ← type II poles
zeros:                  θ = 30°: ±j/cos 30° = ±j1.1547;   θ = 90°: zero at infinity
H(s) = 0.0300 (s² + 1.3333) / (s³ + 0.6746 s² + 0.2271 s + 0.0400)
```

(The constant makes H(0) = 1: 0.0400/1.3333 = 0.0300.) Checks: |H(j1)| = 0.0100 (−40.0 dB, the stopband edge), |H(j1.1547)| = 0 (the transmission zero), |H(j2)| = −40.0 dB (a stopband ripple peak, since T₃(0.5) = −1), |H(j0.5)| = −12.0 dB, |H(j0.2)| = −0.18 dB. With N odd the response keeps falling at 20 dB/decade above the last ripple: |H(j5)| = −44.9 dB.

## Elliptic filters

**Qualitative description.** The elliptic (Cauer) low-pass has

```text
|H(jΩ)|² = 1 / (1 + ε² R_N²(Ω))
```

where R_N is a rational function (a Chebyshev rational function built from Jacobi elliptic functions) that oscillates between −1 and 1 in the passband and has magnitude at least some large L in the stopband. Consequences:

- Equiripple in **both** bands; zeros on the jΩ axis in the stopband (finite transmission zeros, as in Chebyshev II), and the pole pair nearest the band edge lies very close to the jΩ axis.
- **Optimality:** for fixed N, Ap and As, no rational filter of order N has a narrower transition band. Equivalently it meets a given specification with the smallest order.
- Price: the poles nearest the band edge have high Q (close to the jΩ axis), giving the largest group-delay peak near Ωp and the greatest sensitivity to component or coefficient errors (compare chapter 6, 6.8.2).
- For N even the stopband floor is constant (no zero at infinity); for N odd there is a zero at infinity.

**Order formula.** With k = Ωp/Ωs and k₁ = 1/d,

```text
N ≥ K(k) · K(√(1 − k₁²)) / ( K(k₁) · K(√(1 − k²)) )
```

where K(m) = ∫₀^(π/2) dφ / √(1 − m² sin²φ) is the complete elliptic integral of the first kind. K is computed quickly with the arithmetic–geometric mean: K(m) = π / (2·AGM(1, √(1 − m²))). The poles and zeros themselves need Jacobi elliptic functions; in practice they come from design software or tables, and an exam question on elliptic filters is usually qualitative or about the order.

### Worked example B.4: the three orders side by side

The following program (standard library and numpy only) evaluates all three order formulas:

```python
import numpy as np

def K(k):
    """Complete elliptic integral of the first kind, modulus k, via the AGM."""
    a, b = 1.0, np.sqrt(1.0 - k * k)
    for _ in range(30):
        a, b = (a + b) / 2, np.sqrt(a * b)
    return np.pi / (2 * a)

def min_orders(Ap, As, Wp, Ws):
    d = np.sqrt((10 ** (As / 10) - 1) / (10 ** (Ap / 10) - 1))   # discrimination
    r = Ws / Wp                                                   # 1/selectivity
    n_butter = np.log10(d) / np.log10(r)
    n_cheby = np.arccosh(d) / np.arccosh(r)
    k, k1 = 1 / r, 1 / d
    n_ellip = K(k) * K(np.sqrt(1 - k1**2)) / (K(k1) * K(np.sqrt(1 - k**2)))
    return [(name, round(float(n), 3), int(np.ceil(n))) for name, n in
            [("Butterworth", n_butter), ("Chebyshev", n_cheby), ("elliptic", n_ellip)]]

print(min_orders(1, 40, 1000, 2500))
# [('Butterworth', 5.763, 6), ('Chebyshev', 3.813, 4), ('elliptic', 2.95, 3)]
```

More specifications (unrounded order, then the integer order):

```text
Ap    As    Ωs/Ωp    Butterworth     Chebyshev      elliptic
1     40    2.5      5.76 → 6        3.81 → 4       2.95 → 3
1     40    2.0      7.62 → 8        4.54 → 5       3.32 → 4
3     30    2.0      4.99 → 5        3.15 → 4       2.41 → 3
0.5   60    1.5      19.63 → 20      8.99 → 9       5.65 → 6
```

As the transition narrows (Ωs/Ωp → 1) or the discrimination grows, the Butterworth order explodes while the elliptic order grows slowly. A good approximation for the elliptic order is N ≈ ln(16d²)/ln(1/q), with the nome q = exp(−π K(√(1 − k²))/K(k)); for the running example it gives 2.950, matching the exact formula. Since ln(1/q) shrinks only logarithmically as k → 1, the elliptic order stays modest even for very narrow transitions, whereas log(Ωs/Ωp) in the Butterworth formula goes to zero linearly in (Ωs/Ωp − 1).

## Scaling before translating

Causal rational analog prototypes use strictly left-half-plane poles for stability. Scale a normalized lowpass by substituting s/Ωc. If converting to digital by the bilinear transform, decide which digital edge to prewarp; impulse invariance instead preserves sampled impulse behavior but can alias analog spectral content.

**Analog frequency transformations.** Tables give prototypes normalized to a unit edge (Ωc = 1 for Butterworth, Ωp = 1 for Chebyshev I, Ωs = 1 for Chebyshev II). Convert by substitution in H(s):

```text
low-pass  → low-pass, edge Ωc:          s → s/Ωc            (every pole and zero scales by Ωc)
low-pass  → high-pass, edge Ωh:         s → Ωh/s            (edges map as Ω → Ωh/Ω)
low-pass  → band-pass, centre Ω0, width B:  s → (s² + Ω0²)/(B s),   Ω0² = Ωl·Ωu, B = Ωu − Ωl
low-pass  → band-stop:                  s → B s/(s² + Ω0²)
```

The band transformations double the order. Each preserves left-half-plane pole locations, so stability is kept.

**Mapping to discrete time (chapter 7).**

- **Bilinear transform** s = (2/T)(1 − z⁻¹)/(1 + z⁻¹) maps the whole jΩ axis onto the unit circle with Ω = (2/T)tan(ω/2), so there is no aliasing but frequencies are warped. Prewarp each critical digital edge ω to Ω = (2/T)tan(ω/2) before computing the analog order; the order formula then holds exactly for the digital filter. Ripple heights and the equiripple character are preserved, because the map only relabels frequencies.
- **Impulse invariance** h[n] = T·h_c(nT) maps each pole s_k to z_k = e^(s_k T). The digital response is a sum of shifted copies of H_c(jΩ), so it is suitable only for low-pass and band-pass prototypes whose response is small beyond the folding frequency; it cannot be used for high-pass or band-stop designs.

## Worked check

**Question.** Scale H(s)=1/(1+s) to 200 rad/s. What is its cutoff magnitude?

**Answer.** H(s)=1/(1+s/200). The DC gain is one and the cutoff magnitude is 1/√2, about −3.01 dB.

(Equivalently H(s) = 200/(s + 200): the pole moves from −1 to −200. The high-pass version with the same edge is s → 200/s, giving H(s) = s/(s + 200), with the same pole and a zero at s = 0.)

## Common mistakes / exam traps

- **Which edge is normalized.** Butterworth tables use the 3 dB frequency Ωc; Chebyshev I uses the ripple edge Ωp (where attenuation equals Ap, not 3 dB); Chebyshev II uses the stopband edge Ωs. Using the wrong one shifts the whole response.
- **ε vs ripple.** ε = √(10^(Ap/10) − 1), not 10^(−Ap/20). For 1 dB, ε = 0.5088; for 3 dB, ε ≈ 0.998.
- **Rounding order.** Always round N up, never to nearest (5.76 → 6, also 3.05 → 4).
- **Picking poles.** Use only the left-half-plane half of the 2N poles of H(s)H(−s). Putting a right-half-plane pole in H(s) gives an unstable filter with the same magnitude.
- **Chebyshev DC gain.** For N even, |H(j0)| = 1/√(1 + ε²), not 1; set the numerator constant accordingly.
- **Butterworth log base.** Any base works in log d / log(Ωs/Ωp) as long as both logs use the same one; mixing ln and log₁₀ is a common slip.
- **Chebyshev formulas use arccosh,** and they need d ≥ 1 and Ωs/Ωp > 1. Plugging the ripple factor ε in place of d is wrong.
- **Bilinear design.** Compute the analog order from the prewarped edges, not from the digital edges multiplied by 1/T.
- **Elliptic ≠ always best.** Lowest order, but worst group-delay variation and highest pole Q.

## Cheat sheet

```text
d = √[(10^(As/10) − 1)/(10^(Ap/10) − 1)],   r = Ωs/Ωp

Butterworth   |H|² = 1/(1 + (Ω/Ωc)^(2N))                N ≥ log d / log r
              poles Ωc·e^(jπ(2k+N−1)/(2N)), k = 1..N (LHP);   −3 dB at Ωc; 20N dB/decade
              Ωc ∈ [Ωp/(10^(Ap/10)−1)^(1/2N),  Ωs/(10^(As/10)−1)^(1/2N)]
Chebyshev I   |H|² = 1/(1 + ε²T_N²(Ω/Ωp)),  ε = √(10^(Ap/10) − 1)
              N ≥ arccosh d / arccosh r
              v = arcsinh(1/ε)/N,  θk = (2k−1)π/(2N)
              s_k = Ωp(−sinh v sin θk + j cosh v cos θk)       (ellipse)
              |H(j0)| = 1 (N odd), 1/√(1+ε²) (N even)
Chebyshev II  |H|² = 1/(1 + 1/(ε²T_N²(Ωs/Ω))),  ε = 1/√(10^(As/10) − 1)
              zeros ±jΩs/cos θk;  poles Ωs/p_k (p_k = type I poles, same ε, unit edge)
              same N formula as type I
Elliptic      equiripple both bands; minimum order
              N ≥ K(k)K(√(1−k1²)) / (K(k1)K(√(1−k²))),  k = 1/r, k1 = 1/d
              K(m) = π/(2·AGM(1, √(1−m²)))
T_N: T0 = 1, T1 = x, T_{N+1} = 2xT_N − T_{N−1};  T2 = 2x²−1, T3 = 4x³−3x, T4 = 8x⁴−8x²+1
Transforms: LP s→s/Ωc;  HP s→Ωh/s;  BP s→(s²+Ω0²)/(Bs);  BS s→Bs/(s²+Ω0²)
```

## Practice problems

**1. Butterworth order.** Find the minimum Butterworth order for Ap = 3 dB at Ωp = 1 rad/s and As = 30 dB at Ωs = 2 rad/s. If Ωc is chosen to meet the passband exactly, what is the attenuation at Ωs?

**Solution.** d² = (10³ − 1)/(10^0.3 − 1) = 999/0.99526 = 1003.8, so log₁₀ d = 1.5008, and N ≥ 1.5008/0.30103 = 4.986 → **N = 5**. Ωc = Ωp/(0.99526)^(1/10) = 1.0005 rad/s (essentially the 3 dB edge). Attenuation at 2: 10 log₁₀(1 + (2/1.0005)¹⁰) = 30.09 dB, just meeting 30 dB, as expected since 4.986 is barely below 5.

**2. Butterworth poles.** Give the poles and denominator polynomial of a fourth-order Butterworth low-pass with Ωc = 500 rad/s.

**Solution.** Angles π(2k + 3)/8 for k = 1…4: 112.5°, 157.5°, 202.5°, 247.5°. Poles 500e^(±j112.5°) = −191.34 ± j461.94 and 500e^(±j157.5°) = −461.94 ± j191.34. Scaling the normalized polynomial by s → s/500 and multiplying through by 500⁴: D(s) = s⁴ + 2.6131(500)s³ + 3.4142(500²)s² + 2.6131(500³)s + 500⁴ = s⁴ + 1306.6s³ + 8.5355·10⁵s² + 3.2664·10⁸s + 6.25·10¹⁰, and H(s) = 6.25·10¹⁰/D(s).

**3. Chebyshev I order and comparison.** For Ap = 0.5 dB, As = 60 dB and Ωs/Ωp = 1.5, find ε and the Chebyshev order; compare with Butterworth.

**Solution.** ε = √(10^0.05 − 1) = √0.12202 = 0.3493. d = √((10⁶ − 1)/0.12202) = 2862.8. Chebyshev: arccosh(2862.8)/arccosh(1.5) = 8.6527/0.96242 = 8.99 → **N = 9**. Butterworth: log(2862.8)/log(1.5) = 3.4568/0.17609 = 19.63 → N = 20. (Elliptic: 5.65 → 6.)

**4. Second-order Chebyshev I.** Find the poles and H(s) of a normalized (Ωp = 1) second-order Chebyshev I filter with 1 dB ripple, and its gain at DC and at Ω = 2.

**Solution.** ε = 0.50885, v = (1/2)arcsinh(1.96523) = 0.71399, sinh v = 0.77622, cosh v = 1.26590. θ = 45°, 135°: s = −0.77622(0.70711) ± j1.26590(0.70711) = −0.5489 ± j0.8951. D(s) = s² + 1.0977s + 1.1025. N is even, so H(j0) = 1/√(1 + ε²) = 0.8913 (−1 dB): H(s) = 0.8913·1.1025/D(s) = 0.9826/D(s). At Ω = 2: T₂(2) = 7, attenuation 10 log₁₀(1 + 0.258925·49) = 11.36 dB.

**5. Chebyshev II zeros.** A fourth-order Chebyshev II low-pass has its stopband edge at Ωs = 1000 rad/s. Where are its transmission zeros, and does it have a zero at infinity?

**Solution.** θ_k = (2k − 1)π/8: 22.5° and 67.5° (the others repeat these by symmetry). Zeros at ±j1000/cos 22.5° = ±j1082.4 rad/s and ±j1000/cos 67.5° = ±j2613.1 rad/s. All four finite zeros account for the full order, so the numerator and denominator have equal degree: no zero at infinity, and the stopband ripple continues to Ω → ∞ with the same floor.

**6. High-pass by transformation.** Starting from the normalized second-order Butterworth low-pass, write a high-pass Butterworth with 3 dB edge 100 rad/s and verify its gain at the edge and at high frequency.

**Solution.** H_LP(s) = 1/(s² + √2 s + 1). Substitute s → 100/s: H_HP(s) = 1/(10⁴/s² + 100√2/s + 1) = s²/(s² + 141.42s + 10⁴). At Ω = 100: |H|² = 10⁸/((10⁴ − 10⁴)² + (141.42·100)²) = 10⁸/(2·10⁸) = 1/2 (−3 dB) ✓. As Ω → ∞, |H| → 1 ✓; at Ω → 0 it falls as (Ω/100)², 40 dB/decade.

**7. Prewarping.** A digital low-pass must have its 1 dB edge at ω = 0.2π and its 40 dB edge at ω = 0.5π, designed by the bilinear transform with T = 2. Find the analog edges and the Chebyshev I order.

**Solution.** With T = 2, Ω = tan(ω/2): Ωp = tan(0.1π) = 0.32492, Ωs = tan(0.25π) = 1. Ratio 3.0777. d = 196.51 as in the running example. N ≥ arccosh(196.51)/arccosh(3.0777) = 5.9739/1.7898 = 3.34 → **N = 4**. Using the unwarped ratio 0.5π/0.2π = 2.5 would give 3.81 → 4 here too, but the computed margin would be wrong; with tighter specifications the two can differ by an order.
