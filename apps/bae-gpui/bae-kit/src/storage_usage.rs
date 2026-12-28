use bae_bridge_settings::{BridgeDeviceStorage, BridgeStorageKind};

use crate::theme::AccentChoice;

pub struct StorageUsage<'a>(&'a BridgeDeviceStorage);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StorageSegment {
    pub kind: BridgeStorageKind,
    pub bytes: u64,
    pub share: f64,
}

impl StorageSegment {
    pub fn accent(&self) -> AccentChoice {
        match self.kind {
            BridgeStorageKind::Pinned => AccentChoice::Blue,
            BridgeStorageKind::Cache => AccentChoice::Lime,
            BridgeStorageKind::Library => AccentChoice::Orchid,
            BridgeStorageKind::BeforeReset => AccentChoice::Mint,
        }
    }
}

impl<'a> StorageUsage<'a> {
    pub fn new(storage: &'a BridgeDeviceStorage) -> Self {
        Self(storage)
    }

    pub fn total(&self) -> u64 {
        self.0.total
    }

    pub fn segments(&self) -> impl Iterator<Item = StorageSegment> + '_ {
        self.0.parts.iter().map(|part| StorageSegment {
            kind: part.kind,
            bytes: part.bytes,
            share: if self.total() == 0 { 0.0 } else { part.bytes as f64 / self.total() as f64 },
        })
    }
}

#[cfg(test)]
#[path = "storage_usage_tests.rs"]
mod tests;
