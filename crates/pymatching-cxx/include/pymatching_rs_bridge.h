#pragma once

#include "rust/cxx.h"

#include <cstdint>
#include <memory>
#include <set>

#ifndef CXXBRIDGE1_STRUCT_EdgeInput
#define CXXBRIDGE1_STRUCT_EdgeInput
struct EdgeInput final {
  rust::Vec<std::uint64_t> fault_ids;
  double weight = 0;
  double error_probability = 0;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_DecodeConfig
#define CXXBRIDGE1_STRUCT_DecodeConfig
struct DecodeConfig final {
  bool return_weight = false;
  bool bit_packed_shots = false;
  bool bit_packed_predictions = false;
  bool enable_correlations = false;
};
#endif

#ifndef CXXBRIDGE1_ENUM_MergeStrategy
#define CXXBRIDGE1_ENUM_MergeStrategy
enum class MergeStrategy : ::std::uint8_t {
  Disallow = 0,
  Independent = 1,
  SmallestWeight = 2,
  KeepOriginal = 3,
  Replace = 4,
};
#endif

#ifndef CXXBRIDGE1_STRUCT_EdgeRecord
#define CXXBRIDGE1_STRUCT_EdgeRecord
struct EdgeRecord final {
  std::uint64_t node1 = 0;
  std::uint64_t node2 = 0;
  rust::Vec<std::uint64_t> fault_ids;
  double weight = 0;
  double error_probability = 0;
  bool is_boundary = false;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_DecodeResult
#define CXXBRIDGE1_STRUCT_DecodeResult
struct DecodeResult final {
  rust::Vec<std::uint8_t> prediction;
  double weight = 0;
  bool has_weight = false;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_GapDecodeResult
#define CXXBRIDGE1_STRUCT_GapDecodeResult
struct GapDecodeResult final {
  rust::Vec<std::uint8_t> prediction;
  rust::Vec<double> gaps;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_GapBatchDecodeResult
#define CXXBRIDGE1_STRUCT_GapBatchDecodeResult
struct GapBatchDecodeResult final {
  rust::Vec<std::uint8_t> predictions;
  rust::Vec<double> gaps;
  std::uint64_t rows = 0;
  std::uint64_t cols = 0;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_BatchDecodeResult
#define CXXBRIDGE1_STRUCT_BatchDecodeResult
struct BatchDecodeResult final {
  rust::Vec<std::uint8_t> predictions;
  std::uint64_t prediction_rows = 0;
  std::uint64_t prediction_cols = 0;
  rust::Vec<double> weights;
  bool has_weights = false;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_Int64Matrix
#define CXXBRIDGE1_STRUCT_Int64Matrix
struct Int64Matrix final {
  rust::Vec<std::int64_t> data;
  std::uint64_t rows = 0;
  std::uint64_t cols = 0;
};
#endif

#ifndef CXXBRIDGE1_STRUCT_NoiseResult
#define CXXBRIDGE1_STRUCT_NoiseResult
struct NoiseResult final {
  rust::Vec<std::uint8_t> errors;
  rust::Vec<std::uint8_t> syndrome;
  bool has_noise = false;
};
#endif

namespace pymatching_rs {

class SmokeProbe final {
 public:
  SmokeProbe() = default;

  rust::String describe() const;
  std::uint64_t weighted_checksum(rust::Slice<const std::uint32_t> values) const;
};

std::unique_ptr<SmokeProbe> new_smoke_probe();
void set_global_rng_seed_for_tests(std::uint64_t seed);
void hold_noise_rng_lock_for_tests(std::uint64_t duration_ms);
bool is_noise_rng_lock_held_for_tests();

class MatchingHandle final {
 public:
  MatchingHandle();
  ~MatchingHandle();

 private:
  struct Impl;
  std::unique_ptr<Impl> impl_;

