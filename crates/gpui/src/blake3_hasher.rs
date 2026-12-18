pub struct Blake3(blake3::Hasher);

impl Blake3 {
    pub fn new() -> Self {
        Self(blake3::Hasher::new())
    }

    pub fn finalize(&self) -> blake3::Hash {
        self.0.finalize()
    }
}

impl Default for Blake3 {
    fn default() -> Self {
        Self::new()
    }
}

impl std::hash::Hasher for Blake3 {
    fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finish(&self) -> u64 {
        let hash = self.0.finalize();
        let bytes = hash.as_bytes();
        u64::from_le_bytes(bytes[..8].try_into().unwrap())
    }
}
