# A · Random Signals

## Ensembles and time averages

One realization is one draw from a process. To treat a time average as an ensemble expectation requires appropriate ergodicity; stationarity alone is insufficient. For example, draw one random constant and repeat it forever. Its statistics are unchanged by shifting time, but its sample mean is the particular draw.

## Lag statistics and filtering

For real centered wide-sense stationary x, rₓ[k]=E{x[n]x[n−k]} depends only on lag; rₓ[0] is the average power. White noise has zero nonzero-lag covariance but is not necessarily independent. Stable LTI filtering scales the power spectral density by squared response magnitude. Even white excitation may yield adjacent outputs that share inputs and are therefore correlated.

## Worked check

**Question.** Unit-variance centered white noise enters y[n]=(x[n]+x[n−1])/2. Find rᵧ[0] and rᵧ[1].

**Answer.** The squared weights give rᵧ[0]=1/2. Adjacent outputs share one input with weight product 1/4, so rᵧ[1]=1/4.
