//! The sheet that sets up the library's cloud home, which the Settings window and the main
//! window's person menu both open.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{strings::Strings, BugReporter};
use bae_gpui_bae_kit_services::{app_cloud_providers, DeviceTimeZone, Library, LibraryCalls};
use bae_gpui_services::{
    desktop_services::DesktopServices, restore_code_printing::RestoreCodePrinting,
};
use gpui::Entity;

use crate::{
    gpui_settings_sync_setup::{GpuiSettingsSyncSetup, PrintRestoreCode, SyncSetupParts},
    settings_library::SetUpCloudHome,
    settings_pane_parts::SettingsPaneParts,
};

/// Prints a restore code's page with the system's dialog.
pub fn restore_code_printer(
    strings: Entity<Strings>,
    reporter: Arc<dyn BugReporter>,
    zone: Entity<DeviceTimeZone>,
) -> PrintRestoreCode {
    let printing = RestoreCodePrinting::system(reporter);
    Rc::new(move |code, location, window, cx| {
        let zone = zone.read(cx).snapshot();
        strings.update(cx, |strings, cx| {
            printing.print(code, location, zone.as_ref(), strings, window, cx)
        })
    })
}

/// Opens the sheet that sets up the library's cloud home, over the window of `parts`.
pub fn cloud_home_setup<H: DesktopServices + LibraryCalls>(
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    calls: Arc<H::CloudSyncSetup>,
    reporter: Arc<dyn BugReporter>,
    print: PrintRestoreCode,
) -> SetUpCloudHome {
    Rc::new(move |reveal, done, window, cx| {
        let setup = SyncSetupParts::new(
            library.sync(),
            calls.clone(),
            app_cloud_providers(),
            print.clone(),
            parts.presentations.downgrade(),
            parts.ui.clone(),
            reveal,
            reporter.clone(),
            parts.unanswered().clone(),
            parts.theme.clone(),
            parts.strings.clone(),
        );
        GpuiSettingsSyncSetup::open(setup, move |window, cx| done(window, cx), window, cx)
    })
}
