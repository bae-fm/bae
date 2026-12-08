use super::*;

/// Change this device's settings in its closed copy of `store`: more
/// uploads at once, album loudness and a renamed save preset, none of them
/// a new library's.
async fn change_settings(builder: coven::CovenBuilder, store: coven::StoreId) {
    let handle = configure_store(builder, crate::SCHEMA).open(store, |_| ()).await.unwrap();
    let database = bae_store::test_devices::store_under(
        handle.clone(),
        std::sync::Arc::new(coven::SystemClock),
    );
    bae_preferences::PreferencesRow::new(database.clone())
        .edit(|preferences| {
            preferences.max_concurrent_uploads = std::num::NonZeroU32::new(5).unwrap();
            preferences.replay_gain_mode = bae_preferences::ReplayGainMode::Album;
            Ok(())
        })
        .await
        .unwrap();
    bae_preferences::PreferencesRow::new(database.clone())
        .edit_save_settings(|saving| {
            saving.presets[0].name = "Archive".into();
            Ok(())
        })
        .await
        .unwrap();
    handle.close().await.unwrap();
}

/// The settings `handle`'s copy holds.
async fn settings(
    handle: &coven::CovenHandle,
) -> (bae_preferences::Preferences, bae_preferences::SaveSettings) {
    let database = bae_store::test_devices::store_under(
        handle.clone(),
        std::sync::Arc::new(coven::SystemClock),
    );
    (
        bae_preferences::preferences(&database).await.unwrap(),
        bae_preferences::save_settings(&database).await.unwrap(),
    )
}

/// Restoring over this device's copy starts it at a new library's settings,
/// as a reset does: nothing carries the replaced copy's preferences or save
/// presets. The load runs under the transfer limits a library starts at. The
/// restore loads the store from storage, which needs a deeper stack than a
/// test thread's.
#[test]
fn a_restore_over_this_devices_copy_starts_at_a_new_librarys_settings() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let replaced = keys_replaced_elsewhere(&installation, &storage).await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        change_settings(builder(), replaced.store).await;
        let (_sender, cancel) = watch::channel(false);

        let restored = restore_replacing_device(
            builder(),
            replaced.store,
            &replaced.current_code,
            Some(owner_key()),
            "Laptop",
            |_| {},
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        assert_ne!(restored.device_id(), replaced.device);
        assert_eq!(restored.transfer_limits(), bae_app_dir::default_transfer_limits());
        assert_eq!(
            settings(&restored).await,
            (bae_preferences::Preferences::default(), bae_preferences::SaveSettings::default())
        );
        restored.close().await.unwrap();
    });
}

/// Resetting this device's copy starts it at a new library's settings: a
/// reset is the clean slate, and a bad setting may be part of what it
/// clears. The reset loads the store from storage, which needs a deeper
/// stack than a test thread's.
///
/// The time is three stores: the library's creation, its opening to change a
/// setting, and the reset's own loading of the store from storage.
#[test]
fn a_reset_starts_at_a_new_librarys_settings() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (store, _, _) = connected_library(&installation, &storage, "Household").await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        change_settings(builder(), store).await;

        let reset = reset_device(
            builder(),
            store,
            "Replacement",
            |_| {},
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        assert_eq!(
            settings(&reset).await,
            (bae_preferences::Preferences::default(), bae_preferences::SaveSettings::default())
        );
        reset.close().await.unwrap();
    });
}
