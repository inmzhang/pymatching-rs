# Surface-code benchmark

This benchmark covers all 80 combinations of:

* API: C++ bridge and safe Rust
* memory basis: X and Z
* code distance: 3, 5, 7, 9, and 11
* decoder: matching, native correlated matching, matching with GAP, and
  correlated matching with GAP

GAP variants use the lower-weight logical class as the hard prediction for
accuracy. C++ and Rust predictions are asserted to match bit-for-bit.

## Run

```bash
./benchmark/run.sh
```

The workload can be shortened or extended with:

```bash
PMRS_ACCURACY_SHOTS=20000 \
PMRS_TIMING_SHOTS=512 \
PMRS_TIMING_REPEATS=5 \
PMRS_TIMING_TARGET_MS=100 \
./benchmark/run.sh
```

For stable measurements on Linux, pin the command to an otherwise idle core:

```bash
taskset -c 2 ./benchmark/run.sh
```

Accuracy uses seeded shots generated from rotated X- and Z-memory Stim
circuits with `rounds=distance`, 1% after-Clifford depolarization, and no
other noise. Timing excludes graph construction and lazy GAP-cut inference.
Each value is the median of five interleaved trials over 512 shots, with each
trial repeated to approximately 100 ms.

The C++ path crosses the bridge once and runs the shot loop in C++. The Rust
path calls the public single-shot API. This measures the current public call
paths, including their boundary-crossing overhead.

## Results

Measured 2026-07-18 on Linux 7.0.5 with an Intel Core i5-14600KF pinned to CPU
2 using rustc 1.97.0, GCC 16.1.1, and PyMatching commit
`c60642af5a5b342d633e2e2b818b9fdb9696e828`.

Native correlated hard decoding was most accurate from distance 5 upward on
both memories. At distance 11, correlations cost about 2.6x; GAP cost about
4.3x to 4.7x over its corresponding hard decoder. Rust overhead was most
visible for sub-microsecond distance-3 hard decoding and small for larger or
GAP cases.

