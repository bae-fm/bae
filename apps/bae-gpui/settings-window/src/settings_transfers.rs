//! The Transfers pane: pausing the transfers this computer makes, and how many
//! files move to and from cloud storage at once.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::Strings, text, text_direction::TextDirection, theme::GpuiTheme, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{Downloads, Library, LibrarySessionHandle, Sync};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, GpuiSection, GpuiSwitch, PopUpChoose,
};
use bae_gpui_components::{GpuiBox, GpuiNote};
use gpui::{
    AnyElement, Context, Entity, FocusHandle, IntoElement, Render, SharedString, Subscription,
    Window,
};

use crate::{
    pane_column::{control_row, pane_column},
    row_pop_up::row_pop_up,
    setting_write::{held_or, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

pub(crate) struct GpuiSettingsTransfers<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    pause_uploads_focus: FocusHandle,
    pause_downloads_focus: FocusHandle,
    upload_limit_focus: FocusHandle,
    download_limit_focus: FocusHandle,
    chosen_uploads_paused: Option<HeldWhileWriting<bool>>,
    /// Holds `Some` alone: only a switch that core answered can be turned.
    chosen_downloads_paused: Option<HeldWhileWriting<Option<bool>>>,
    chosen_upload_limit: Option<HeldWhileWriting<u32>>,
    chosen_download_limit: Option<HeldWhileWriting<u32>>,
    _subscriptions: [Subscription; 5],
}

impl<H: LibrarySessionHandle> GpuiSettingsTransfers<H> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        library: Rc<Library<H>>,
        outbox: Entity<OutboxStore>,
        downloads: Entity<DownloadStore>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(&outbox, |_, _, cx| cx.notify()),
            cx.observe(&downloads, |_, _, cx| cx.notify()),
        ];
        Self {
            parts,
            library,
            outbox,
            downloads,
            pause_uploads_focus: cx.focus_handle(),
            pause_downloads_focus: cx.focus_handle(),
            upload_limit_focus: cx.focus_handle(),
            download_limit_focus: cx.focus_handle(),
            chosen_uploads_paused: None,
            chosen_downloads_paused: None,
            chosen_upload_limit: None,
            chosen_download_limit: None,
            _subscriptions: subscriptions,
        }
    }

    fn pause_uploads(&mut self, paused: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_uploads_paused,
            stored: |pane: &Self, cx| pane.outbox.read(cx).uploads_paused(),
        };
        let write = self.library.sync().set_sync_paused(paused);
        let parts = self.parts.clone();
        setting.save(self, paused, "Set the upload pause", write, &parts, cx);
    }

    fn pause_downloads(&mut self, paused: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_downloads_paused,
            stored: |pane: &Self, cx| pane.downloads.read(cx).downloads_paused(),
        };
        let write = self.library.downloads().set_downloads_paused(paused);
        let parts = self.parts.clone();
        setting.save(self, Some(paused), "Set the download pause", write, &parts, cx);
    }

    fn set_upload_limit(&mut self, count: u32, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_upload_limit,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).max_concurrent_uploads,
        };
        let write = self.library.sync().set_max_concurrent_uploads(count);
        let parts = self.parts.clone();
        setting.save(self, count, "Set the upload limit", write, &parts, cx);
    }

    fn set_download_limit(&mut self, count: u32, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_download_limit,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).max_concurrent_downloads,
        };
        let write = self.library.downloads().set_max_concurrent_downloads(count);
        let parts = self.parts.clone();
        setting.save(self, count, "Set the download limit", write, &parts, cx);
    }

    /// A switch that shows whether transfers are `paused` and hands the value
    /// the person turns it to to `pause`.
    fn pause_switch(
        &self,
        control: Control,
        paused: bool,
        pause: fn(&mut Self, bool, &mut Context<Self>),
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let pane = cx.weak_entity();
        GpuiSwitch { control, on: paused, direction, theme }.on_change(
            move |paused, _, cx| {
                // The pane of a clicked switch is open.
                pane.update_unless_released(cx, |pane, cx| pause(pane, paused, cx));
            },
            cx,
        )
    }

    /// A pop-up of how many files move at once, from 1 up to the most core
    /// takes.
    fn limit_pop_up(
        &self,
        control: Control,
        count: u32,
        set: fn(&mut Self, u32, &mut Context<Self>),
        strings: &Strings,
        cx: &Context<Self>,
    ) -> AnyElement {
        let choices = (1..=self.parts.config.read(cx).max_concurrent_transfers)
            .map(|count| (count, SharedString::from(strings.integer(count.into()))))
            .collect();
        let choose: PopUpChoose<u32> =
            Rc::new(cx.listener(move |pane, &count, _, cx| set(pane, count, cx)));
        row_pop_up(
            control,
            choices,
            count,
            choose,
            self.parts.presentations.clone(),
            self.parts.theme.read(cx).theme(),
        )
    }
}

