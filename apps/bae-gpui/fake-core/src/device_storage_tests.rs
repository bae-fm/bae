use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::LibrarySessionHandle;

use crate::fake_core_contract::{change, host, open};

fn device_storage() -> BridgeDeviceStorage {
    let first = BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb1, bytes: 1_000_000_000 };
    let second = BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb5, bytes: 5_000_000_000 };
    BridgeDeviceStorage {
        total: 30,
        parts: vec![
            BridgeStoragePart { kind: BridgeStorageKind::Cache, bytes: 20 },
            BridgeStoragePart { kind: BridgeStorageKind::BeforeReset, bytes: 10 },
        ],
        cache: 20,
        can_clear_cache: true,
        cache_limit: first,
        cache_limits: vec![first, second],
        before_reset: Some(10),
    }
}

#[test]
fn clear_cache() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.device_storage.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "clear_cache",
        settings.device_storage.subscribe_device_storage(),
        || settings.device_storage.clear_cache(),
        |storage, ()| {
            assert_eq!(storage.total, 10);
            assert!(!storage.can_clear_cache);
        },
    );
}

#[test]
fn set_cache_limit() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.device_storage.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "set_cache_limit",
        settings.device_storage.subscribe_device_storage(),
        || settings.device_storage.set_cache_limit(BridgeCacheLimitChoice::Gb5),
        |storage, ()| assert_eq!(storage.cache_limit.choice, BridgeCacheLimitChoice::Gb5),
    );
}

#[test]
fn delete_data_from_before_reset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.device_storage.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "delete_data_from_before_reset",
        settings.device_storage.subscribe_device_storage(),
        || settings.device_storage.delete_data_from_before_reset(),
        |storage, ()| {
            assert_eq!(storage.total, 20);
            assert!(storage.before_reset.is_none());
        },
    );
}
