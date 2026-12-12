//! Named deterministic RNG streams matching Jianghu hard constraint #2.

use blake3::Hasher;
use serde::{Deserialize, Serialize};

/// Canonical named simulation streams (no global/ambient randomness permitted).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum RngStreamId {
    World = 0,
    Tile = 1,
    Encounter = 2,
    Battle = 3,
    Loot = 4,
    AgentVariation = 5,
    Crime = 6,
}

impl RngStreamId {
    pub const COUNT: usize = 7;

    pub const fn tag(self) -> &'static str {
        match self {
            Self::World => "world",
            Self::Tile => "tile",
            Self::Encounter => "encounter",
            Self::Battle => "battle",
            Self::Loot => "loot",
            Self::AgentVariation => "agent_variation",
            Self::Crime => "crime",
        }
    }
}

/// Deterministic SplitMix64 stream with explicit serializable cursor state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngStream {
    state: u64,
    draws: u64,
}

impl RngStream {
    pub fn from_seed_and_tag(root_seed: u64, tag: &str) -> Self {
        let mut hasher = Hasher::new();
        hasher.update(b"jianghu.rng.v2:");
        hasher.update(&root_seed.to_le_bytes());
        hasher.update(tag.as_bytes());
        let digest = hasher.finalize();
        let bytes = digest.as_bytes();
        let state = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        Self { state, draws: 0 }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.draws = self.draws.wrapping_add(1);
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Inclusive deterministic range `[min, max]`.
    #[inline]
    pub fn range_i32(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        let span = (i64::from(max) - i64::from(min) + 1) as u64;
        let offset = self.next_u64() % span;
        (i64::from(min) + offset as i64) as i32
    }

    /// Returns true with probability `chance_bps / 10_000`.
    #[inline]
    pub fn chance_bps(&mut self, chance_bps: i32) -> bool {
        if chance_bps <= 0 {
            return false;
        }
        if chance_bps >= 10_000 {
            return true;
        }
        (self.next_u64() % 10_000) < (chance_bps as u64)
    }

    #[inline]
    pub const fn state_raw(self) -> (u64, u64) {
        (self.state, self.draws)
    }
}

/// Complete registry of isolated simulation RNG streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RngService {
    root_seed: u64,
    streams: [RngStream; RngStreamId::COUNT],
}

impl RngService {
    pub fn new(root_seed: u64) -> Self {
        let streams = [
            RngStream::from_seed_and_tag(root_seed, RngStreamId::World.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::Tile.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::Encounter.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::Battle.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::Loot.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::AgentVariation.tag()),
            RngStream::from_seed_and_tag(root_seed, RngStreamId::Crime.tag()),
        ];
        Self { root_seed, streams }
    }

    #[inline]
    pub const fn root_seed(&self) -> u64 {
        self.root_seed
    }

    #[inline]
    pub fn stream(&mut self, id: RngStreamId) -> &mut RngStream {
        &mut self.streams[id as usize]
    }

    #[inline]
    pub fn all_states(&self) -> [(u64, u64); RngStreamId::COUNT] {
        self.streams.map(RngStream::state_raw)
    }
}

#[inline]
pub const fn mix_u64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}
