# C · Original Practice and Answers

These are original review problems and solutions, not answers reproduced from the book.

## Quick review

- **Linear convolution:** For a=[2,1] and b=[1,3,2], the result is [2,7,7,2]; its length is 2+3−1=4, so using a shorter circular convolution generally folds terms.
- **Sampling:** A 760 Hz real cosine sampled at 1000 Hz has the same samples as a 240 Hz cosine of the same amplitude and zero initial phase. The normalized frequencies differ by a sign modulo one.
- **Prediction:** If e[n]=x[n]−0.6x[n−1], the residual filter is 1−0.6z⁻¹ and the synthesis filter is its reciprocal.

## Worked check

**Question.** A length-7 symmetric FIR runs at 8 ksample/s. Away from response nulls, what is its group delay?

**Answer.** (7−1)/2=3 samples, or 0.375 ms. A jump of phase at a response null does not change that passband delay.
