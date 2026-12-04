use std::hash::Hasher;

/// The 64-bit FNV-1a hash used for descriptor IDs and metric vector labels.
pub(crate) struct LabelHasher(u64);

impl Default for LabelHasher {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for LabelHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        const FNV_PRIME: u64 = 0x100_0000_01b3;
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
        }
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fnv::FnvHasher;

    #[test]
    fn preserves_incremental_label_hashes() {
        let mut current = LabelHasher::default();
        let mut previous = FnvHasher::default();
        assert_eq!(current.finish(), previous.finish());
        for segment in ["requests_total", "", "tenant", "北"] {
            current.write(segment.as_bytes());
            previous.write(segment.as_bytes());
            assert_eq!(current.finish(), previous.finish());
            current.write_u8(0xff);
            previous.write_u8(0xff);
            assert_eq!(current.finish(), previous.finish());
        }
    }
}