impl<H: LibrarySessionHandle> Render for GpuiSettingsTransfers<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let config = self.parts.config.read(cx);
        let upload_limit = held_or(&self.chosen_upload_limit, config.max_concurrent_uploads);
        let download_limit = held_or(&self.chosen_download_limit, config.max_concurrent_downloads);
        let uploads_paused =
            held_or(&self.chosen_uploads_paused, self.outbox.read(cx).uploads_paused());
        // None before core says whether downloads are paused.
        let downloads_paused = self
            .downloads
            .read(cx)
            .downloads_paused()
            .and_then(|stored| held_or(&self.chosen_downloads_paused, Some(stored)));

        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let label = |words: std::borrow::Cow<'static, str>| SharedString::from(words.into_owned());

        let pause_uploads = label(text!(strings, Localizable, "Pause uploads"));
        let switch = self.pause_switch(
            Control::new(
                "settings-pause-uploads",
                pause_uploads.clone(),
                &self.pause_uploads_focus,
            ),
            uploads_paused,
            Self::pause_uploads,
            direction,
            theme,
            cx,
        );
        let pause_uploads = control_row(pause_uploads, Some(switch));
        let pause_downloads = label(text!(strings, Localizable, "Pause downloads"));
        let switch = downloads_paused.map(|paused| {
            self.pause_switch(
                Control::new(
                    "settings-pause-downloads",
                    pause_downloads.clone(),
                    &self.pause_downloads_focus,
                ),
                paused,
                Self::pause_downloads,
                direction,
                theme,
                cx,
            )
        });
        let pause_downloads = control_row(pause_downloads, switch);

        let uploads_at_once = label(text!(strings, Localizable, "Uploads at once"));
        let pop_up = self.limit_pop_up(
            Control::new(
                "settings-upload-limit",
                uploads_at_once.clone(),
                &self.upload_limit_focus,
            ),
            upload_limit,
            Self::set_upload_limit,
            strings,
            cx,
        );
        let uploads_at_once = control_row(uploads_at_once, Some(pop_up));
        let downloads_at_once = label(text!(strings, Localizable, "Downloads at once"));
        let pop_up = self.limit_pop_up(
            Control::new(
                "settings-download-limit",
                downloads_at_once.clone(),
                &self.download_limit_focus,
            ),
            download_limit,
            Self::set_download_limit,
            strings,
            cx,
        );
        let downloads_at_once = control_row(downloads_at_once, Some(pop_up));

        let sections = [
            (
                [pause_uploads, pause_downloads],
                label(text!(strings, Core, "ui.gpui.settings.transfers.pause_note")),
            ),
            (
                [uploads_at_once, downloads_at_once],
                label(text!(strings, Core, "ui.gpui.settings.transfers.downloads_note")),
            ),
        ]
        .map(|(rows, note)| {
            let rows = GpuiBox { rows: rows.into(), empty: None };
            GpuiSection {
                eyebrow: None,
                title: None,
                content: rows.element(theme, strings, window, cx).into_any_element(),
                footer: Some(GpuiNote(note).element(theme, cx).into_any_element()),
            }
        });
        pane_column("settings-pane-transfers", sections.into(), theme, cx)
    }
}
