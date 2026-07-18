# Surface-code benchmark

This benchmark covers all 80 combinations of:

* API: C++ bridge and safe Rust
* memory basis: X and Z
* code distance: 3, 5, 7, 9, and 11
* decoder: matching, native correlated matching, matching with GAP, and
  correlated matching with GAP

GAP variants return exactly the corresponding hard decoder prediction. C++
and Rust predictions, and each hard/GAP pair, are asserted to match bit-for-bit.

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
Native correlations improved or tied matching except for the Z-memory
distance-3 sample; the same low-distance regression was reproduced with the
upstream PyMatching CLI. For an uncached syndrome, GAP uses two decoder calls
for one observable. At this low error rate the hard solve is usually nearly
empty while the complementary solve forces a distance-spanning logical
correction, so its wall time is substantially more than 2x. Reusing scratch
buffers and caching the all-zero-syndrome result reduces that overhead most at
low distances, where empty syndromes are common. Rust overhead was most visible
for distance-3 hard decoding and small for larger or GAP cases.

| API | Basis | d | Decoder | Accuracy | Errors | ns/round |
|---|---:|---:|---|---:|---:|---:|
| C++ | X | 3 | matching | 99.912% | 44/50000 | 22 |
| Rust | X | 3 | matching | 99.912% | 44/50000 | 41 |
| C++ | X | 3 | correlated | 99.912% | 44/50000 | 42 |
| Rust | X | 3 | correlated | 99.912% | 44/50000 | 61 |
| C++ | X | 3 | matching+GAP | 99.912% | 44/50000 | 86 |
| Rust | X | 3 | matching+GAP | 99.912% | 44/50000 | 100 |
| C++ | X | 3 | correlated+GAP | 99.912% | 44/50000 | 242 |
| Rust | X | 3 | correlated+GAP | 99.912% | 44/50000 | 259 |
| C++ | X | 5 | matching | 99.976% | 12/50000 | 61 |
| Rust | X | 5 | matching | 99.976% | 12/50000 | 83 |
| C++ | X | 5 | correlated | 99.980% | 10/50000 | 154 |
| Rust | X | 5 | correlated | 99.980% | 10/50000 | 174 |
| C++ | X | 5 | matching+GAP | 99.976% | 12/50000 | 1035 |
| Rust | X | 5 | matching+GAP | 99.976% | 12/50000 | 1036 |
| C++ | X | 5 | correlated+GAP | 99.980% | 10/50000 | 2920 |
| Rust | X | 5 | correlated+GAP | 99.980% | 10/50000 | 2928 |
| C++ | X | 7 | matching | 99.998% | 1/50000 | 140 |
| Rust | X | 7 | matching | 99.998% | 1/50000 | 169 |
| C++ | X | 7 | correlated | 100.000% | 0/50000 | 348 |
| Rust | X | 7 | correlated | 100.000% | 0/50000 | 374 |
| C++ | X | 7 | matching+GAP | 99.998% | 1/50000 | 3438 |
| Rust | X | 7 | matching+GAP | 99.998% | 1/50000 | 3442 |
| C++ | X | 7 | correlated+GAP | 100.000% | 0/50000 | 9229 |
| Rust | X | 7 | correlated+GAP | 100.000% | 0/50000 | 9349 |
| C++ | X | 9 | matching | 100.000% | 0/50000 | 246 |
| Rust | X | 9 | matching | 100.000% | 0/50000 | 287 |
| C++ | X | 9 | correlated | 100.000% | 0/50000 | 607 |
| Rust | X | 9 | correlated | 100.000% | 0/50000 | 646 |
| C++ | X | 9 | matching+GAP | 100.000% | 0/50000 | 6545 |
| Rust | X | 9 | matching+GAP | 100.000% | 0/50000 | 6563 |
| C++ | X | 9 | correlated+GAP | 100.000% | 0/50000 | 16721 |
| Rust | X | 9 | correlated+GAP | 100.000% | 0/50000 | 16918 |
| C++ | X | 11 | matching | 100.000% | 0/50000 | 386 |
| Rust | X | 11 | matching | 100.000% | 0/50000 | 447 |
| C++ | X | 11 | correlated | 100.000% | 0/50000 | 952 |
| Rust | X | 11 | correlated | 100.000% | 0/50000 | 987 |
| C++ | X | 11 | matching+GAP | 100.000% | 0/50000 | 10238 |
| Rust | X | 11 | matching+GAP | 100.000% | 0/50000 | 10121 |
| C++ | X | 11 | correlated+GAP | 100.000% | 0/50000 | 25576 |
| Rust | X | 11 | correlated+GAP | 100.000% | 0/50000 | 26152 |
| C++ | Z | 3 | matching | 99.936% | 32/50000 | 23 |
| Rust | Z | 3 | matching | 99.936% | 32/50000 | 43 |
| C++ | Z | 3 | correlated | 99.894% | 53/50000 | 46 |
| Rust | Z | 3 | correlated | 99.894% | 53/50000 | 66 |
| C++ | Z | 3 | matching+GAP | 99.936% | 32/50000 | 76 |
| Rust | Z | 3 | matching+GAP | 99.936% | 32/50000 | 90 |
| C++ | Z | 3 | correlated+GAP | 99.894% | 53/50000 | 247 |
| Rust | Z | 3 | correlated+GAP | 99.894% | 53/50000 | 261 |
| C++ | Z | 5 | matching | 99.986% | 7/50000 | 67 |
| Rust | Z | 5 | matching | 99.986% | 7/50000 | 88 |
| C++ | Z | 5 | correlated | 99.994% | 3/50000 | 177 |
| Rust | Z | 5 | correlated | 99.994% | 3/50000 | 196 |
| C++ | Z | 5 | matching+GAP | 99.986% | 7/50000 | 1027 |
| Rust | Z | 5 | matching+GAP | 99.986% | 7/50000 | 1033 |
| C++ | Z | 5 | correlated+GAP | 99.994% | 3/50000 | 2978 |
| Rust | Z | 5 | correlated+GAP | 99.994% | 3/50000 | 2996 |
| C++ | Z | 7 | matching | 100.000% | 0/50000 | 137 |
| Rust | Z | 7 | matching | 100.000% | 0/50000 | 165 |
| C++ | Z | 7 | correlated | 100.000% | 0/50000 | 337 |
| Rust | Z | 7 | correlated | 100.000% | 0/50000 | 365 |
| C++ | Z | 7 | matching+GAP | 100.000% | 0/50000 | 3071 |
| Rust | Z | 7 | matching+GAP | 100.000% | 0/50000 | 3061 |
| C++ | Z | 7 | correlated+GAP | 100.000% | 0/50000 | 8558 |
| Rust | Z | 7 | correlated+GAP | 100.000% | 0/50000 | 8534 |
| C++ | Z | 9 | matching | 100.000% | 0/50000 | 244 |
| Rust | Z | 9 | matching | 100.000% | 0/50000 | 286 |
| C++ | Z | 9 | correlated | 100.000% | 0/50000 | 601 |
| Rust | Z | 9 | correlated | 100.000% | 0/50000 | 636 |
| C++ | Z | 9 | matching+GAP | 100.000% | 0/50000 | 5948 |
| Rust | Z | 9 | matching+GAP | 100.000% | 0/50000 | 6004 |
| C++ | Z | 9 | correlated+GAP | 100.000% | 0/50000 | 15691 |
| Rust | Z | 9 | correlated+GAP | 100.000% | 0/50000 | 15689 |
| C++ | Z | 11 | matching | 100.000% | 0/50000 | 405 |
| Rust | Z | 11 | matching | 100.000% | 0/50000 | 456 |
| C++ | Z | 11 | correlated | 100.000% | 0/50000 | 994 |
| Rust | Z | 11 | correlated | 100.000% | 0/50000 | 1034 |
| C++ | Z | 11 | matching+GAP | 100.000% | 0/50000 | 9656 |
| Rust | Z | 11 | matching+GAP | 100.000% | 0/50000 | 9640 |
| C++ | Z | 11 | correlated+GAP | 100.000% | 0/50000 | 24577 |
| Rust | Z | 11 | correlated+GAP | 100.000% | 0/50000 | 24091 |
