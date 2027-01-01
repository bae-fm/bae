//! The sheet of Add device…: the code the new device scans or types, its request to join, and how
//! the pairing ends. Closing the sheet ends the pairing.

use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeAddDeviceEnd,
};
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_services::{
    AddDeviceCalls, AddDeviceFace, AddDeviceFaceChanged, AddDevicePairing, AddDevicePhase,
    MembershipReads, MembershipStore, SyncStatusStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    FailureNotice, GpuiButton, GpuiSpinner, NoticeLook, PresentationId, SheetFace, SheetRequest,
    WindowAction,
};
use bae_gpui_components::{
    GpuiMatchCode, GpuiScanCode, GpuiSheet, GpuiSheetFooter, ShareCode, SheetHeading, SheetLayout,
};
use bae_gpui_services::ui_store::UiStore;
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    SharedString, Styled, Subscription, Window,
};

use crate::{computer_away_notice::computer_away_notice, settings_pane_parts::SettingsPaneParts};

/// What the sheet shows, by where the pairing is.
enum Shows {
    /// The new device's request, which takes the sheet's title too.
    Request {
        device_name: String,
        confirmation: String,
    },
    Step(Step),
}

/// What the sheet shows under Add a device.
enum Step {
    Making,
    Code {
        code: SharedString,
        qr: SharedString,
    },
    /// Why the pairing did not start or cannot be followed, none for a failure that has no words
    /// to show.
    Failed(Option<DisplayError>),
    Adding(String),
    Added(String),
    Ended,
    Refused,
}

