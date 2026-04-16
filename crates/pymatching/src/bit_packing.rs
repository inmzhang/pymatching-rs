#[must_use]
pub fn required_packed_bytes(bit_count: usize) -> usize {
    bit_count.div_ceil(8)
}

#[must_use]
pub fn pack_bits_le(bits: &[u8]) -> Vec<u8> {
    let mut packed = vec![0; required_packed_bytes(bits.len())];
    for (index, &bit) in bits.iter().enumerate() {
        if bit & 1 == 1 {
            packed[index / 8] |= 1 << (index % 8);
        }
    }
    packed
}

#[must_use]
pub fn unpack_bits_le(bytes: &[u8], bit_count: usize) -> Vec<u8> {
    let mut unpacked = vec![0; bit_count];
    for index in 0..bit_count {
        unpacked[index] = (bytes[index / 8] >> (index % 8)) & 1;
    }
    unpacked
}
