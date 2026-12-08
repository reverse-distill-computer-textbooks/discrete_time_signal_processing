"""Separate finite acquisition, bin quantization, and decoded error."""
from fractions import Fraction
from itertools import product
from math import exp, floor


def run(samples, a, levels, initial=0.0):
    if not 0 <= a <= 1 or levels < 2:
        raise ValueError("invalid retention or number of levels")
    y = initial
    for x in samples:
        y = a * y + (1 - a) * x
        code = min(levels - 1, max(0, floor(levels * y)))
        decoded = (code + 0.5) / levels
        yield y, code, (y - x), (decoded - y)


def main():
    points = traces = 0
    for a in (Fraction(0), Fraction(1, 4), Fraction(3, 4), Fraction(1)):
        for xs in product([0, 0.25, 0.5, 0.75, 1], repeat=5):
            for n, (y, code, e_acq, e_quant) in enumerate(run(xs, float(a), 8), 1):
                target = xs[n-1]
                exact_y = (1 - a) * sum(a**(n-1-k) * Fraction(x) for k, x in enumerate(xs[:n]))
                assert y == exact_y
                assert code == min(7, (8 * exact_y).numerator // (8 * exact_y).denominator)
                assert abs(e_quant) <= 1 / 16
                assert e_acq + e_quant == (code + 0.5) / 8 - target
                points += 1
            traces += 1
    assert (traces, points) == (12500, 62500)
    # A sample on an ideal decision boundary can change code even below half a bin.
    _, code, e, _ = next(run([0.5], 1/8192, 4096))
    assert code == 2047 and abs(e) < 0.5 / 4096
    print("12,500 traces; 62,500 samples; acquisition and quantization verified separately")
    print(f"2 us, tau 0.25 us: {4096 * exp(-2/.25):.3f} LSB before quantization")
    print("Half-LSB acquisition budget does not imply equal code: 2047 versus 2048")


if __name__ == "__main__":
    main()
