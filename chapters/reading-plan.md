# Reading Plan

Start with discrete-time indexing, convolution and the meaning of an LTI system. Keep three frequency variables distinct: the continuous-time frequency in hertz, the normalized angle in radians per sample, and the integer DFT bin of a finite record. A beautiful graph with mixed units is still wrong.

Use the z-transform and its region of convergence to reason about causality and stability before selecting a realization. Check whether your task needs an exact frequency-grid calculation, a practical estimate from noisy data, or an efficient transform. Those are different questions.

![Even and odd input samples produce two half transforms that are combined into one full spectrum](../images/radix-split.svg)

For the [Python FFT](../examples/fft_lab.py) and [Rust FFT](../examples/fft_lab.rs), predict the nonzero bins of a complex exponential before running the program. For the [Python acquisition lab](../examples/acquisition.py) and [Rust acquisition lab](../examples/acquisition.rs), predict which of two estimators changes its ADC code at the same bin boundary.

Each chapter note teaches its topics in full and ends with exam traps, a cheat sheet and solved practice problems. The book's own problem sets are not reproduced; the appendices add original practice instead of answer keys.
