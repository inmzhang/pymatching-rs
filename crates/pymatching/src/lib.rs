//! Safe Rust bindings for the vendored PyMatching decoder.
//!
//! The crate exposes the current Rust surface of the workspace's
//! `pymatching-cxx` bridge, with explicit support types for graph construction,
//! decoding options, and optional ecosystem adapters.
//!
//! # Quick start
//!
//! ```
//! use ndarray::array;
//! use pymatching::{CheckMatrixOptions, Matching};
//!
//! let check_matrix = array![[1_u8, 1, 0], [0, 1, 1]];
//! let matching = Matching::from_check_matrix(
//!     check_matrix.view(),
//!     CheckMatrixOptions::new(),
//! )?;
//!
//! let prediction = matching.decode(array![1_u8, 0].view())?;
//! assert_eq!(prediction.len(), 3);
//! # Ok::<(), pymatching::MatchingError>(())
//! ```
//!
//! # Building graphs directly
//!
//! ```
//! use pymatching::{EdgeData, Matching};
//!
//! let mut matching = Matching::default();
//! matching.add_edge(0, 1, EdgeData::new(vec![0]).with_weight(2.0))?;
//! matching.add_boundary_edge(1, EdgeData::new(vec![1]))?;
//!
//! assert!(matching.has_edge(0, 1));
//! assert!(matching.has_boundary_edge(1));
//! assert_eq!(matching.num_edges(), 2);
//! # Ok::<(), pymatching::MatchingError>(())
//! ```

pub mod bit_packing;

mod adapters;
mod check_matrix;
mod decode;
mod error;
mod export;
mod matching;
mod types;

pub use error::{MatchingError, Result};
pub use matching::Matching;
pub use types::{
    BatchDecodeResult, CheckMatrixOptions, DecodeOptions, DecodeResult, EdgeData, EdgeRecord,
    MatchedDetectors, MergeStrategy, NoiseSample,
};

#[must_use]
pub fn upstream_commit() -> &'static str {
    pymatching_cxx::pinned_pymatching_commit()
}
