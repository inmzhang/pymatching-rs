#include "pymatching-cxx/include/pymatching_rs_bridge.h"

#include <memory>
#include <sstream>

#include "pymatching/sparse_blossom/ints.h"

namespace pymatching_rs {

rust::String SmokeProbe::describe() const {
  std::ostringstream description;
  description << "pymatching-cxx bridge smoke";
  description << " (pm::weight_int=" << sizeof(pm::weight_int) * 8 << "-bit)";
  return rust::String(description.str());
}

std::uint64_t SmokeProbe::weighted_checksum(rust::Slice<const std::uint32_t> values) const {
  std::uint64_t checksum = 0;
  for (std::size_t index = 0; index < values.size(); ++index) {
    checksum += static_cast<std::uint64_t>(index + 1) * values[index];
  }
  return checksum;
}

std::unique_ptr<SmokeProbe> new_smoke_probe() {
  return std::make_unique<SmokeProbe>();
}

}  // namespace pymatching_rs