pub struct GpuiSettingsAddDevice<C: AddDeviceCalls, R: MembershipReads + 'static> {
    pairing: Entity<AddDevicePairing<C, R>>,
    /// Says whether the computer that keeps the library answers.
    sync_status: SyncStatusStore,
    parts: SettingsPaneParts,
    reporter: BugReports,
    presented: Option<PresentationId>,
    /// Whether a sheet or an alert covered this one as it last drew.
    covered: Cell<bool>,
    done: FocusHandle,
    decline: FocusHandle,
    add: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<C: AddDeviceCalls, R: MembershipReads + 'static> GpuiSettingsAddDevice<C, R> {
    /// Opens the sheet over the window of `parts`, and starts its pairing.
    pub fn open(
        calls: Arc<C>,
        membership: Entity<MembershipStore<R>>,
        sync_status: SyncStatusStore,
        parts: SettingsPaneParts,
        reporter: BugReports,
        window: &mut Window,
        cx: &mut App,
    ) {
        let unanswered = parts.unanswered().clone();
        let pairing = cx.new(|cx| AddDevicePairing::new(calls, membership, unanswered, cx));
        let presentations = parts.presentations.clone();
        let sheet = cx.new(|cx: &mut Context<Self>| {
            let subscriptions = [
                cx.observe(&pairing, |_, _, cx| cx.notify()),
                cx.observe(sync_status.snapshot(), |_, _, cx| cx.notify()),
                cx.observe(sync_status.read_error(), |_, _, cx| cx.notify()),
                cx.subscribe_in(
                    &pairing,
                    window,
                    |sheet, _, _: &AddDeviceFaceChanged, window, cx| sheet.face_changed(window, cx),
                ),
            ];
            Self {
                pairing: pairing.clone(),
                sync_status,
                parts,
                reporter,
                presented: None,
                covered: Cell::new(false),
                done: cx.focus_handle(),
                decline: cx.focus_handle(),
                add: cx.focus_handle(),
                details: cx.focus_handle(),
                _subscriptions: subscriptions,
            }
        });
        let weak = sheet.downgrade();
        let cancel: WindowAction = Rc::new(move |window, cx| {
            // A released sheet has closed already.
            weak.update_unless_released(cx, |sheet, cx| sheet.escape(window, cx));
        });
        let shown = sheet.clone();
        let drawn: SheetFace = Rc::new(move |covered, window, cx| {
            shown.read(cx).covered.set(covered);
            Self::face(&shown, covered, window, cx)
        });
        let focus = sheet.read(cx).done.clone();
        let request = SheetRequest {
            face: drawn,
            focus,
            cancel: Some(cancel),
            scrim: true,
            independent: false,
        };
        let id = presentations.update(cx, |stack, cx| stack.open_sheet(request, window, cx));
        sheet.update(cx, |sheet, _| sheet.presented = Some(id));
        pairing.update(cx, |pairing, cx| pairing.open(cx));
    }

    /// A decline closes the sheet. Another step gives the keys to its main button.
    fn face_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let face = self.pairing.read(cx).face();
        if matches!(face, AddDeviceFace::Ended(BridgeAddDeviceEnd::Declined)) {
            return self.close(window, cx);
        }
        if !self.covered.get() {
            let main = match self.shows(cx) {
                Shows::Request { .. } => &self.add,
                Shows::Step(_) => &self.done,
            };
            window.focus(main, cx);
        }
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.presented.take() else { return };
        self.parts.presentations.update(cx, |stack, cx| stack.withdraw(id, window, cx));
        self.pairing.update(cx, |pairing, cx| pairing.close(cx));
    }

    /// Escape, which answers no request: the person adds or declines that.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.shows(cx), Shows::Request { .. }) {
            self.close(window, cx);
        }
    }

    fn shows(&self, cx: &App) -> Shows {
        let pairing = self.pairing.read(cx);
        let face = pairing.face();
        // A failed read of the status takes the place of each step a later status can move on
        // from. The last steps stay.
        if matches!(
            face,
            AddDeviceFace::Code | AddDeviceFace::Request { .. } | AddDeviceFace::Adding(_)
        ) {
            if let Some(error) = pairing.read_error() {
                let error = error.display_error(self.parts.strings.read(cx));
                return Shows::Step(Step::Failed(error));
            }
        }
        let step = match face {
            AddDeviceFace::Request { device_name, confirmation } => {
                return Shows::Request {
                    device_name: device_name.clone(),
                    confirmation: confirmation.clone(),
                };
            }
            AddDeviceFace::Adding(name) => Step::Adding(name.clone()),
            AddDeviceFace::Ended(BridgeAddDeviceEnd::Added { name }) => Step::Added(name.clone()),
            AddDeviceFace::Ended(BridgeAddDeviceEnd::Expired) | AddDeviceFace::Forgotten => {
                Step::Ended
            }
            AddDeviceFace::Ended(BridgeAddDeviceEnd::Refused) => Step::Refused,
            // A declined pairing's sheet still shows as it closes.
            AddDeviceFace::Code | AddDeviceFace::Ended(BridgeAddDeviceEnd::Declined) => {
                match pairing.phase() {
                    AddDevicePhase::Starting | AddDevicePhase::Closed => Step::Making,
                    AddDevicePhase::Started(started) => Step::Code {
                        code: started.adding.code.clone().into(),
                        qr: started.adding.qr_text.clone().into(),
                    },
                    AddDevicePhase::Failed(error) => {
                        Step::Failed(error.display_error(self.parts.strings.read(cx)))
                    }
                }
            }
        };
        Shows::Step(step)
    }

    fn face(sheet: &Entity<Self>, covered: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let this = sheet.read(cx);
        let theme = this.parts.theme.read(cx).theme();
        let shows = this.shows(cx);
        let (heading, content, footer) = match shows {
            Shows::Request { device_name, confirmation } => {
                let strings = this.parts.strings.read(cx);
                let title =
                    text!(strings, Localizable, "%@ wants to join", &*device_name).into_owned();
                let message = text!(strings, Localizable, "Add it if its screen shows this code:")
                    .into_owned();
                let heading = SheetHeading { title: title.into(), message: Some(message.into()) };
                let (content, footer) = Self::request(sheet, confirmation.into(), theme, cx);
                (heading, content, footer)
            }
            Shows::Step(step) => {
                let title = text!(this.parts.strings.read(cx), Localizable, "Add a device");
                let heading = SheetHeading { title: title.into_owned().into(), message: None };
                let content = Self::step(sheet, step, theme, window, cx);
                let footer = Self::done_footer(sheet, theme, cx);
                (heading, content, footer)
            }
        };
        GpuiSheet {
            width: px(440.),
            layout: SheetLayout::Content(Some(heading)),
            content,
            footer: Some(footer),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// The number to compare with the new device's, over Decline and Add.
    fn request(
        sheet: &Entity<Self>,
        confirmation: SharedString,
        theme: bae_gpui_bae_kit::theme::GpuiTheme,
        cx: &mut App,
    ) -> (AnyElement, AnyElement) {
        let this = sheet.read(cx);
        let pairing = this.pairing.read(cx);
        let busy = pairing.is_deciding();
        let error = pairing
            .decision_error()
            .and_then(|error| error.display_error(this.parts.strings.read(cx)));
        let decline = Self::decision(sheet, false, busy, theme, cx);
        let add = Self::decision(sheet, true, busy, theme, cx);
        let this = sheet.read(cx);
        let failure = error.map(|error| {
            FailureNotice {
                id: "add-device-decision-failed",
                title: None,
                error: &error,
                look: NoticeLook::Quiet(Default::default()),
                retry: None,
                details_focus: this.details.clone(),
            }
            .element(
                this.parts.presentations.downgrade(),
                &this.parts.strings,
                theme,
                cx,
            )
        });
        let content = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(GpuiMatchCode { code: confirmation, dialog: true, waiting: None }.element(theme))
            .children(failure)
            .into_any_element();
        let footer = GpuiSheetFooter { leading: Vec::new(), trailing: vec![decline, add] };
        (content, footer.into_any_element())
    }

    /// Decline or Add, which send the one answer to the request.
    fn decision(
        sheet: &Entity<Self>,
        approve: bool,
        busy: bool,
        theme: bae_gpui_bae_kit::theme::GpuiTheme,
        cx: &mut App,
    ) -> AnyElement {
        let this = sheet.read(cx);
        let strings = this.parts.strings.read(cx);
        let (id, label, focus, kind, action) = if approve {
            let label = text!(strings, Localizable, "Add");
            ("add-device-add", label, &this.add, ButtonKind::Primary, ButtonAction::Default)
        } else {
            let label = text!(strings, Localizable, "Decline");
            let kind = ButtonKind::Secondary;
            ("add-device-decline", label, &this.decline, kind, ButtonAction::Press)
        };
        let control = Control::new(id, label.into_owned(), focus).enabled(!busy);
        let pairing = this.pairing.downgrade();
        GpuiButton::new(kind, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                control,
                theme,
                action,
                move |_, cx| {
                    // A released pairing's sheet has closed.
                    pairing.update_unless_released(cx, |pairing, cx| pairing.decide(approve, cx));
                },
                cx,
            )
            .into_any_element()
    }

    /// The code, the spinner, the failure or the end, under the sheet's title.
    fn step(
        sheet: &Entity<Self>,
        step: Step,
        theme: bae_gpui_bae_kit::theme::GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let this = sheet.read(cx);
        let strings = this.parts.strings.clone();
        let sync_status = this.sync_status.clone();
        let (reporter, ui) = (this.reporter.clone(), this.parts.ui.clone());
        let details = this.details.clone();
        let presentations = this.parts.presentations.downgrade();
        let body = |line: SharedString, cx: &App| {
            GpuiThemeTextStyle::BODY.styled_div(true).child(shown_text(line, cx)).into_any_element()
        };
        match step {
            Step::Making => {
                let label =
                    text!(strings.read(cx), Localizable, "Making a code for your new device…")
                        .into_owned();
                GpuiSpinner::new(label, theme).into_any_element()
            }
            Step::Code { code, qr } => {
                let instruction = text!(
                    strings.read(cx),
                    Localizable,
                    "Scan or enter the code on the new device."
                )
                .into_owned()
                .into();
                let share = share(strings.clone(), ui);
                let report: Rc<dyn Fn(AppBug)> = Rc::new(move |detail| {
                    reporter.report("Draw a pairing QR code", detail);
                });
                let scan = GpuiScanCode { instruction, qr, code, share, report_bug: report };
                let scan =
                    strings.update(cx, |strings, cx| scan.element(theme, strings, window, cx));
                let away = sync_status
                    .computer_away(cx)
                    .map(|computer| computer_away_notice(computer, theme, strings.read(cx), cx));
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::GROUP)
                    .child(scan)
                    .children(away)
                    .into_any_element()
            }
            Step::Failed(error) => div()
                .children(error.map(|error| {
                    FailureNotice {
                        id: "add-device-failed",
                        title: None,
                        error: &error,
                        look: NoticeLook::Quiet(Default::default()),
                        retry: None,
                        details_focus: details,
                    }
                    .element(presentations, &strings, theme, cx)
                }))
                .into_any_element(),
            Step::Adding(name) => {
                let label = text!(strings.read(cx), Localizable, "Adding %@…", &*name).into_owned();
                GpuiSpinner::new(label, theme).into_any_element()
            }
            Step::Added(name) => {
                let line =
                    text!(strings.read(cx), Core, "ui.gpui.devices.added", &*name).into_owned();
                body(line.into(), cx)
            }
            Step::Ended => {
                let strings = strings.read(cx);
                let ended: SharedString =
                    text!(strings, Localizable, "This code has ended").into_owned().into();
                let again: SharedString =
                    text!(strings, Localizable, "Choose Add device again for a new one.")
                        .into_owned()
                        .into();
                let again = GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(again, cx));
                // The two lines stand apart as the sheet's own children do.
                div()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                    .child(body(ended, cx))
                    .child(again)
                    .into_any_element()
            }
            Step::Refused => {
                let line = text!(
                    strings.read(cx),
                    Localizable,
                    "The new device’s request was refused, so it was not added. Try again with a new code."
                )
                .into_owned();
                body(line.into(), cx)
            }
        }
    }

    fn done_footer(
        sheet: &Entity<Self>,
        theme: bae_gpui_bae_kit::theme::GpuiTheme,
        cx: &mut App,
    ) -> AnyElement {
        let this = sheet.read(cx);
        let label = text!(this.parts.strings.read(cx), Localizable, "Done").into_owned();
        let control = Control::new("add-device-done", label, &this.done);
        let weak = sheet.downgrade();
        let done = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                control,
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    // A released sheet has closed.
                    weak.update_unless_released(cx, |sheet, cx| sheet.close(window, cx));
                },
                cx,
            );
        GpuiSheetFooter { leading: Vec::new(), trailing: vec![done.into_any_element()] }
            .into_any_element()
    }
}

/// Windows' share sheet for the code to type.
#[cfg(target_os = "windows")]
fn share(strings: Entity<Strings>, ui: Entity<UiStore>) -> Option<ShareCode> {
    Some(Rc::new(move |code, window, cx| {
        let title = text!(strings.read(cx), Localizable, "Add a device").into_owned();
        if let Err(failure) = bae_gpui_services::share::share_text(&title, code, window, cx) {
            let error = DisplayError::new(failure.message(strings.read(cx)).into_owned());
            let window = window.window_handle().window_id();
            ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
        }
    }))
}

/// Linux has no share sheet, so the sheet offers Copy code alone.
#[cfg(not(target_os = "windows"))]
fn share(_: Entity<Strings>, _: Entity<UiStore>) -> Option<ShareCode> {
    None
}
