//! The You section of People and devices: the person's own picture, name, listening history and
//! devices.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::Label, text, theme::GpuiTheme, BridgeHistorySharing, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, LibrarySessionHandle, Sync};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiRow, GpuiSection,
};
use bae_gpui_components::{BoxRow, GpuiNote};
use gpui::{App, Context, IntoElement, SharedString, Window};

use super::{device_count, GpuiSettingsPeople};
use crate::{
    page_change::save_failed,
    picture_row::{choose_picture, set_picture, PictureRow},
    row_pop_up::row_pop_up,
    setting_write::held_or,
    settings_your_name::GpuiSettingsYourName,
};

impl<H: LibrarySessionHandle + LibraryCalls + ImageCore> GpuiSettingsPeople<H> {
    fn set_sharing(
        &mut self,
        sharing: BridgeHistorySharing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        HeldWhileWriting::start(&mut self.chosen_sharing, sharing);
        let call = self.library.sync().set_history_sharing(sharing);
        let change = self.page_change(window, cx);
        let returned = |page: &mut Self| {
            HeldWhileWriting::end(&mut page.chosen_sharing);
        };
        change.run_returning("Set who sees new plays", save_failed, call, returned, |(), _| (), cx);
    }

    fn choose_picture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changes.show_failure(None);
        cx.notify();
        let change = self.page_change(window, cx);
        choose_picture(&self.stores.choose_picture, change, self.library.clone(), cx);
    }

    fn remove_picture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let change = self.page_change(window, cx);
        set_picture(&change, &self.library, None, cx);
    }

    /// This person: their picture and name, their role, who sees their new plays and their
    /// devices. The profile's rows wait for the profile.
    pub(super) fn you_section(
        &mut self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let membership = self.stores.membership.read(cx);
        let own = membership.people().read(cx).as_ref().and_then(|people| people.own.clone())?;
        let strings = self.parts.strings.read(cx);
        let title: SharedString = text!(strings, Localizable, "You").into_owned().into();
        let mut rows = Vec::new();
        let mut footer = None;
        if let Some(profile) = &own.profile {
            let picture = self.picture(
                "you-picture".into(),
                &own.membership.id,
                &profile.initials,
                profile.avatar_version.as_deref(),
                theme,
                window,
                cx,
            );
            let strings = self.parts.strings.read(cx);
            let picture = PictureRow {
                picture,
                has_picture: profile.avatar_version.is_some(),
                enabled: !self.changes.running(),
                choose: self.action(Self::choose_picture, cx),
                remove: self.action(Self::remove_picture, cx),
                choose_focus: &self.focuses.choose_picture,
                remove_focus: &self.focuses.remove_picture,
            };
            rows.push(picture.row(theme, strings, cx));
            let mut name = GpuiRow::new(text!(strings, Localizable, "Name").into_owned());
            name.value = Some(profile.name.clone().into());
            let change = text!(strings, Localizable, "Change…").into_owned().into();
            // The sheet opens with the name that this row shows.
            let shown = profile.name.clone();
            let rename = self.action(
                move |page, window, cx| {
                    let parts = page.parts.clone();
                    GpuiSettingsYourName::open(shown.clone(), &page.library, parts, window, cx);
                },
                cx,
            );
            name.controls.push(self.button(
                "you-rename",
                change,
                &self.focuses.rename,
                true,
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
                rename,
                theme,
                cx,
            ));
            rows.push(name);
        }
        let strings = self.parts.strings.read(cx);
        let mut role = GpuiRow::new(text!(strings, Localizable, "Role").into_owned());
        role.value = Some(own.membership.role.label(strings).into_owned().into());
        rows.push(role);
        if let Some(profile) = &own.profile {
            let sharing = held_or(&self.chosen_sharing, profile.history_sharing);
            rows.push(self.history_row(sharing, theme, cx));
            let note = text!(strings, Core, "ui.gpui.settings.people.history_note");
            let note = GpuiNote(note.into_owned().into()).element(theme, cx);
            footer = Some(note.into_any_element());
        }
        let devices = text!(strings, Localizable, "Devices").into_owned().into();
        let count = device_count(&own.membership, strings).into();
        rows.push(self.page_row(
            devices,
            count,
            "you-devices".into(),
            &self.focuses.devices,
            Self::open_devices,
            cx,
        ));
        let rows = rows.into_iter().map(|row| BoxRow::Row(Box::new(row))).collect();
        let strings = self.parts.strings.clone();
        Some(strings.update(cx, |strings, cx| {
            Self::section(Some(title), rows, footer, theme, strings, window, cx)
        }))
    }

    fn history_row(
        &self,
        sharing: BridgeHistorySharing,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> GpuiRow {
        let strings = self.parts.strings.read(cx);
        let label: SharedString =
            text!(strings, Localizable, "Listening history").into_owned().into();
        let choices = vec![
            (BridgeHistorySharing::Off, text!(strings, Localizable, "Off").into_owned().into()),
            (
                BridgeHistorySharing::Private,
                text!(strings, Localizable, "Only me").into_owned().into(),
            ),
            (
                BridgeHistorySharing::Household,
                text!(strings, Localizable, "Everyone").into_owned().into(),
            ),
        ];
        let control = Control::new("you-history", label.clone(), &self.focuses.history)
            .enabled(!self.changes.running());
        let page = cx.weak_entity();
        let choose =
            Rc::new(move |sharing: &BridgeHistorySharing, window: &mut Window, cx: &mut App| {
                let sharing = *sharing;
                // A released page has closed.
                page.update_unless_released(cx, |page, cx| page.set_sharing(sharing, window, cx));
            });
        let mut row = GpuiRow::new(label);
        let presentations = self.parts.presentations.clone();
        row.controls.push(row_pop_up(control, choices, sharing, choose, presentations, theme));
        row
    }
}
