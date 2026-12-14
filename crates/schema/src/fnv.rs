//! The 64-bit FNV-1a hash reflow2 makes an id with (`nodes::fnv1a`): a finding's id, the id of the change event an
//! acceptance makes for itself, and a drift event's id are each a prefix and this hash of what the record is about,
//! so the same thing found twice is one record.
//!
//! It sits in `schema` beside the value of a property, and `graph` hands it on the same way, so a module that may
//! use `graph` and not `schema` still reaches it (decided 2026-12-14). Before that `checks` and `kinds` each held a
//! copy. `host` keeps its own for the id of a new design: it may use neither `schema` nor `graph`.

/// The 64-bit FNV-1a hash of `input`'s bytes.
pub fn fnv1a(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_64_bit_fnv_1a() {
        // The published test values of FNV-1a 64.
        assert_eq!(fnv1a(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a("foobar"), 0x8594_4171_f739_67e8);
    }
}
