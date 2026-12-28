use bae_bridge_settings::{
    BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage,
    BridgeStorageKind::{self, BeforeReset, Cache, Library, Pinned},
    BridgeStoragePart,
};

use super::StorageUsage;
use crate::theme::AccentChoice;

fn storage(parts: &[(BridgeStorageKind, u64)]) -> BridgeDeviceStorage {
    let cache = parts.iter().find(|(kind, _)| *kind == Cache).map_or(0, |(_, bytes)| *bytes);
    let cache_limit =
        BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb5, bytes: 5_000_000_000 };
    BridgeDeviceStorage {
        total: parts.iter().map(|(_, bytes)| bytes).sum(),
        parts: parts.iter().map(|&(kind, bytes)| BridgeStoragePart { kind, bytes }).collect(),
        cache,
        can_clear_cache: cache > 0,
        cache_limit,
        cache_limits: vec![cache_limit],
        before_reset: parts.iter().find(|(kind, _)| *kind == BeforeReset).map(|(_, bytes)| *bytes),
    }
}

#[test]
fn segments_follow_the_parts() {
    let parts = [
        (Pinned, 6_100_000_000),
        (Cache, 1_800_000_000),
        (Library, 420_000_000),
        (BeforeReset, 960_000_000),
    ];
    let storage = storage(&parts);
    let usage = StorageUsage::new(&storage);
    assert_eq!(usage.total(), 9_280_000_000);
    assert_eq!(usage.segments().map(|part| (part.kind, part.bytes)).collect::<Vec<_>>(), parts);
    let shares: Vec<_> = usage.segments().map(|part| part.share).collect();
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!((shares[0] - 6_100_000_000.0 / 9_280_000_000.0).abs() < 1e-9);
}

#[test]
fn left_out_kinds_get_no_segment() {
    let storage = storage(&[(Cache, 1_800_000_000), (Library, 420_000_000)]);
    assert_eq!(
        StorageUsage::new(&storage).segments().map(|part| part.kind).collect::<Vec<_>>(),
        [Cache, Library]
    );
}

#[test]
fn each_kind_keeps_its_accent() {
    let every_kind = storage(&[(Pinned, 1), (Cache, 1), (Library, 1), (BeforeReset, 1)]);
    assert_eq!(
        StorageUsage::new(&every_kind).segments().map(|part| part.accent()).collect::<Vec<_>>(),
        [AccentChoice::Blue, AccentChoice::Lime, AccentChoice::Orchid, AccentChoice::Mint,]
    );
    let cache_and_library = storage(&[(Cache, 1), (Library, 1)]);
    assert_eq!(
        StorageUsage::new(&cache_and_library)
            .segments()
            .map(|part| part.accent())
            .collect::<Vec<_>>(),
        [AccentChoice::Lime, AccentChoice::Orchid]
    );
}

#[test]
fn empty_total_has_no_share() {
    let storage = storage(&[(Library, 0)]);
    assert_eq!(
        StorageUsage::new(&storage).segments().map(|part| part.share).collect::<Vec<_>>(),
        [0.0]
    );
}
