use std::env;
use std::hint::black_box;
use std::time::Instant;

use ndarray::ArrayView1;
use pymatching::{DecodeOptions, Matching};
use pymatching_cxx::{DecodeConfig as RawDecodeConfig, RawMatchingHandle};

const DISTANCES: &[usize] = &[3, 5, 7, 9, 11];
const BASE_SEED: u64 = 20_260_718;
const PHYSICAL_ERROR_RATE: f64 = 1e-3;

#[derive(Clone, Copy)]
enum Mode {
    Matching,
    Correlated,
    MatchingGap,
    CorrelatedGap,
}

impl Mode {
    const ALL: [Self; 4] = [
        Self::Matching,
        Self::Correlated,
        Self::MatchingGap,
        Self::CorrelatedGap,
    ];

    fn correlations(self) -> bool {
        matches!(self, Self::Correlated | Self::CorrelatedGap)
    }

    fn gap(self) -> bool {
        matches!(self, Self::MatchingGap | Self::CorrelatedGap)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Matching => "matching",
            Self::Correlated => "correlated",
            Self::MatchingGap => "matching+GAP",
            Self::CorrelatedGap => "correlated+GAP",
        }
    }
}

struct ResultRow {
    api: &'static str,
    basis: &'static str,
    distance: usize,
    mode: &'static str,
    accuracy: f64,
    errors: usize,
    accuracy_shots: usize,
    ns_per_round: f64,
}

fn env_usize(name: &str, default: usize) -> usize {
    env::var(name)
        .ok()
        .map(|value| value.parse().unwrap_or_else(|_| panic!("invalid {name}")))
        .unwrap_or(default)
}

fn decode_rust(
    matching: &Matching,
    mode: Mode,
    shots: &[u8],
    num_rows: usize,
    num_cols: usize,
) -> Vec<u8> {
    let mut predictions = Vec::with_capacity(num_rows * matching.num_fault_ids());
    let correlated = DecodeOptions::new().with_enable_correlations(true);
    for row in 0..num_rows {
        let start = row * num_cols;
        let syndrome = ArrayView1::from(&shots[start..start + num_cols]);
        if mode.gap() {
            predictions.extend(matching.decode_gap(syndrome).unwrap().prediction);
        } else if mode.correlations() {
            predictions.extend(
                matching
                    .decode_with_options(syndrome, correlated)
                    .unwrap()
                    .prediction,
            );
        } else {
            predictions.extend(matching.decode(syndrome).unwrap());
        }
    }
    predictions
}

fn decode_cpp(
    matching: &RawMatchingHandle,
    mode: Mode,
    shots: &[u8],
    num_rows: usize,
    num_cols: usize,
) -> Vec<u8> {
    if mode.gap() {
        let result = matching
            .decode_gap_batch(shots, num_rows, num_cols)
            .unwrap();
        assert_eq!(result.rows as usize, num_rows);
        result.predictions
    } else {
        let result = matching
            .decode_batch(
                shots,
                num_rows,
                num_cols,
                RawDecodeConfig {
                    return_weight: false,
                    bit_packed_shots: false,
                    bit_packed_predictions: false,
                    enable_correlations: mode.correlations(),
                },
            )
            .unwrap();
        assert_eq!(result.prediction_rows as usize, num_rows);
        result.predictions
    }
}

fn timed<F>(mut decode: F) -> u128
where
    F: FnMut() -> Vec<u8>,
{
    let start = Instant::now();
    black_box(decode());
    start.elapsed().as_nanos()
}

fn timed_iterations<F>(decode: &mut F, iterations: usize) -> u128
where
    F: FnMut() -> Vec<u8>,
{
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(decode());
    }
    start.elapsed().as_nanos()
}

fn iterations_for_target(probe_ns: u128, target_ns: u128) -> usize {
    target_ns.div_ceil(probe_ns.max(1)).clamp(1, 10_000) as usize
}

fn median_ns_per_shot<F, G>(
    mut cpp: F,
    mut rust: G,
    shots: usize,
    repeats: usize,
    target_ns: u128,
) -> (f64, f64)
where
    F: FnMut() -> Vec<u8>,
    G: FnMut() -> Vec<u8>,
{
    let cpp_iterations = iterations_for_target(timed(&mut cpp), target_ns);
    let rust_iterations = iterations_for_target(timed(&mut rust), target_ns);
    let mut cpp_times = Vec::with_capacity(repeats);
    let mut rust_times = Vec::with_capacity(repeats);
    for repeat in 0..repeats {
        if repeat % 2 == 0 {
            cpp_times.push(
                timed_iterations(&mut cpp, cpp_iterations) as f64 / (shots * cpp_iterations) as f64,
            );
            rust_times.push(
                timed_iterations(&mut rust, rust_iterations) as f64
                    / (shots * rust_iterations) as f64,
            );
        } else {
            rust_times.push(
                timed_iterations(&mut rust, rust_iterations) as f64
                    / (shots * rust_iterations) as f64,
            );
            cpp_times.push(
                timed_iterations(&mut cpp, cpp_iterations) as f64 / (shots * cpp_iterations) as f64,
            );
        }
    }
    cpp_times.sort_by(f64::total_cmp);
    rust_times.sort_by(f64::total_cmp);
    let middle = repeats / 2;
    (cpp_times[middle], rust_times[middle])
}

