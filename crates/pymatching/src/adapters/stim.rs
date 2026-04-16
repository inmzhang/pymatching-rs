use std::{fs, path::Path};

use pymatching_cxx::RawMatchingHandle;

use crate::{Matching, MatchingError, Result};

fn stim_error_to_matching_error(error: stim::StimError) -> MatchingError {
    MatchingError::Upstream(error.to_string())
}

fn from_detector_error_model_text(
    detector_error_model_text: &str,
    enable_correlations: bool,
) -> Result<Matching> {
    let raw = RawMatchingHandle::from_detector_error_model_text(
        detector_error_model_text,
        enable_correlations,
    )
    .map_err(|error| MatchingError::Upstream(error.to_string()))?;
    Ok(Matching::from_raw_handle(raw))
}

fn detector_error_model_from_circuit(
    circuit: &stim::Circuit,
) -> std::result::Result<stim::DetectorErrorModel, stim::StimError> {
    circuit.detector_error_model_with_options(true, true, false, 0.0, false, false)
}

impl Matching {
    pub fn from_detector_error_model_with_options(
        detector_error_model: &stim::DetectorErrorModel,
        enable_correlations: bool,
    ) -> Result<Self> {
        from_detector_error_model_text(&detector_error_model.to_string(), enable_correlations)
    }

    pub fn from_stim_circuit_with_options(
        circuit: &stim::Circuit,
        enable_correlations: bool,
    ) -> Result<Self> {
        let detector_error_model =
            detector_error_model_from_circuit(circuit).map_err(stim_error_to_matching_error)?;
        Self::from_detector_error_model_with_options(&detector_error_model, enable_correlations)
    }

    pub fn from_detector_error_model_file(path: impl AsRef<Path>) -> Result<Self> {
        let detector_error_model_text =
            fs::read_to_string(path).map_err(|error| MatchingError::Upstream(error.to_string()))?;
        from_detector_error_model_text(&detector_error_model_text, false)
    }

    pub fn from_stim_circuit_file(path: impl AsRef<Path>) -> Result<Self> {
        let circuit = stim::Circuit::from_file(path).map_err(stim_error_to_matching_error)?;
        Self::from_stim_circuit_with_options(&circuit, false)
    }
}

impl TryFrom<&stim::DetectorErrorModel> for Matching {
    type Error = MatchingError;

    fn try_from(value: &stim::DetectorErrorModel) -> Result<Self> {
        Self::from_detector_error_model_with_options(value, false)
    }
}

impl TryFrom<stim::DetectorErrorModel> for Matching {
    type Error = MatchingError;

    fn try_from(value: stim::DetectorErrorModel) -> Result<Self> {
        Self::try_from(&value)
    }
}

impl TryFrom<&stim::Circuit> for Matching {
    type Error = MatchingError;

    fn try_from(value: &stim::Circuit) -> Result<Self> {
        Self::from_stim_circuit_with_options(value, false)
    }
}

impl TryFrom<stim::Circuit> for Matching {
    type Error = MatchingError;

    fn try_from(value: stim::Circuit) -> Result<Self> {
        Self::try_from(&value)
    }
}
