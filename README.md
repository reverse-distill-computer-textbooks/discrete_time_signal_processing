# Discrete-Time Signal Processing: study companion

Original study notes keyed to Alan V. Oppenheim and Ronald W. Schafer, *Discrete-Time Signal Processing*, third edition (Pearson, released 2009, ©2010, ISBN 9780131988422). The notes follow the printed reading order, with editorial labels for the numbered sections. Each chapter is written to be studied on its own, with derivations, worked numerical examples, and practice problems with full solutions; the book remains the reference for its figures and problem sets. No book exercises or solutions are reproduced.

## Read and run

Clone this repository, run `python3 -m http.server 8000` at its root, then visit <http://localhost:8000>. The static reader has a chapter index, deep links to sections, chapter text search, and highlighted Python and Rust source previews. Or open the [Markdown chapters](chapters/) directly.

```sh
python3 examples/fft_lab.py
rustc --edition=2021 examples/fft_lab.rs -o /tmp/dsp-fft
/tmp/dsp-fft
python3 examples/acquisition.py
rustc --edition=2021 examples/acquisition.rs -o /tmp/dsp-acquisition
/tmp/dsp-acquisition
```

The FFT lab compares an educational radix-2 implementation against a direct transform, an inverse round trip, and Parseval’s identity across 6,698 traces. The acquisition lab compares 62,500 simulated samples against an exact finite oracle, tracking settling and quantization separately. Neither lab needs third-party Python or Rust libraries.

## Sources and license

- [Pearson’s third-edition catalog](https://www.pearson.com/en-ca/subject-catalog/p/discrete-time-signal-processing/P200000003226/9780136115168)
- [Detailed contents hosted by Carnegie Mellon University ECE](https://course.ece.cmu.edu/~ece491/resources/TOC_OSYP.pdf)
- [MIT license](LICENSE) for the repository’s original work only.
