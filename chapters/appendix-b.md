# B · Continuous-Time Filters

## Match the prototype to requirements

A Butterworth magnitude is maximally flat at DC for the lowpass prototype. Chebyshev Type I trades passband ripple for a sharper transition. Elliptic designs permit ripple in both bands and have finite stopband transmission zeros. Compare group delay too if pulse shape matters.

## Scaling before translating

Causal rational analog prototypes use strictly left-half-plane poles for stability. Scale a normalized lowpass by substituting s/Ωc. If converting to digital by the bilinear transform, decide which digital edge to prewarp; impulse invariance instead preserves sampled impulse behavior but can alias analog spectral content.

## Worked check

**Question.** Scale H(s)=1/(1+s) to 200 rad/s. What is its cutoff magnitude?

**Answer.** H(s)=1/(1+s/200). The DC gain is one and the cutoff magnitude is 1/√2, about −3.01 dB.
