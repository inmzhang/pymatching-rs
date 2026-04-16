use ndarray::{Array1, Array2, ArrayView1, ArrayView2};

use crate::bit_packing::required_packed_bytes;
use crate::types::{BatchDecodeResult, DecodeOptions, DecodeResult, MatchedDetectors, NoiseSample};
use crate::{Matching, MatchingError, Result};

impl Matching {
    pub fn decode(&self, syndrome: ArrayView1<'_, u8>) -> Result<Array1<u8>> {
        Ok(self
            .decode_with_options(syndrome, DecodeOptions::new())?
            .prediction)
    }

    pub fn decode_with_options(
        &self,
        syndrome: ArrayView1<'_, u8>,
        options: DecodeOptions,
    ) -> Result<DecodeResult> {
        let owned;
        let syndrome = if let Some(slice) = syndrome.as_slice() {
            slice
        } else {
            owned = syndrome.iter().copied().collect::<Vec<_>>();
            &owned
        };

        let raw = self.decode_syndrome_with_options_raw(syndrome, options)?;
        Ok(DecodeResult {
            prediction: Array1::from_vec(raw.prediction),
            weight: raw.has_weight.then_some(raw.weight),
        })
    }

    pub fn decode_batch(&self, shots: ArrayView2<'_, u8>) -> Result<Array2<u8>> {
        Ok(self
            .decode_batch_with_options(shots, DecodeOptions::new())?
            .predictions)
    }

    pub fn decode_batch_with_options(
        &self,
        shots: ArrayView2<'_, u8>,
        options: DecodeOptions,
    ) -> Result<BatchDecodeResult> {
        let num_rows = shots.nrows();
        let num_cols = shots.ncols();
        let owned;
        let shots = if let Some(slice) = shots.as_slice_memory_order() {
            slice
        } else {
            owned = shots.iter().copied().collect::<Vec<_>>();
            &owned
        };

        let raw = self.decode_batch_with_options_raw(shots, num_rows, num_cols, options)?;
        if raw.prediction_rows as usize != num_rows {
            return Err(MatchingError::Upstream(
                "bridge returned an invalid batch prediction row count".to_string(),
            ));
        }
        let predictions =
            array2_from_u8(raw.predictions, raw.prediction_rows, raw.prediction_cols)?;
        let expected_cols = if options.bit_packed_predictions {
            required_packed_bytes(self.num_fault_ids())
        } else {
            self.num_fault_ids()
        };
        if predictions.ncols() != expected_cols {
            return Err(MatchingError::Upstream(
                "bridge returned an invalid batch prediction width".to_string(),
            ));
        }
        if raw.has_weights && raw.weights.len() != num_rows {
            return Err(MatchingError::Upstream(
                "bridge returned an invalid batch weight count".to_string(),
            ));
        }

        let weights = raw.has_weights.then(|| Array1::from_vec(raw.weights));
        Ok(BatchDecodeResult {
            predictions,
            weights,
        })
    }

    pub fn decode_batch_with_weights(
        &self,
        shots: ArrayView2<'_, u8>,
        options: DecodeOptions,
    ) -> Result<(Array2<u8>, Array1<f64>)> {
        let result = self.decode_batch_with_options(shots, options.with_return_weight(true))?;
        let weights = result.weights.ok_or(MatchingError::Upstream(
            "bridge did not return batch weights".to_string(),
        ))?;
        Ok((result.predictions, weights))
    }

    pub fn decode_to_edges_array(&self, syndrome: ArrayView1<'_, u8>) -> Result<Array2<i64>> {
        self.decode_to_edges_array_with_options(syndrome, DecodeOptions::new())
    }

    pub fn decode_to_edges_array_with_options(
        &self,
        syndrome: ArrayView1<'_, u8>,
        options: DecodeOptions,
    ) -> Result<Array2<i64>> {
        let owned;
        let syndrome = if let Some(slice) = syndrome.as_slice() {
            slice
        } else {
            owned = syndrome.iter().copied().collect::<Vec<_>>();
            &owned
        };

        let raw = self.decode_to_edges_array_raw(syndrome, options.enable_correlations)?;
        array2_from_i64(raw.data, raw.rows, raw.cols)
    }

    pub fn decode_to_matched_dets_array(
        &self,
        syndrome: ArrayView1<'_, u8>,
    ) -> Result<Array2<i64>> {
        let owned;
        let syndrome = if let Some(slice) = syndrome.as_slice() {
            slice
        } else {
            owned = syndrome.iter().copied().collect::<Vec<_>>();
            &owned
        };

        let raw = self.decode_to_matched_dets_array_raw(syndrome)?;
        array2_from_i64(raw.data, raw.rows, raw.cols)
    }

    pub fn decode_to_matched_dets_dict(
        &self,
        syndrome: ArrayView1<'_, u8>,
    ) -> Result<MatchedDetectors> {
        let pairs = self.decode_to_matched_dets_array(syndrome)?;
        let mut matched = MatchedDetectors::with_capacity(pairs.nrows() * 2);
        for pair in pairs.outer_iter() {
            let detector = pair[0] as usize;
            let mate = pair[1];
            if mate == -1 {
                matched.insert(detector, None);
            } else if mate >= 0 {
                let mate = mate as usize;
                matched.insert(detector, Some(mate));
                matched.insert(mate, Some(detector));
            } else {
                return Err(MatchingError::Upstream(
                    "bridge returned an invalid matched-detector index".to_string(),
                ));
            }
        }
        Ok(matched)
    }

    pub fn add_noise(&self, seed: Option<u64>) -> Result<Option<NoiseSample>> {
        let raw = self.add_noise_raw(seed)?;
        if !raw.has_noise {
            return Ok(None);
        }

        Ok(Some(NoiseSample {
            errors: Array1::from_vec(raw.errors),
            syndrome: Array1::from_vec(raw.syndrome),
        }))
    }
}

fn array2_from_u8(data: Vec<u8>, rows: u64, cols: u64) -> Result<Array2<u8>> {
    Array2::from_shape_vec((rows as usize, cols as usize), data).map_err(|_| {
        MatchingError::Upstream("bridge returned an invalid u8 matrix shape".to_string())
    })
}

fn array2_from_i64(data: Vec<i64>, rows: u64, cols: u64) -> Result<Array2<i64>> {
    Array2::from_shape_vec((rows as usize, cols as usize), data).map_err(|_| {
        MatchingError::Upstream("bridge returned an invalid i64 matrix shape".to_string())
    })
}
