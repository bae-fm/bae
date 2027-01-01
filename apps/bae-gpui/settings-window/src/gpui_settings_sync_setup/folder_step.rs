//! The setup sheet's step that signs in to Dropbox or OneDrive and chooses a folder there.

use std::sync::Arc;

use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, text, theme::GpuiTheme, BridgeError};
use bae_gpui_bae_kit_services::{StorageFolderBrowser, StorageFolderWork, Sync as LibrarySync};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::{GpuiNote, GpuiProgress, GpuiProgressTrack, ProgressFill};
use bae_gpui_services::cloud_sync_setup::CloudSyncSetup;
use gpui::{AnyElement, Context, ElementId, Entity, IntoElement, SharedString, Window};

use super::{footer, GpuiSettingsSyncSetup, Page};
use crate::{gpui_invite_parts::sheet_failure, GpuiFolderPicker};

impl<S, C> GpuiSettingsSyncSetup<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    /// The folders, or the work that the browser of them does, over the step's buttons.
    pub(super) fn folder_step(
        &self,
        page: &Page,
        picker: &Entity<GpuiFolderPicker>,
        browser: &Entity<StorageFolderBrowser>,
        failure: Option<&BridgeError>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let strings = self.parts.strings.read(cx);
        let state = browser.read(cx);
        if let Some(work) = state.working() {
            let title: SharedString = work.title(state.provider(), strings).into();
            let note = matches!(work, StorageFolderWork::SigningIn).then(|| {
                text!(strings, Core, "ui.gpui.sync_setup.finish_signing_in").into_owned().into()
            });
            let number = ElementId::from(("sync-setup-working", page.number));
            let key = ElementId::NamedChild(Arc::new(number), title.clone());
            let track = GpuiProgressTrack::kept(
                key,
                "sync-setup-working",
                &title,
                ProgressFill::Indeterminate,
                theme,
                window,
                cx,
            );
            let mut body = vec![GpuiProgress::labelled(title, track, theme, cx).into_any_element()];
            body.extend(note.map(|note| GpuiNote(note).element(theme, cx).into_any_element()));
            let cancel = self.cancel_button(page, true, theme, cx);
            body.push(footer(Vec::new(), vec![cancel]).into_any_element());
            return body;
        }
        let listed = state.listing().is_some();
        let ready = state.target().is_some() && !picker.read(cx).is_naming();
        let naming = picker.read(cx).is_naming();
        let notice = failure.and_then(|failure| failure.display_error(strings)).map(|failure| {
            sheet_failure(
                "sync-setup-failure",
                &failure,
                &page.focus.details,
                &self.parts.stack,
                theme,
                &self.parts.strings,
                cx,
            )
        });
        let mut body: Vec<AnyElement> = notice.into_iter().collect();
        body.push(picker.clone().into_any_element());
        let strings = self.parts.strings.read(cx);
        let mut leading = Vec::new();
        let trailing = if listed {
            let new_folder = text!(strings, Localizable, "New folder…").into_owned();
            let look_again = text!(strings, Localizable, "Look again").into_owned();
            let set_up = text!(strings, Localizable, "Set up").into_owned().into();
            let named = picker.clone();
            leading.push(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("sync-setup-new-folder", new_folder, &page.focus.new_folder)
                            .enabled(!naming),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| {
                            named.update(cx, |picker, cx| picker.start_naming(window, cx))
                        },
                        cx,
                    )
                    .into_any_element(),
            );
            let listing = browser.clone();
            leading.push(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("sync-setup-look-again", look_again, &page.focus.look_again)
                            .enabled(!naming),
                        theme,
                        ButtonAction::Press,
                        move |_, cx| listing.update(cx, |browser, cx| browser.look_again(cx)),
                        cx,
                    )
                    .into_any_element(),
            );
            vec![
                self.cancel_button(page, true, theme, cx),
                self.primary(page, "sync-setup-set-up", set_up, ready, Self::connect, cx),
            ]
        } else {
            let sign_in = text!(strings, Localizable, "Sign in…").into_owned().into();
            let browser = browser.clone();
            vec![
                self.cancel_button(page, true, theme, cx),
                self.primary(
                    page,
                    "sync-setup-sign-in",
                    sign_in,
                    true,
                    move |_, _, cx| browser.update(cx, |browser, cx| browser.sign_in(cx)),
                    cx,
                ),
            ]
        };
        body.push(footer(leading, trailing).into_any_element());
        body
    }
}
