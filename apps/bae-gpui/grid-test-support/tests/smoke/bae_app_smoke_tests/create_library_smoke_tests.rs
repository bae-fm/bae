//! The welcome of a computer with no library creates one, which the app opens.

use std::sync::Arc;

use bae_gpui_album_grid::GpuiAlbumGrid;
use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    configure_rust_diagnostics, AppHandle, BridgeAppDir, BridgeDiagnosticsConfig, BridgeHost,
    BridgeMembersView, BridgeSyncStatusSnapshot, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::WelcomeListings;
use gpui::TestAppContext;

use super::{close_window, open_app, painted, report_step, shown, watch};

#[gpui::test]
async fn the_welcome_creates_a_library_and_the_app_opens_it(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Start a computer with no library");
    let diagnostics = configure_rust_diagnostics(
        BridgeDiagnosticsConfig::Disabled,
        Arc::new(RecordingBugReporter::default()),
    );
    let directory = BridgeAppDir::temporary().expect("make a temporary app directory");
    let host = BridgeHost::with_test_keyring(diagnostics, directory).expect("build the host");
    let settings = settings_directory();
    // Core's answers arrive on their own, and each changes an entity of its own, so the test
    // waits on the entities whose values bring what it looks for.
    let (changed, changes) = async_channel::unbounded();
    // The welcome offers its choices once core has listed the libraries.
    let _listings = watch::<WelcomeListings>(cx, &changed);
    // The new library's grid follows the albums' list, and the person's button their profile
    // and the sync status.
    let _grid = watch::<GpuiAlbumGrid<AppHandle>>(cx, &changed);
    let _people = watch::<Option<BridgeMembersView>>(cx, &changed);
    let _sync = watch::<Option<BridgeSyncStatusSnapshot>>(cx, &changed);
    let window = open_app(cx, host.clone(), settings.path()).await.expect("open the window");
    let mut library = HarnessWindow::new(window.into(), cx);

    report_step("Create a library from the welcome");
    shown(cx, "the welcome's Create button", &mut library, &changes, |window| {
        window.visual.debug_bounds("welcome-create").is_some()
    })
    .await;
    library.click("welcome-create");
    library.visual.run_until_parked();
    library.type_text("Nora");
    library.click("welcome-create-confirm");

    report_step("Wait for the new library");
    // The person's button shows the initials of the typed name.
    shown(cx, "the new library and the person's initials", &mut library, &changes, |window| {
        painted(window, "No albums").is_some()
            && window.visual.debug_bounds("avatar-initials-N").is_some()
    })
    .await;
    let button = library.visual.debug_bounds("avatar-button").expect("the person's button shows");
    let initials = library.visual.debug_bounds("avatar-initials-N").expect("the initials show");
    assert!(button.contains(&initials.center()), "the person's button draws the initials");
    assert!(library.visual.debug_bounds("welcome-create-title").is_none());

    close_window(cx, window).await;
}
