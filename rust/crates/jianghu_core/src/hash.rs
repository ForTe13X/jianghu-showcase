//! Canonical deterministic simulation state digest powered by BLAKE3.

use blake3::Hasher;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct StateHash(pub [u8; 32]);

impl StateHash {
    pub fn short_hex(self) -> String {
        let mut s = String::with_capacity(16);
        for byte in &self.0[..8] {
            s.push_str(&format!("{byte:02x}"));
        }
        s
    }

    pub fn builder() -> StateHasher {
        StateHasher(Hasher::new())
    }
}

impl fmt::Display for StateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for StateHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StateHash({})", self.short_hex())
    }
}

pub struct StateHasher(Hasher);

impl StateHasher {
    #[inline]
    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.0.update(&[v]);
        self
    }

    #[inline]
    pub fn i16(&mut self, v: i16) -> &mut Self {
        self.0.update(&v.to_le_bytes());
        self
    }

    #[inline]
    pub fn i32(&mut self, v: i32) -> &mut Self {
        self.0.update(&v.to_le_bytes());
        self
    }

    #[inline]
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.0.update(&v.to_le_bytes());
        self
    }

    #[inline]
    pub fn u64(&mut self, v: u64) -> &mut Self {
        self.0.update(&v.to_le_bytes());
        self
    }

    #[inline]
    pub fn bytes(&mut self, b: &[u8]) -> &mut Self {
        self.0.update(b);
        self
    }

    #[inline]
    pub fn finish(self) -> StateHash {
        StateHash(*self.0.finalize().as_bytes())
    }
}
