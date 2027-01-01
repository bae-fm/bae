use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{
        BridgeErrorDetails, DisplayError, InviteProgress, InviteWords, LocalizedFailure,
        MemberAccessWords, PendingReasonFailure,
    },
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeInvite, BridgeInviteProgress, BridgeInviteShown, BridgeJoinRequest,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{MembershipReads, Sync as LibrarySync};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, AlertAnswer, AlertButtonRole, AlertRequest, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, EntitySheet, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
#[cfg(target_os = "windows")]
use bae_gpui_services::share::{share_text, ShareError};
use bae_gpui_services::ui_store::{show_error, show_reworded_error};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, EntityId, FocusHandle, IntoElement,
    ParentElement, Render, Styled, Subscription, Window,
};

use crate::{
    computer_away_notice::computer_away_notice,
    gpui_invite::{button, done_button, GpuiInvite, ShareCode, SheetButton, INVITE_WIDTH},
    gpui_invite_parts::sheet_failure,
    gpui_settings_invite_request::{
        request_content, request_heading, RequestButtons, REQUEST_WIDTH,
    },
    GpuiInviteParts,
};

/// Takes the invite's id when the sheet closes over a request the admin has
/// not decided.
type Dismissed = Rc<dyn Fn(Option<String>, &mut Window, &mut App)>;

