//! Libraries whose Storage pane shots and tests draw.

use bae_gpui_bae_kit::{
    BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage,
    BridgeStorageKind::{self, BeforeReset, Cache, Library, Pinned},
    BridgeStoragePart,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

const PINNED: (BridgeStorageKind, u64) = (Pinned, 6_100_000_000);
const CACHED: (BridgeStorageKind, u64) = (Cache, 1_800_000_000);
const RECORDS: (BridgeStorageKind, u64) = (Library, 420_000_000);
const OLD: (BridgeStorageKind, u64) = (BeforeReset, 960_000_000);

/// What a computer keeps of `parts`, whose cache holds up to 20 GB.
fn device_storage(parts: &[(BridgeStorageKind, u64)]) -> BridgeDeviceStorage {
    let limits = [
        (BridgeCacheLimitChoice::Gb1, 1),
        (BridgeCacheLimitChoice::Gb5, 5),
        (BridgeCacheLimitChoice::Gb10, 10),
        (BridgeCacheLimitChoice::Gb20, 20),
        (BridgeCacheLimitChoice::Gb50, 50),
    ]
    .map(|(choice, gigabytes)| BridgeCacheLimit { choice, bytes: gigabytes * 1_000_000_000 });
    BridgeDeviceStorage {
        total: parts.iter().map(|(_, bytes)| bytes).sum(),
        parts: parts.iter().map(|&(kind, bytes)| BridgeStoragePart { kind, bytes }).collect(),
        cache: CACHED.1,
        can_clear_cache: true,
        cache_limit: limits[3],
        cache_limits: limits.to_vec(),
        before_reset: parts.iter().find(|(kind, _)| *kind == BeforeReset).map(|&(_, bytes)| bytes),
    }
}

fn library_keeping(parts: &[(BridgeStorageKind, u64)]) -> FakeBridgeHost {
    let library = FakeLibrary::new("library-1");
    library.publish_device_storage(Ok(device_storage(parts)));
    FakeBridgeHost::with_library(library)
}

/// A library whose pins, cache and records this computer keeps.
pub fn measured() -> FakeBridgeHost {
    library_keeping(&[PINNED, CACHED, RECORDS])
}

/// [`measured`] with the data that a reset left behind.
pub fn from_before_reset() -> FakeBridgeHost {
    library_keeping(&[PINNED, CACHED, RECORDS, OLD])
}
