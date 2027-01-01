//! The sheets that the person's menu opens over the main window.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeStorageLocation;
use bae_gpui_bae_kit_services::{ImageCore, InviteStorage, LibraryCalls, RestoreCodeReveal};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_settings_window::{
    cloud_home_setup, restore_code_printer, GpuiInviteParts, GpuiSettingsAddDevice,
    GpuiSettingsInvite, GpuiSettingsInviteCode, SettingsPaneParts,
};
use gpui::{App, AppContext, Window};

use crate::{
    app_service::{failure_report, AppService},
    avatar_button::{InviteAction, PersonMenuHandlers},
    gpui_main_window::MainWindowHost,
};

impl<H: DesktopServices + LibraryCalls + ImageCore> AppService<H> {
    /// What the person's menu opens over the main window in `window`, whose app `host` is.
    pub(super) fn person_menu(&self, host: &MainWindowHost, window: &Window) -> PersonMenuHandlers {
        let window_id = window.window_handle().window_id();
        let report = failure_report(&self.ui_store, &host.strings, window_id);
        let membership = self.shared.membership_store().clone();
        let parts = SettingsPaneParts::new(
            host.strings.clone(),
            host.theme.clone(),
            host.presentations.clone(),
            self.shared.config_store().config().clone(),
            self.unanswered.clone(),
            self.ui_store.clone(),
            Rc::new(report.clone()),
        );
        let set_up_cloud_home: WindowAction = {
            let print = restore_code_printer(
                host.strings.clone(),
                self.reporter.clone(),
                self.shared.device_time_zone().clone(),
            );
            let set_up = cloud_home_setup(
                parts.clone(),
                self.library.clone(),
                self.shared.handle().cloud_sync_setup(),
                self.reporter.clone(),
                print,
            );
            Rc::new(move |window, cx| {
                let restore_code = cx.new(|_| RestoreCodeReveal::default());
                set_up(restore_code, Rc::new(|_, _| {}), window, cx);
            })
        };
        let add_device: WindowAction = {
            let (library, membership) = (self.library.clone(), membership.clone());
            let sync_status = self.shared.sync_status_store().clone();
            let reporter = self.reporter.clone();
            Rc::new(move |window, cx| {
                GpuiSettingsAddDevice::open(
                    library.sync(),
                    membership.clone(),
                    sync_status.clone(),
                    parts.clone(),
                    reporter.clone(),
                    window,
                    cx,
                );
            })
        };
        let invite: InviteAction = {
            let invite_parts = {
                let (library, ui, unanswered, reporter) = (
                    self.library.clone(),
                    self.ui_store.clone(),
                    self.unanswered.clone(),
                    self.reporter.clone(),
                );
                let (status, zone) = (
                    self.shared.sync_status_store().clone(),
                    self.shared.device_time_zone().clone(),
                );
                let (stack, theme, strings) =
                    (host.presentations.downgrade(), host.theme.clone(), host.strings.clone());
                Rc::new(move || {
                    GpuiInviteParts::new(
                        library.sync(),
                        membership.clone(),
                        status.clone(),
                        zone.clone(),
                        ui.clone(),
                        unanswered.clone(),
                        reporter.clone(),
                        stack.clone(),
                        theme.clone(),
                        strings.clone(),
                    )
                })
            };
            Rc::new(move |stored: BridgeStorageLocation, window, cx| {
                let storage = match InviteStorage::try_from(&stored) {
                    Ok(storage) => storage,
                    Err(error) => return report("Open an invite", &error, cx),
                };
                let code_parts = invite_parts.clone();
                let created = move |invite_id: String, window: &mut Window, cx: &mut App| {
                    // The main window opens no request by itself, so it remembers none.
                    let dismissed = |_, _: &mut Window, _: &mut App| {};
                    GpuiSettingsInviteCode::open(
                        code_parts(),
                        invite_id,
                        stored.clone(),
                        dismissed,
                        window,
                        cx,
                    );
                };
                GpuiSettingsInvite::open(invite_parts(), storage, created, window, cx);
            })
        };
        PersonMenuHandlers {
            set_up_cloud_home,
            add_device,
            invite,
            settings: host.open_settings.clone(),
        }
    }
}