fn error_count(predictions: &[u8], observables: &[u8]) -> usize {
    assert_eq!(predictions.len(), observables.len());
    predictions
        .iter()
        .zip(observables)
        .filter(|(prediction, actual)| prediction != actual)
        .count()
}

fn main() {
    let accuracy_shots = env_usize("PMRS_ACCURACY_SHOTS", 50_000);
    let timing_shots = env_usize("PMRS_TIMING_SHOTS", 512).min(accuracy_shots);
    let repeats = env_usize("PMRS_TIMING_REPEATS", 5);
    let timing_target_ns = env_usize("PMRS_TIMING_TARGET_MS", 100) as u128 * 1_000_000;
    assert!(accuracy_shots > 0 && timing_shots > 0);
    assert!(repeats > 0 && repeats % 2 == 1);

    let mut rows = Vec::with_capacity(DISTANCES.len() * 2 * Mode::ALL.len() * 2);
    for (basis, task, seed_offset) in [
        ("X", "surface_code:rotated_memory_x", 0),
        ("Z", "surface_code:rotated_memory_z", 10_000),
    ] {
        for &distance in DISTANCES {
            eprintln!("sampling basis={basis} d={distance}");
            let circuit = stim::Circuit::generated_with_noise(
                task,
                distance,
                distance,
                PHYSICAL_ERROR_RATE,
                PHYSICAL_ERROR_RATE,
                PHYSICAL_ERROR_RATE,
                PHYSICAL_ERROR_RATE,
            )
            .unwrap();
            let dem = circuit
                .detector_error_model_with_options(true, true, false, 0.0, false, false)
                .unwrap();
            let mut sampler =
                dem.compile_sampler_with_seed(BASE_SEED + seed_offset + distance as u64);
            let (detectors, observables, _) = sampler.sample(accuracy_shots as u64);
            assert_eq!(observables.ncols(), 1);
            let detector_data = detectors
                .iter()
                .map(|bit| u8::from(*bit))
                .collect::<Vec<_>>();
            let observable_data = observables
                .iter()
                .map(|bit| u8::from(*bit))
                .collect::<Vec<_>>();
            let num_detectors = detectors.ncols();
            let timing_len = timing_shots * num_detectors;
            let timing_data = &detector_data[..timing_len];
            let dem_text = dem.to_string();
            let cpp_decoders = [
                RawMatchingHandle::from_detector_error_model_text(&dem_text, false).unwrap(),
                RawMatchingHandle::from_detector_error_model_text(&dem_text, true).unwrap(),
            ];
            let rust_decoders = [
                Matching::from_detector_error_model_with_options(&dem, false).unwrap(),
                Matching::from_detector_error_model_with_options(&dem, true).unwrap(),
            ];
            let mut hard_predictions: [Option<Vec<u8>>; 2] = [None, None];

            for mode in Mode::ALL {
                eprintln!("  {}", mode.name());
                let decoder = mode.correlations() as usize;
                let cpp = &cpp_decoders[decoder];
                let rust = &rust_decoders[decoder];

                let cpp_predictions =
                    decode_cpp(cpp, mode, &detector_data, accuracy_shots, num_detectors);
                let rust_predictions =
                    decode_rust(rust, mode, &detector_data, accuracy_shots, num_detectors);
                assert_eq!(cpp_predictions, rust_predictions);
                let errors = error_count(&cpp_predictions, &observable_data);
                let accuracy = 1.0 - errors as f64 / accuracy_shots as f64;
                let hard = &mut hard_predictions[decoder];
                if mode.gap() {
                    assert_eq!(cpp_predictions.as_slice(), hard.as_deref().unwrap());
                } else {
                    *hard = Some(cpp_predictions);
                }

                let (cpp_ns, rust_ns) = median_ns_per_shot(
                    || decode_cpp(cpp, mode, timing_data, timing_shots, num_detectors),
                    || decode_rust(rust, mode, timing_data, timing_shots, num_detectors),
                    timing_shots,
                    repeats,
                    timing_target_ns,
                );
                rows.push(ResultRow {
                    api: "C++",
                    basis,
                    distance,
                    mode: mode.name(),
                    accuracy,
                    errors,
                    accuracy_shots,
                    ns_per_round: cpp_ns / distance as f64,
                });
                rows.push(ResultRow {
                    api: "Rust",
                    basis,
                    distance,
                    mode: mode.name(),
                    accuracy,
                    errors,
                    accuracy_shots,
                    ns_per_round: rust_ns / distance as f64,
                });
            }
        }
    }

    println!("| API | Basis | d | Decoder | Accuracy | Errors | ns/round |");
    println!("|---|---:|---:|---|---:|---:|---:|");
    for row in rows {
        println!(
            "| {} | {} | {} | {} | {:.3}% | {}/{} | {:.0} |",
            row.api,
            row.basis,
            row.distance,
            row.mode,
            row.accuracy * 100.0,
            row.errors,
            row.accuracy_shots,
            row.ns_per_round,
        );
    }
}