| API | Basis | d | Decoder | Accuracy | Errors | ns/shot |
|---|---:|---:|---|---:|---:|---:|
| C++ | X | 3 | matching | 97.615% | 477/20000 | 190 |
| Rust | X | 3 | matching | 97.615% | 477/20000 | 254 |
| C++ | X | 3 | correlated | 97.470% | 506/20000 | 560 |
| Rust | X | 3 | correlated | 97.470% | 506/20000 | 636 |
| C++ | X | 3 | matching+GAP | 97.615% | 477/20000 | 1504 |
| Rust | X | 3 | matching+GAP | 97.615% | 477/20000 | 1581 |
| C++ | X | 3 | correlated+GAP | 96.585% | 683/20000 | 4133 |
| Rust | X | 3 | correlated+GAP | 96.585% | 683/20000 | 4206 |
| C++ | X | 5 | matching | 96.670% | 666/20000 | 2175 |
| Rust | X | 5 | matching | 96.670% | 666/20000 | 2327 |
| C++ | X | 5 | correlated | 97.665% | 467/20000 | 5768 |
| Rust | X | 5 | correlated | 97.665% | 467/20000 | 5879 |
| C++ | X | 5 | matching+GAP | 96.665% | 667/20000 | 11890 |
| Rust | X | 5 | matching+GAP | 96.665% | 667/20000 | 11927 |
| C++ | X | 5 | correlated+GAP | 96.605% | 679/20000 | 29942 |
| Rust | X | 5 | correlated+GAP | 96.605% | 679/20000 | 29890 |
| C++ | X | 7 | matching | 96.350% | 730/20000 | 7758 |
| Rust | X | 7 | matching | 96.350% | 730/20000 | 8163 |
| C++ | X | 7 | correlated | 97.740% | 452/20000 | 20417 |
| Rust | X | 7 | correlated | 97.740% | 452/20000 | 20966 |
| C++ | X | 7 | matching+GAP | 96.355% | 729/20000 | 37352 |
| Rust | X | 7 | matching+GAP | 96.355% | 729/20000 | 37046 |
| C++ | X | 7 | correlated+GAP | 96.980% | 604/20000 | 91118 |
| Rust | X | 7 | correlated+GAP | 96.980% | 604/20000 | 91878 |
| C++ | X | 9 | matching | 96.025% | 795/20000 | 20388 |
| Rust | X | 9 | matching | 96.025% | 795/20000 | 21222 |
| C++ | X | 9 | correlated | 98.165% | 367/20000 | 54395 |
| Rust | X | 9 | correlated | 98.165% | 367/20000 | 57238 |
| C++ | X | 9 | matching+GAP | 96.035% | 793/20000 | 89898 |
| Rust | X | 9 | matching+GAP | 96.035% | 793/20000 | 90552 |
| C++ | X | 9 | correlated+GAP | 97.215% | 557/20000 | 224422 |
| Rust | X | 9 | correlated+GAP | 97.215% | 557/20000 | 223824 |
| C++ | X | 11 | matching | 96.015% | 797/20000 | 41215 |
| Rust | X | 11 | matching | 96.015% | 797/20000 | 42312 |
| C++ | X | 11 | correlated | 98.490% | 302/20000 | 106127 |
| Rust | X | 11 | correlated | 98.490% | 302/20000 | 108049 |
| C++ | X | 11 | matching+GAP | 96.005% | 799/20000 | 190403 |
| Rust | X | 11 | matching+GAP | 96.005% | 799/20000 | 192749 |
| C++ | X | 11 | correlated+GAP | 97.515% | 497/20000 | 474169 |
| Rust | X | 11 | correlated+GAP | 97.515% | 497/20000 | 477687 |
| C++ | Z | 3 | matching | 98.155% | 369/20000 | 189 |
| Rust | Z | 3 | matching | 98.155% | 369/20000 | 255 |
| C++ | Z | 3 | correlated | 98.195% | 361/20000 | 587 |
| Rust | Z | 3 | correlated | 98.195% | 361/20000 | 659 |
| C++ | Z | 3 | matching+GAP | 98.155% | 369/20000 | 1450 |
| Rust | Z | 3 | matching+GAP | 98.155% | 369/20000 | 1512 |
| C++ | Z | 3 | correlated+GAP | 97.230% | 554/20000 | 4422 |
| Rust | Z | 3 | correlated+GAP | 97.230% | 554/20000 | 4538 |
| C++ | Z | 5 | matching | 97.420% | 516/20000 | 1944 |
| Rust | Z | 5 | matching | 97.420% | 516/20000 | 2087 |
| C++ | Z | 5 | correlated | 97.860% | 428/20000 | 5185 |
| Rust | Z | 5 | correlated | 97.860% | 428/20000 | 5327 |
| C++ | Z | 5 | matching+GAP | 97.395% | 521/20000 | 10519 |
| Rust | Z | 5 | matching+GAP | 97.395% | 521/20000 | 10602 |
| C++ | Z | 5 | correlated+GAP | 97.050% | 590/20000 | 28097 |
| Rust | Z | 5 | correlated+GAP | 97.050% | 590/20000 | 28200 |
| C++ | Z | 7 | matching | 97.540% | 492/20000 | 7424 |
| Rust | Z | 7 | matching | 97.540% | 492/20000 | 7830 |
| C++ | Z | 7 | correlated | 98.435% | 313/20000 | 19770 |
| Rust | Z | 7 | correlated | 98.435% | 313/20000 | 20165 |
| C++ | Z | 7 | matching+GAP | 97.515% | 497/20000 | 34071 |
| Rust | Z | 7 | matching+GAP | 97.515% | 497/20000 | 34378 |
| C++ | Z | 7 | correlated+GAP | 97.860% | 428/20000 | 87043 |
| Rust | Z | 7 | correlated+GAP | 97.860% | 428/20000 | 87442 |
| C++ | Z | 9 | matching | 97.580% | 484/20000 | 19522 |
| Rust | Z | 9 | matching | 97.580% | 484/20000 | 20230 |
| C++ | Z | 9 | correlated | 98.695% | 261/20000 | 51138 |
| Rust | Z | 9 | correlated | 98.695% | 261/20000 | 50622 |
| C++ | Z | 9 | matching+GAP | 97.585% | 483/20000 | 85024 |
| Rust | Z | 9 | matching+GAP | 97.585% | 483/20000 | 85130 |
| C++ | Z | 9 | correlated+GAP | 98.135% | 373/20000 | 215748 |
| Rust | Z | 9 | correlated+GAP | 98.135% | 373/20000 | 212655 |
| C++ | Z | 11 | matching | 97.675% | 465/20000 | 39874 |
| Rust | Z | 11 | matching | 97.675% | 465/20000 | 40851 |
| C++ | Z | 11 | correlated | 99.025% | 195/20000 | 103259 |
| Rust | Z | 11 | correlated | 99.025% | 195/20000 | 104824 |
| C++ | Z | 11 | matching+GAP | 97.660% | 468/20000 | 180023 |
| Rust | Z | 11 | matching+GAP | 97.660% | 468/20000 | 182946 |
| C++ | Z | 11 | correlated+GAP | 98.440% | 312/20000 | 448014 |
| Rust | Z | 11 | correlated+GAP | 98.440% | 312/20000 | 458010 |