  friend void matching_add_edge_with_merge_strategy(
      MatchingHandle& matching,
      std::uint64_t node1,
      std::uint64_t node2,
      const ::EdgeInput& edge,
      ::MergeStrategy merge_strategy);
  friend void matching_add_boundary_edge_with_merge_strategy(
      MatchingHandle& matching,
      std::uint64_t node,
      const ::EdgeInput& edge,
      ::MergeStrategy merge_strategy);
  friend void matching_set_boundary_nodes(MatchingHandle& matching, rust::Slice<const std::uint64_t> nodes);
  friend void matching_ensure_num_fault_ids(MatchingHandle& matching, std::uint64_t min_num_fault_ids);
  friend bool matching_has_edge(const MatchingHandle& matching, std::uint64_t node1, std::uint64_t node2);
  friend bool matching_has_boundary_edge(const MatchingHandle& matching, std::uint64_t node);
  friend std::uint64_t matching_num_nodes(const MatchingHandle& matching);
  friend std::uint64_t matching_num_edges(const MatchingHandle& matching);
  friend std::uint64_t matching_num_fault_ids(const MatchingHandle& matching);
  friend std::uint64_t matching_num_detectors(const MatchingHandle& matching);
  friend rust::Vec<std::uint64_t> matching_boundary_nodes(const MatchingHandle& matching);
  friend rust::Vec<::EdgeRecord> matching_edges(const MatchingHandle& matching);
  friend ::EdgeRecord matching_edge_data(const MatchingHandle& matching, std::uint64_t node1, std::uint64_t node2);
  friend ::EdgeRecord matching_boundary_edge_data(const MatchingHandle& matching, std::uint64_t node);
  friend rust::Vec<std::uint8_t> matching_decode(MatchingHandle const& matching, rust::Slice<const std::uint8_t> syndrome);
  friend ::DecodeResult matching_decode_with_config(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> syndrome,
      const ::DecodeConfig& config);
  friend ::GapDecodeResult matching_decode_gap(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> syndrome);
  friend ::GapBatchDecodeResult matching_decode_gap_batch(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> shots,
      std::uint64_t num_rows,
      std::uint64_t num_cols);
  friend ::BatchDecodeResult matching_decode_batch(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> shots,
      std::uint64_t num_rows,
      std::uint64_t num_cols,
      const ::DecodeConfig& config);
  friend ::Int64Matrix matching_decode_to_edges_array(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> syndrome,
      bool enable_correlations);
  friend ::Int64Matrix matching_decode_to_matched_dets_array(
      const MatchingHandle& matching,
      rust::Slice<const std::uint8_t> syndrome);
  friend ::NoiseResult matching_add_noise(const MatchingHandle& matching);
  friend ::NoiseResult matching_add_noise_with_seed(const MatchingHandle& matching, std::uint64_t seed);
  friend std::unique_ptr<MatchingHandle> new_matching_handle_with_num_nodes(std::uint64_t num_nodes);
  friend std::unique_ptr<MatchingHandle> matching_from_detector_error_model_text(
      rust::Str dem_text,
      bool enable_correlations);
};

std::unique_ptr<MatchingHandle> new_matching_handle();
std::unique_ptr<MatchingHandle> new_matching_handle_with_num_nodes(std::uint64_t num_nodes);
std::unique_ptr<MatchingHandle> matching_from_detector_error_model_text(
    rust::Str dem_text,
    bool enable_correlations);
void matching_add_edge_with_merge_strategy(
    MatchingHandle& matching,
    std::uint64_t node1,
    std::uint64_t node2,
    const ::EdgeInput& edge,
    ::MergeStrategy merge_strategy);
void matching_add_boundary_edge_with_merge_strategy(
    MatchingHandle& matching,
    std::uint64_t node,
    const ::EdgeInput& edge,
    ::MergeStrategy merge_strategy);
void matching_set_boundary_nodes(MatchingHandle& matching, rust::Slice<const std::uint64_t> nodes);
void matching_ensure_num_fault_ids(MatchingHandle& matching, std::uint64_t min_num_fault_ids);
bool matching_has_edge(const MatchingHandle& matching, std::uint64_t node1, std::uint64_t node2);
bool matching_has_boundary_edge(const MatchingHandle& matching, std::uint64_t node);
std::uint64_t matching_num_nodes(const MatchingHandle& matching);
std::uint64_t matching_num_edges(const MatchingHandle& matching);
std::uint64_t matching_num_fault_ids(const MatchingHandle& matching);
std::uint64_t matching_num_detectors(const MatchingHandle& matching);
rust::Vec<std::uint64_t> matching_boundary_nodes(const MatchingHandle& matching);
rust::Vec<::EdgeRecord> matching_edges(const MatchingHandle& matching);
::EdgeRecord matching_edge_data(const MatchingHandle& matching, std::uint64_t node1, std::uint64_t node2);
::EdgeRecord matching_boundary_edge_data(const MatchingHandle& matching, std::uint64_t node);
rust::Vec<std::uint8_t> matching_decode(MatchingHandle const& matching, rust::Slice<const std::uint8_t> syndrome);
::DecodeResult matching_decode_with_config(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> syndrome,
    const ::DecodeConfig& config);
::GapDecodeResult matching_decode_gap(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> syndrome);
::GapBatchDecodeResult matching_decode_gap_batch(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> shots,
    std::uint64_t num_rows,
    std::uint64_t num_cols);
::BatchDecodeResult matching_decode_batch(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> shots,
    std::uint64_t num_rows,
    std::uint64_t num_cols,
    const ::DecodeConfig& config);
::Int64Matrix matching_decode_to_edges_array(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> syndrome,
    bool enable_correlations);
::Int64Matrix matching_decode_to_matched_dets_array(
    const MatchingHandle& matching,
    rust::Slice<const std::uint8_t> syndrome);
::NoiseResult matching_add_noise(const MatchingHandle& matching);
::NoiseResult matching_add_noise_with_seed(const MatchingHandle& matching, std::uint64_t seed);

}  // namespace pymatching_rs
