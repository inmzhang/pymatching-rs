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
PMRS_ACCURACY_SHOTS=50000 \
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
circuits with `rounds=distance` and uniform circuit-level noise at
`p=1e-3`: after-Clifford and before-round data depolarization, measurement
flips, and reset flips. Timing excludes graph construction and lazy GAP-cut
inference. Each value is the median of five interleaved trials over 512 shots,
with each trial repeated to approximately 100 ms, then divided by the `d`
rounds in each shot and reported as ns/round.

The C++ path crosses the bridge once and runs the shot loop in C++. The Rust
path calls the public single-shot API. This measures the current public call
paths, including their boundary-crossing overhead.

## Results

Measured 2026-07-18 on Linux 7.0.5 with an Intel Core i5-14600KF pinned to CPU
2 using rustc 1.97.0, GCC 16.1.1, and PyMatching commit
`c60642af5a5b342d633e2e2b818b9fdb9696e828`.

No hard-decoder failures were observed at distances 9 and 11 in this sample.
At distance 11, correlations cost about 2.5x to 2.6x per round; GAP cost about
24x to 27x over its corresponding hard decoder. Rust overhead was most visible
for distance-3 hard decoding and small for larger or GAP cases.

| API | Basis | d | Decoder | Accuracy | Errors | ns/round |
|---|---:|---:|---|---:|---:|---:|
| C++ | X | 3 | matching | 99.912% | 44/50000 | 22 |
| Rust | X | 3 | matching | 99.912% | 44/50000 | 41 |
| C++ | X | 3 | correlated | 99.912% | 44/50000 | 43 |
| Rust | X | 3 | correlated | 99.912% | 44/50000 | 60 |
| C++ | X | 3 | matching+GAP | 99.912% | 44/50000 | 402 |
| Rust | X | 3 | matching+GAP | 99.912% | 44/50000 | 420 |
| C++ | X | 3 | correlated+GAP | 99.784% | 108/50000 | 855 |
| Rust | X | 3 | correlated+GAP | 99.784% | 108/50000 | 873 |
| C++ | X | 5 | matching | 99.976% | 12/50000 | 62 |
| Rust | X | 5 | matching | 99.976% | 12/50000 | 80 |
| C++ | X | 5 | correlated | 99.980% | 10/50000 | 156 |
| Rust | X | 5 | correlated | 99.980% | 10/50000 | 170 |
| C++ | X | 5 | matching+GAP | 99.976% | 12/50000 | 1482 |
| Rust | X | 5 | matching+GAP | 99.976% | 12/50000 | 1490 |
| C++ | X | 5 | correlated+GAP | 99.968% | 16/50000 | 4757 |
| Rust | X | 5 | correlated+GAP | 99.968% | 16/50000 | 4789 |
| C++ | X | 7 | matching | 99.998% | 1/50000 | 139 |
| Rust | X | 7 | matching | 99.998% | 1/50000 | 166 |
| C++ | X | 7 | correlated | 100.000% | 0/50000 | 347 |
| Rust | X | 7 | correlated | 100.000% | 0/50000 | 365 |
| C++ | X | 7 | matching+GAP | 99.998% | 1/50000 | 3772 |
| Rust | X | 7 | matching+GAP | 99.998% | 1/50000 | 3785 |
| C++ | X | 7 | correlated+GAP | 99.998% | 1/50000 | 10309 |
| Rust | X | 7 | correlated+GAP | 99.998% | 1/50000 | 10265 |
| C++ | X | 9 | matching | 100.000% | 0/50000 | 241 |
| Rust | X | 9 | matching | 100.000% | 0/50000 | 280 |
| C++ | X | 9 | correlated | 100.000% | 0/50000 | 608 |
| Rust | X | 9 | correlated | 100.000% | 0/50000 | 629 |
| C++ | X | 9 | matching+GAP | 100.000% | 0/50000 | 6555 |
| Rust | X | 9 | matching+GAP | 100.000% | 0/50000 | 6544 |
| C++ | X | 9 | correlated+GAP | 100.000% | 0/50000 | 16671 |
| Rust | X | 9 | correlated+GAP | 100.000% | 0/50000 | 16569 |
| C++ | X | 11 | matching | 100.000% | 0/50000 | 371 |
| Rust | X | 11 | matching | 100.000% | 0/50000 | 419 |
| C++ | X | 11 | correlated | 100.000% | 0/50000 | 924 |
| Rust | X | 11 | correlated | 100.000% | 0/50000 | 953 |
| C++ | X | 11 | matching+GAP | 100.000% | 0/50000 | 10183 |
| Rust | X | 11 | matching+GAP | 100.000% | 0/50000 | 10197 |
| C++ | X | 11 | correlated+GAP | 100.000% | 0/50000 | 24916 |
| Rust | X | 11 | correlated+GAP | 100.000% | 0/50000 | 25132 |
| C++ | Z | 3 | matching | 99.936% | 32/50000 | 23 |
| Rust | Z | 3 | matching | 99.936% | 32/50000 | 43 |
| C++ | Z | 3 | correlated | 99.894% | 53/50000 | 46 |
| Rust | Z | 3 | correlated | 99.894% | 53/50000 | 64 |
| C++ | Z | 3 | matching+GAP | 99.936% | 32/50000 | 395 |
| Rust | Z | 3 | matching+GAP | 99.936% | 32/50000 | 416 |
| C++ | Z | 3 | correlated+GAP | 99.838% | 81/50000 | 994 |
| Rust | Z | 3 | correlated+GAP | 99.838% | 81/50000 | 1011 |
| C++ | Z | 5 | matching | 99.986% | 7/50000 | 67 |
| Rust | Z | 5 | matching | 99.986% | 7/50000 | 85 |
| C++ | Z | 5 | correlated | 99.994% | 3/50000 | 181 |
| Rust | Z | 5 | correlated | 99.994% | 3/50000 | 194 |
| C++ | Z | 5 | matching+GAP | 99.986% | 7/50000 | 1432 |
| Rust | Z | 5 | matching+GAP | 99.986% | 7/50000 | 1433 |
| C++ | Z | 5 | correlated+GAP | 99.982% | 9/50000 | 4596 |
| Rust | Z | 5 | correlated+GAP | 99.982% | 9/50000 | 4579 |
| C++ | Z | 7 | matching | 100.000% | 0/50000 | 136 |
| Rust | Z | 7 | matching | 100.000% | 0/50000 | 163 |
| C++ | Z | 7 | correlated | 100.000% | 0/50000 | 357 |
| Rust | Z | 7 | correlated | 100.000% | 0/50000 | 369 |
| C++ | Z | 7 | matching+GAP | 100.000% | 0/50000 | 3357 |
| Rust | Z | 7 | matching+GAP | 100.000% | 0/50000 | 3419 |
| C++ | Z | 7 | correlated+GAP | 99.998% | 1/50000 | 9492 |
| Rust | Z | 7 | correlated+GAP | 99.998% | 1/50000 | 9469 |
| C++ | Z | 9 | matching | 100.000% | 0/50000 | 245 |
| Rust | Z | 9 | matching | 100.000% | 0/50000 | 275 |
| C++ | Z | 9 | correlated | 100.000% | 0/50000 | 601 |
| Rust | Z | 9 | correlated | 100.000% | 0/50000 | 627 |
| C++ | Z | 9 | matching+GAP | 100.000% | 0/50000 | 5976 |
| Rust | Z | 9 | matching+GAP | 100.000% | 0/50000 | 6004 |
| C++ | Z | 9 | correlated+GAP | 100.000% | 0/50000 | 15453 |
| Rust | Z | 9 | correlated+GAP | 100.000% | 0/50000 | 15610 |
| C++ | Z | 11 | matching | 100.000% | 0/50000 | 382 |
| Rust | Z | 11 | matching | 100.000% | 0/50000 | 433 |
| C++ | Z | 11 | correlated | 100.000% | 0/50000 | 995 |
| Rust | Z | 11 | correlated | 100.000% | 0/50000 | 1037 |
| C++ | Z | 11 | matching+GAP | 100.000% | 0/50000 | 9452 |
| Rust | Z | 11 | matching+GAP | 100.000% | 0/50000 | 9497 |
| C++ | Z | 11 | correlated+GAP | 100.000% | 0/50000 | 23913 |
| Rust | Z | 11 | correlated+GAP | 100.000% | 0/50000 | 23592 |
