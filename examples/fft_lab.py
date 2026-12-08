"""Radix-2 FFT, independent direct DFT, and synthetic fixture checks."""
from cmath import exp
from itertools import product
from math import tau


def dft(x):
    n = len(x)
    return [sum(v * exp(-1j * tau * k * j / n) for j, v in enumerate(x))
            for k in range(n)]


def fft(x):
    n = len(x)
    if not n or n & (n - 1):
        raise ValueError("radix-2 FFT requires a nonempty power-of-two length")
    if n == 1:
        return list(x)
    even, odd = fft(x[::2]), fft(x[1::2])
    rotated = [exp(-1j * tau * k / n) * v for k, v in enumerate(odd)]
    return ([a + b for a, b in zip(even, rotated)] +
            [a - b for a, b in zip(even, rotated)])


def ifft(x):
    return [v.conjugate() / len(x) for v in fft([v.conjugate() for v in x])]


def verify(x):
    actual = fft(x)
    assert all(abs(a - b) < 1e-9 for a, b in zip(actual, dft(x), strict=True))
    assert all(abs(a - b) < 1e-9 for a, b in zip(x, ifft(actual), strict=True))
    assert abs(sum(abs(v)**2 for v in x) -
               sum(abs(v)**2 for v in actual) / len(x)) < 1e-8


def main():
    n_cases = 0
    for n in (1, 2, 4, 8):
        for x in product((-1, 0, 1), repeat=n):
            verify(x)
            n_cases += 1
    for n in (16, 32, 64, 128):
        for seed in range(11):
            verify([complex(((i * (seed + 1) + 3) % 17 - 8) / 8,
                            ((i * i + seed * 7) % 13 - 6) / 6)
                    for i in range(n)])
            n_cases += 1
    for invalid in ([], [0] * 3):
        try:
            fft(invalid)
        except ValueError:
            continue
        raise AssertionError("invalid length accepted")
    tone = [exp(1j * tau * 3 * i / 16) for i in range(16)]
    bins = fft(tone)
    assert abs(bins[3] - 16) < 1e-9
    assert max(abs(v) for i, v in enumerate(bins) if i != 3) < 1e-9
    assert n_cases == 6698
    print(f"{n_cases:,} traces: direct DFT, inverse round trip, Parseval; tone at bin 3")


if __name__ == "__main__":
    main()