/// What the sheet shows, by what the invite's read last answered.
enum Showing<'a> {
    /// Why the invite couldn't be read.
    Unread(&'a BridgeError),
    /// Nothing before the read answers, or once the invite has ended.
    Nothing,
    /// The invite's request to join, which waits for a decision.
    Request(&'a Arc<BridgeJoinRequest>),
    Invite(&'a BridgeInvite),
}

/// Why the sheet's last action did nothing.
enum InviteFailure {
    Call(BridgeError),
    #[cfg(target_os = "windows")]
    Share(ShareError),
}

/// What the sheet asks the library to do with the invite.
#[derive(Clone, Copy)]
enum InviteCall {
    Cancel,
    Approve,
    Decline,
}

impl InviteCall {
    /// The call's name in the log.
    fn operation(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel an invite",
            Self::Approve => "Approve a join request",
            Self::Decline => "Decline a join request",
        }
    }
}

/// One of this computer's open invites, over its live read: its code, or the
/// request to join that it waits to decide. While the sheet is open this
/// computer syncs every few seconds, so the request arrives soon after it is
/// sent. The sheet closes when the invite ends or its person starts joining.
pub struct GpuiSettingsInviteCode<S, R: MembershipReads> {
    parts: GpuiInviteParts<S, R>,
    invite_id: String,
    /// The sheet's entity, which the store keys the sheet's read by.
    sheet: EntityId,
    storage: BridgeStorageLocation,
    dismissed: Dismissed,
    /// The request to sync often, held until the sheet closes.
    hold: Option<R::InviteHold>,
    busy: bool,
    failure: Option<InviteFailure>,
    presented: Option<EntitySheet>,
    /// *Done*, and on a request *Close*: the button that only closes.
    close: FocusHandle,
    cancel_invite: FocusHandle,
    decline: FocusHandle,
    approve: FocusHandle,
    details: FocusHandle,
    /// *Details* of why the invite couldn't be read, or of why coven holds it.
    state_details: FocusHandle,
    _subscriptions: [Subscription; 3],
}

impl<S, R> GpuiSettingsInviteCode<S, R>
where
    S: LibrarySync,
    R: MembershipReads + 'static,
    R::InviteHold: 'static,
{
    /// Show the invite `invite_id` of the library stored at `storage` over the
    /// window of `parts.stack`.
    pub fn open(
        parts: GpuiInviteParts<S, R>,
        invite_id: String,
        storage: BridgeStorageLocation,
        dismissed: impl Fn(Option<String>, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        // A released stack has closed with its window.
        let Some(stack) = parts.stack.upgrade() else { return };
        let close = cx.focus_handle().tab_stop(true);
        let focus = close.clone();
        let sheet = cx.new(|cx: &mut Context<Self>| {
            let hold = parts.hold_invite_screen_sync(cx);
            let id = cx.entity_id();
            let invite = parts.show_invite(id, invite_id.clone(), cx);
            let invite =
                cx.observe_in(&invite, window, |sheet, _, window, cx| sheet.follow(window, cx));
            let status = &parts.sync_status;
            let subscriptions = [
                invite,
                cx.observe(status.snapshot(), |_, _, cx| cx.notify()),
                cx.observe(status.read_error(), |_, _, cx| cx.notify()),
            ];
            // A window that closes releases its sheets without closing them.
            cx.on_release(|sheet, cx| sheet.stop(cx)).detach();
            Self {
                parts,
                invite_id,
                sheet: id,
                storage,
                dismissed: Rc::new(dismissed),
                hold: Some(hold),
                busy: false,
                failure: None,
                presented: None,
                close,
                cancel_invite: cx.focus_handle().tab_stop(true),
                decline: cx.focus_handle().tab_stop(true),
                approve: cx.focus_handle().tab_stop(true),
                details: cx.focus_handle(),
                state_details: cx.focus_handle(),
                _subscriptions: subscriptions,
            }
        });
        let presented =
            EntitySheet::open(&stack, &sheet, focus, Self::face, Self::close, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    /// The invite as its read last answered: none before it answered, and no
    /// invite once it has ended.
    fn shown<'a>(&self, cx: &'a App) -> Option<&'a Option<BridgeInvite>> {
        let shown = self.parts.invite(self.sheet, cx)?.read(cx).as_ref()?;
        Some(&shown.value)
    }

    /// Close once nothing is left to show: the invite ended, or its person is
    /// joining.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let over = match self.shown(cx) {
            Some(Some(invite)) => matches!(
                invite.shown,
                BridgeInviteShown::Code { progress: BridgeInviteProgress::Joining { .. }, .. }
            ),
            Some(None) => true,
            None => false,
        };
        if over {
            self.close(window, cx);
        }
    }

    /// Let go of the frequent sync and the invite's read, once.
    fn stop(&mut self, cx: &mut App) {
        if self.hold.take().is_some() {
            self.parts.hide_invite(self.sheet, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.hold.is_none() {
            return;
        }
        let invite = self.shown(cx).and_then(Option::as_ref);
        let undecided =
            invite.and_then(InviteProgress::request_to_decide).map(|_| self.invite_id.clone());
        self.stop(cx);
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
        (self.dismissed)(undecided, window, cx);
    }

    fn approve(
        &mut self,
        request: Arc<BridgeJoinRequest>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let call = self.parts.sync.clone().approve_join_request(request);
        self.call(InviteCall::Approve, call, window, cx);
    }

    fn decline(
        &mut self,
        request: Arc<BridgeJoinRequest>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let call = self.parts.sync.clone().decline_join_request(request);
        self.call(InviteCall::Decline, call, window, cx);
    }

    fn cancel_invite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let call = self.parts.sync.clone().cancel_invite(self.invite_id.clone());
        self.call(InviteCall::Cancel, call, window, cx);
    }

    /// Send `call`, which runs on after the sheet closes. Its failure shows in
    /// the sheet, or in the app's alert once the sheet is gone.
    fn call(
        &mut self,
        which: InviteCall,
        call: impl Future<Output = Result<(), BridgeError>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.failure = None;
        cx.notify();
        let mut command = self.parts.command();
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let window = window.window_handle().window_id();
        cx.spawn(async move |sheet, cx| {
            let answer = command.run(call).await;
            if let Err(error) = &answer {
                error.log_failure(which.operation());
            }
            cx.update(|cx| {
                let shown = sheet.upgrade().filter(|sheet| {
                    sheet.read(cx).presented.as_ref().is_some_and(|sheet| sheet.is_open(cx))
                });
                if let Some(sheet) = shown {
                    sheet.update(cx, |sheet, cx| {
                        sheet.busy = false;
                        sheet.failure = answer.err().map(InviteFailure::Call);
                        cx.notify();
                    });
                    return;
                }
                let Err(error) = answer else { return };
                let title = {
                    let strings = strings.read(cx);
                    match which {
                        InviteCall::Cancel => None,
                        InviteCall::Approve => {
                            Some(text!(strings, Localizable, "Approval failed").into_owned())
                        }
                        InviteCall::Decline => {
                            Some(text!(strings, Localizable, "Decline failed").into_owned())
                        }
                    }
                };
                if !matches!(which, InviteCall::Cancel) {
                    show_error(&ui, &strings, window, &error, title, cx);
                    return;
                }
                let reword = |strings: &Strings, line: &str| {
                    text!(strings, Localizable, "Could not cancel the invite: %@", line)
                        .into_owned()
                };
                show_reworded_error(&ui, &strings, window, &error, title, reword, cx);
            });
            drop(command);
        })
        .detach();
    }

    /// Ask before cancelling, naming the S3 key to delete where there is one.
    fn ask_to_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(invite) = self.shown(cx).and_then(Option::as_ref) else { return };
        let strings = self.parts.strings.read(cx);
        let mut message = match &invite.label {
            Some(label) => text!(
                strings,
                Localizable,
                "%@ will not be able to use this invite.",
                label.as_str()
            ),
            None => {
                let zone = self.parts.zone.read(cx).snapshot();
                invite.cancel_line(zone.as_ref(), strings)
            }
        }
        .into_owned();
        if let Some(forget) = invite.access.forget_line(strings) {
            message = format!("{message}\n\n{forget}");
        }
        let sheet = cx.weak_entity();
        let cancel = AlertAnswer {
            label: text!(strings, Localizable, "Cancel invite").into_owned().into(),
            role: AlertButtonRole::Action,
            choose: Rc::new(move |window, cx| {
                // A released sheet has closed, over an invite that has ended.
                sheet.update_unless_released(cx, |sheet, cx| sheet.cancel_invite(window, cx));
            }),
        };
        let keep = AlertAnswer {
            label: text!(strings, Core, "core.invite.cancel_confirm.keep").into_owned().into(),
            role: AlertButtonRole::Cancel,
            choose: Rc::new(|_, _| ()),
        };
        let alert = AlertRequest {
            title: text!(strings, Core, "core.invite.cancel_confirm.title").into_owned().into(),
            message: Some(message.into()),
            details: None,
            suppression: None,
            first_answer: cancel,
            other_answers: vec![keep],
            states_failure: false,
        };
        // A released stack has closed with its window.
        self.parts.stack.update_unless_released(cx, |stack, cx| {
            stack.open_alert(alert, window, cx);
        });
    }

    #[cfg(target_os = "windows")]
    fn share(cx: &Context<Self>) -> Option<ShareCode> {
        let sheet = cx.weak_entity();
        Some(Rc::new(move |code, window, cx| {
            sheet.update_unless_released(cx, |sheet, cx| {
                let title = text!(sheet.parts.strings.read(cx), Localizable, "Invite");
                if let Err(error) = share_text(&title, code, window, cx) {
                    sheet.failure = Some(InviteFailure::Share(error));
                    cx.notify();
                }
            });
        }))
    }

    /// Linux has no share sheet, so its sheet offers *Copy code* alone.
    #[cfg(not(target_os = "windows"))]
    fn share(_: &Context<Self>) -> Option<ShareCode> {
        None
    }

    fn failure(&self, strings: &Strings) -> Option<DisplayError> {
        match self.failure.as_ref()? {
            InviteFailure::Call(error) => error.display_error(strings),
            #[cfg(target_os = "windows")]
            InviteFailure::Share(error) => {
                Some(DisplayError::new(error.message(strings).into_owned()))
            }
        }
    }

    fn showing<'a>(&self, cx: &'a App) -> Showing<'a> {
        let unread =
            self.parts.invite_error(self.sheet, cx).and_then(|unread| unread.read(cx).as_ref());
        if let Some(unread) = unread {
            return Showing::Unread(&unread.value);
        }
        let Some(invite) = self.shown(cx).and_then(Option::as_ref) else { return Showing::Nothing };
        match &invite.shown {
            BridgeInviteShown::Code {
                progress: BridgeInviteProgress::Deciding { request },
                ..
            } => Showing::Request(request),
            BridgeInviteShown::Granting
            | BridgeInviteShown::WaitingForStorage
            | BridgeInviteShown::Code { .. } => Showing::Invite(invite),
        }
    }

    /// The sheet's title and buttons over its contents, which the sheet draws as a view.
    fn face(
        &self,
        sheet: &Entity<Self>,
        close: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let close = SheetButton { focus: self.close.clone(), press: close.clone() };
        let sheet_view = sheet.clone().into_any_element();
        let sheet = sheet.downgrade();
        // A released sheet has closed, so its buttons ask nothing.
        let press = |act: fn(&mut Self, &mut Window, &mut Context<Self>)| -> WindowAction {
            let sheet = sheet.clone();
            Rc::new(move |window, cx| {
                sheet.update_unless_released(cx, |sheet, cx| act(sheet, window, cx));
            })
        };
        let title = text!(strings, Localizable, "Invite").into_owned().into();
        let (heading, width, leading, trailing) = match self.showing(cx) {
            Showing::Unread(_) | Showing::Nothing => (
                SheetHeading { title, message: None },
                INVITE_WIDTH,
                Vec::new(),
                vec![done_button(close, theme, strings, cx)],
            ),
            Showing::Request(request) => {
                let info = request.info();
                let decide = |act: fn(
                    &mut Self,
                    Arc<BridgeJoinRequest>,
                    &mut Window,
                    &mut Context<Self>,
                )|
                 -> WindowAction {
                    let (sheet, request) = (sheet.clone(), request.clone());
                    Rc::new(move |window, cx| {
                        let request = request.clone();
                        sheet.update_unless_released(cx, |sheet, cx| {
                            act(sheet, request, window, cx)
                        });
                    })
                };
                let answers = RequestButtons {
                    busy: self.busy,
                    close,
                    decline: SheetButton {
                        focus: self.decline.clone(),
                        press: decide(Self::decline),
                    },
                    approve: SheetButton {
                        focus: self.approve.clone(),
                        press: decide(Self::approve),
                    },
                };
                let (leading, trailing) = answers.elements(theme, strings, cx);
                (request_heading(&info.name, strings), REQUEST_WIDTH, leading, trailing)
            }
            Showing::Invite(_) => {
                let cancel = SheetButton {
                    focus: self.cancel_invite.clone(),
                    press: press(Self::ask_to_cancel),
                };
                let cancel = button(
                    "invite-cancel-invite",
                    text!(strings, Localizable, "Cancel invite").into_owned(),
                    cancel,
                    GpuiButton::new(
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        ButtonTone::Inherited,
                    ),
                    ButtonAction::Press,
                    !self.busy,
                    theme,
                    cx,
                );
                (
                    SheetHeading { title, message: None },
                    INVITE_WIDTH,
                    Vec::new(),
                    vec![cancel, done_button(close, theme, strings, cx)],
                )
            }
        };
        GpuiSheet {
            width,
            layout: SheetLayout::Content(Some(heading)),
            content: sheet_view,
            footer: Some(GpuiSheetFooter { leading, trailing }.into_any_element()),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// Why the last action did nothing.
    fn action_failure(&self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let error = self.failure(self.parts.strings.read(cx))?;
        let (stack, strings) = (&self.parts.stack, &self.parts.strings);
        Some(sheet_failure("invite-failure", &error, &self.details, stack, theme, strings, cx))
    }

    /// What is wrong with the invite itself: its failed read, or coven's hold.
    fn state_failure(
        &self,
        id: &'static str,
        error: &DisplayError,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let (stack, strings) = (&self.parts.stack, &self.parts.strings);
        sheet_failure(id, error, &self.state_details, stack, theme, strings, cx)
    }
}

impl<S, R> Render for GpuiSettingsInviteCode<S, R>
where
    S: LibrarySync,
    R: MembershipReads + 'static,
    R::InviteHold: 'static,
{
    /// The sheet's contents: the code, the request's number or a failure.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let share = Self::share(cx);
        let strings = self.parts.strings.clone();
        let failed = self.action_failure(theme, cx);
        let content = match self.showing(cx) {
            Showing::Unread(error) => {
                let unread = error
                    .display_error(strings.read(cx))
                    .map(|error| self.state_failure("invite-unread", &error, theme, cx));
                let notices = div().flex().flex_col().gap(ThemeSpace::GROUP);
                Some(notices.children(unread).children(failed).into_any_element())
            }
            Showing::Nothing => None,
            Showing::Request(request) => {
                Some(request_content(request.info().confirmation, failed, theme))
            }
            Showing::Invite(invite) => {
                let held = invite.held.as_ref().map(|held| {
                    let error = held.reason.display_error(strings.read(cx));
                    self.state_failure("invite-held", &error, theme, cx)
                });
                let away =
                    self.parts.sync_status.computer_away(cx).map(|computer| {
                        computer_away_notice(computer, theme, strings.read(cx), cx)
                    });
                let invite = invite.clone();
                let reporter = self.parts.bug_reporter.clone();
                let content = GpuiInvite {
                    invite: &invite,
                    storage: &self.storage,
                    held,
                    away,
                    failure: failed,
                    share,
                    report_bug: Rc::new(move |detail| {
                        reporter.report("show an invite", detail);
                    }),
                };
                Some(strings.update(cx, |strings, cx| content.element(theme, strings, window, cx)))
            }
        };
        div().w_full().children(content)
    }
}
