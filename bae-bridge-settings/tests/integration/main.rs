//! bae-bridge-settings' integration tests, one module per area, built as one
//! test binary: the settings' services over an open library.

mod test_avatars;
mod test_discogs_switch;

/// The settings' services over `library`, opened through the desktop's root on
/// `runtime`, with playback on a device that plays nothing and no stored queue
/// restored, with the open library, which closes it.
pub(crate) fn start_services(
    runtime: &tokio::runtime::Runtime,
    library: &bae_app_base::test_libraries::TestLibrary,
) -> (bae_app_base::OpenLibrary, bae_bridge_settings::SettingsServices) {
    let open = runtime
        .block_on(bae_app_base::test_libraries::start_services(library))
        .expect("the test library's services start");
    let desktop = bae_app_desktop::DesktopLibrary::start(
        open.clone(),
        runtime,
        bae_diagnostics::Diagnostics::noop(),
    )
    .expect("the desktop's servers start");
    (open, bae_bridge_settings::SettingsServices::new(&desktop))
}
