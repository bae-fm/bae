//! The admin changes this computer asked for that show in one place: renaming the library,
//! changing a role, removing a person or a device.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{AdminChangeWords, DisplayError, LocalizedFailure, StatusTone},
    diagnostics::error_failed_call,
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeAdminChange, BridgeAdminChangePlace, BridgeAdminChangeState,
};
use bae_gpui_bae_kit_services::{
    Library, LibraryCalls, LibrarySessionHandle, MembershipStore, Sync,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, FailedReadNotice, FailureNotice, GpuiButton,
    GpuiRow, GpuiSection, NoticeLook, RowText, StatusChip,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{
    AnyElement, App, Context, ElementId, Entity, IntoElement, SharedString, Subscription, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

/// The admin changes of one place, which the view that shows them observes and draws with
/// [`Self::section`]. It reads them from when it is made until it is dropped.
pub struct AdminChangesSection<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    place: BridgeAdminChangePlace,
    /// Whether a Dismiss is being written, which turns each Dismiss off.
    dismissing: bool,
    /// Why the last Dismiss failed.
    dismiss_error: Option<DisplayError>,
    _subscriptions: [Subscription; 3],
}

impl<H: LibrarySessionHandle + LibraryCalls> AdminChangesSection<H> {
    pub fn new(
        parts: SettingsPaneParts,
        library: Rc<Library<H>>,
        membership: Entity<MembershipStore<H::MembershipReads>>,
        place: BridgeAdminChangePlace,
        cx: &mut Context<Self>,
    ) -> Self {
        membership.update(cx, |membership, cx| membership.show_admin_changes(place.clone(), cx));
        let (shown, error) = {
            let membership = membership.read(cx);
            let shown = membership.admin_changes_shown(&place).clone();
            (shown, membership.admin_changes_error_shown(&place).clone())
        };
        let subscriptions = [
            cx.observe(&shown, |_, _, cx| cx.notify()),
            cx.observe(&error, |_, _, cx| cx.notify()),
            cx.on_release(|section, cx| {
                let place = section.place.clone();
                section
                    .membership
                    .update(cx, |membership, cx| membership.hide_admin_changes(&place, cx));
            }),
        ];
        Self {
            parts,
            library,
            membership,
            place,
            dismissing: false,
            dismiss_error: None,
            _subscriptions: subscriptions,
        }
    }

    /// The section that `section` draws: none while there is no change and no failure to show.
    pub fn section(
        section: &Entity<Self>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<GpuiSection> {
        let this = section.read(cx);
        let membership = this.membership.read(cx);
        let changes = membership
            .admin_changes(&this.place, cx)
            .filter(|changes| changes.any)
            .map(|changes| changes.changes.clone());
        let read_error = membership.admin_changes_error(&this.place, cx).cloned();
        let dismiss_error = this.dismiss_error.clone();
        let (presentations, strings) =
            (this.parts.presentations.clone(), this.parts.strings.clone());
        let read_error = read_error.and_then(|error| error.display_error(strings.read(cx)));
        let dismissing = this.dismissing;
        if changes.is_none() && read_error.is_none() && dismiss_error.is_none() {
            return None;
        }

        let mut rows: Vec<BoxRow> = changes
            .into_iter()
            .flatten()
            .map(|change| {
                BoxRow::Row(Box::new(row(section, &change, dismissing, theme, window, cx)))
            })
            .collect();
        if let Some(error) = read_error {
            let membership = section.read(cx).membership.clone();
            rows.push(BoxRow::Notice(
                FailedReadNotice {
                    id: "admin-changes-failed",
                    title: None,
                    look: NoticeLook::Filled(Default::default()),
                    error,
                    retry: Rc::new(move |_, cx| {
                        membership.update(cx, |membership, cx| membership.retry(cx))
                    }),
                }
                .element(&presentations, &strings, theme, window, cx),
            ));
        }
        if let Some(error) = dismiss_error {
            let details_focus = kept_focus("admin-change-failed-details", window, cx);
            rows.push(BoxRow::Notice(
                FailureNotice {
                    id: "admin-change-failed",
                    title: None,
                    error: &error,
                    look: NoticeLook::Filled(Default::default()),
                    retry: None,
                    details_focus,
                }
                .element(presentations.downgrade(), &strings, theme, cx),
            ));
        }
        let words = strings.read(cx);
        let title = text!(words, Core, "ui.gpui.settings.library.changes_from_computer");
        let title = title.into_owned().into();
        Some(GpuiSection {
            eyebrow: None,
            title: Some(title),
            content: GpuiBox { rows, empty: None }
                .element(theme, words, window, cx)
                .into_any_element(),
            footer: None,
        })
    }

    fn dismiss(&mut self, operation: i64, cx: &mut Context<Self>) {
        self.dismissing = true;
        self.dismiss_error = None;
        let write = self.library.sync().acknowledge_admin_change(operation);
        let mut sent = self.parts.command();
        let report = self.parts.report.clone();
        cx.spawn(async move |section, cx| {
            let failure = sent.run(write).await.err();
            let released = section
                .update(cx, |section, cx| {
                    section.dismissing = false;
                    let strings = section.parts.strings.read(cx);
                    section.dismiss_error =
                        failure.as_ref().and_then(|error| error.display_error(strings));
                    cx.notify();
                })
                .is_err();
            if let Some(error) = failure {
                // With the section gone, the window's alert says why the change stays.
                if released {
                    cx.update(|cx| report("Dismiss an admin change", &error, cx));
                } else {
                    error_failed_call("Dismiss an admin change", &error);
                }
            }
            drop(sent);
        })
        .detach();
        cx.notify();
    }
}

/// One change: what it asked for, how it stands, and Dismiss once it has ended.
fn row<H: LibrarySessionHandle + LibraryCalls>(
    section: &Entity<AdminChangesSection<H>>,
    change: &BridgeAdminChange,
    dismissing: bool,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> GpuiRow {
    let strings: &Strings = section.read(cx).parts.strings.read(cx);
    let (word, tone) = match &change.state {
        BridgeAdminChangeState::Waiting => {
            (text!(strings, Localizable, "Waiting to sync"), StatusTone::Neutral)
        }
        BridgeAdminChangeState::Done => (text!(strings, Localizable, "Done"), StatusTone::Success),
        BridgeAdminChangeState::Refused { .. } => {
            (text!(strings, Localizable, "Refused"), StatusTone::Danger)
        }
        BridgeAdminChangeState::Stopped { .. } => {
            (text!(strings, Localizable, "Stopped"), StatusTone::Danger)
        }
    };
    let asked: SharedString = change.asked(strings).into_owned().into();
    let why = change.ended_why(strings).map(|why| why.into_owned());
    let dismiss: SharedString = text!(strings, Localizable, "Dismiss").into_owned().into();
    let chip = StatusChip { label: word.into_owned().into(), tone, icon: None, solid: false }
        .element(theme, strings, cx);

    let mut row = GpuiRow::new(asked);
    row.note = why.map(RowText::from);
    row.controls.push(chip);
    if !matches!(change.state, BridgeAdminChangeState::Waiting) {
        row.controls.push(dismiss_button(
            section,
            change.operation,
            dismiss,
            !dismissing,
            theme,
            window,
            cx,
        ));
    }
    row
}

fn dismiss_button<H: LibrarySessionHandle + LibraryCalls>(
    section: &Entity<AdminChangesSection<H>>,
    operation: i64,
    label: SharedString,
    enabled: bool,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = ElementId::from(("admin-change-dismiss", operation as u64));
    let focus = kept_focus(id.clone(), window, cx);
    let section = section.downgrade();
    GpuiButton::default().element(
        Control::new(id, label, &focus).enabled(enabled),
        theme,
        ButtonAction::Press,
        move |_, cx| {
            // A released section has closed.
            drop(section.update(cx, |section, cx| section.dismiss(operation, cx)));
        },
        cx,
    )
}
