//! Shared entity handle, faction, and elemental affinity types.

use serde::{Deserialize, Serialize};

/// Generational 32-bit handle: lower 24 bits = slot index (up to 16.7M agents), upper 8 bits = gen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(u32);

impl EntityId {
    pub const INDEX_MASK: u32 = 0x00FF_FFFF;

    #[inline]
    pub const fn new(index: u32, generation: u8) -> Self {
        Self((index & Self::INDEX_MASK) | ((generation as u32) << 24))
    }

    #[inline]
    pub const fn index(self) -> usize {
        (self.0 & Self::INDEX_MASK) as usize
    }

    #[inline]
    pub const fn generation(self) -> u8 {
        (self.0 >> 24) as u8
    }

    #[inline]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Faction {
    Player = 0,
    #[default]
    Civilian = 1,
    Merchant = 2,
    Scholar = 3,
    BlackwindBandit = 4,
    SixDoorsConstable = 5,
    WildlingDeer = 6,
    WildlingWolf = 7,
    WildlingBoar = 8,
    Monk = 9,
    WildlingTiger = 10,
    WildlingCrane = 11,
}

impl Faction {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Player,
            2 => Self::Merchant,
            3 => Self::Scholar,
            4 => Self::BlackwindBandit,
            5 => Self::SixDoorsConstable,
            6 => Self::WildlingDeer,
            7 => Self::WildlingWolf,
            8 => Self::WildlingBoar,
            9 => Self::Monk,
            10 => Self::WildlingTiger,
            11 => Self::WildlingCrane,
            _ => Self::Civilian,
        }
    }

    #[inline]
    pub const fn is_wildling(self) -> bool {
        matches!(
            self,
            Self::WildlingDeer
                | Self::WildlingWolf
                | Self::WildlingBoar
                | Self::WildlingTiger
                | Self::WildlingCrane
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Element {
    Wind = 0,
    Steel = 1,
    Fire = 2,
    Frost = 3,
    Thunder = 4,
    Meridian = 5,
    Iron = 6,
    Qi = 7,
}
