use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails, text, text_direction::TextDirection, BridgeBootstrapStatus,
    BridgeError, BridgeInviteInfo, BridgeS3Credentials,
};
use bae_gpui_bae_kit_services::{
    BootstrapCodeForm, CodeStep, CodeTarget, HostWiring, LibraryBootstrap, LibraryBootstrapHost,
    RunningCode,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{PresentationId, SheetFace, SheetRequest, WindowAction};
use bae_gpui_components::{GpuiProgressContainer, GpuiS3KeyFields};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_settings_window::{GpuiWelcomeAddCodeScanning, ScanCode};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, EventEmitter, Focusable, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, Window,
};

use crate::{
    gpui_welcome_add_code_adding::GpuiWelcomeAddCodeAdding,
    gpui_welcome_add_code_entering::GpuiWelcomeAddCodeEntering,
    gpui_welcome_add_code_s3_key::GpuiWelcomeAddCodeS3Key,
    gpui_welcome_add_this_device::GpuiWelcomeAddThisDevice,
    gpui_welcome_bootstrap_status::GpuiWelcomeBootstrapStatus,
    gpui_welcome_ended::GpuiWelcomeEnded,
    gpui_welcome_join::GpuiWelcomeJoin,
    gpui_welcome_name_step::{name_editor, GpuiWelcomeNameStep},
    GpuiWelcomeContext,
};

/// How the flow starts.
pub(crate) enum AddCodeStart {
    Enter,
    Scan,
    /// Look for an unfinished join, then a restore, showing nothing until one goes on.
    Resume,
}

/// What the first screen shows of what this computer has under way.
#[derive(Default, PartialEq)]
pub(crate) struct UnfinishedSetupShown {
    /// The library of an unfinished join or restore that can't be read.
    pub(crate) unreadable: Option<String>,
    /// Why the unfinished ones could not be read, or one could not be discarded.
    pub(crate) error: Option<BridgeError>,
}

pub(crate) enum AddCodeEvent<P> {
    Closed,
    Ready(Arc<P>, Option<BridgeError>),
}

struct S3Key {
    fields: GpuiS3KeyFields,
    _subscriptions: [Subscription; 2],
}

/// A code being entered, scanned or resumed, up to the library it sets up. Enter code and the S3
/// key are sheets over the first screen; a name, a running setup and an ended request take the
/// window.
pub(crate) struct GpuiWelcomeAddCode<H: LibraryBootstrapHost> {
    wiring: HostWiring<H>,
    context: GpuiWelcomeContext,
    form: Entity<BootstrapCodeForm<H>>,
    bootstrap: Entity<LibraryBootstrap<H>>,
    code: Entity<TextEditor>,
    name: Option<(Entity<TextEditor>, Subscription)>,
    key: Option<S3Key>,
    progress: Option<Entity<GpuiProgressContainer>>,
    status: Entity<GpuiWelcomeBootstrapStatus<H>>,
    sheet: Option<PresentationId>,
    /// Whether the scanner shows in place of Enter code.
    scanning: bool,
    /// While the flow looks for unfinished setups, what it has found.
    looking: Option<UnfinishedSetupShown>,
    _subscriptions: Vec<Subscription>,
}

impl<H: LibraryBootstrapHost> EventEmitter<AddCodeEvent<H::Prepared>> for GpuiWelcomeAddCode<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcomeAddCode<H> {
    pub(crate) fn new(
        wiring: HostWiring<H>,
        context: GpuiWelcomeContext,
        start: AddCodeStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let bootstrap = cx.new(|_| LibraryBootstrap::default());
        let form = cx.new(|cx| {
            BootstrapCodeForm::new(
                wiring.host().clone(),
                bootstrap.clone(),
                CodeTarget::Add,
                context.device_name.clone(),
                wiring.reporter().clone(),
                wiring.unanswered().clone(),
                context.feed_failed,
                cx,
            )
        });
        // A join asks for its approval every few seconds while its step shows.
        form.update(cx, |form, cx| form.set_waiting_screen_shown(true, cx));
        let strings = context.strings.read(cx);
        let options = EditorOptions {
            id: "welcome-code".into(),
            label: text!(strings, Localizable, "Restore code or invite").into_owned().into(),
            placeholder: text!(strings, Localizable, "Restore code or invite").into_owned().into(),
            input: InputKind::GroupedCode,
        };
        let theme = context.theme.read(cx).theme();
        let entered = form.read(cx).code().to_owned();
        let code = BoxedField::editor(options, entered, theme, window, cx);
        code.update(cx, |code, _| {
            code.set_submit_handler();
            code.set_escape_handler();
        });
        let status = cx.new(|cx| {
            GpuiWelcomeBootstrapStatus::new(
                bootstrap.clone(),
                context.theme.clone(),
                context.strings.clone(),
                context.stack.clone(),
                cx,
            )
        });
        let subscriptions = vec![
            cx.subscribe_in(&code, window, |view, code, event, window, cx| match event {
                EditorEvent::Edited => {
                    let text = code.read(cx).text().to_owned();
                    view.form.update(cx, |form, cx| form.edit(text, cx));
                }
                EditorEvent::Submitted => view.confirm(cx),
                EditorEvent::Escaped => view.close(window, cx),
                EditorEvent::Blurred => {}
            }),
            cx.observe_in(&form, window, |view, _, window, cx| view.sync(window, cx)),
            cx.observe(&bootstrap, |_, _, cx| cx.notify()),
            cx.observe(&context.theme, |_, _, cx| cx.notify()),
            cx.observe(&context.strings, |_, _, cx| cx.notify()),
            // The sheet is the window's, so it goes with the flow.
            cx.on_release_in(window, |view, window, cx| {
                if let Some(sheet) = view.sheet.take() {
                    view.context.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx));
                }
            }),
        ];
        let scanning = matches!(start, AddCodeStart::Scan);
        let looking = matches!(start, AddCodeStart::Resume).then(UnfinishedSetupShown::default);
        let mut view = Self {
            wiring,
            context,
            form,
            bootstrap,
            code,
            name: None,
            key: None,
            progress: None,
            status,
            sheet: None,
            scanning,
            looking,
            _subscriptions: subscriptions,
        };
        match start {
            AddCodeStart::Scan => view.open_scanner(window, cx),
            AddCodeStart::Resume => view.form.update(cx, |form, cx| form.resume_unfinished(cx)),
            AddCodeStart::Enter => {}
        }
        view.sync(window, cx);
        view
    }

    /// What the flow has found while it looks for unfinished setups, none once one goes on.
    pub(crate) fn looking(&self) -> Option<&UnfinishedSetupShown> {
        self.looking.as_ref()
    }

    pub(crate) fn confirm_discard(&mut self, cx: &mut Context<Self>) {
        self.form.update(cx, |form, cx| form.confirm_discard(cx));
    }

    /// Whether the flow's step takes the window in place of the first screen.
    pub(crate) fn takes_window(&self, cx: &App) -> bool {
        matches!(
            self.form.read(cx).step(),
            CodeStep::Running(_)
                | CodeStep::Name(_)
                | CodeStep::InviteEnded(_)
                | CodeStep::PairingEnded
        )
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ready) = self.form.update(cx, |form, _| form.take_ready()) {
            self.withdraw_sheet(window, cx);
            cx.emit(AddCodeEvent::Ready(ready.library, ready.warning));
            return;
        }
        if let Some(shown) = &mut self.looking {
            let form = self.form.read(cx);
            if !matches!(form.step(), CodeStep::Running(_)) {
                // The look changes the screen only when it finds something or fails.
                let found = UnfinishedSetupShown {
                    unreadable: match form.step() {
                        CodeStep::Damaged(library_id) => Some(library_id.clone()),
                        _ => None,
                    },
                    // The unreadable installation's row says why it is unreadable.
                    error: form
                        .error()
                        .filter(|error| error.unreadable_installation_library_id().is_none())
                        .cloned(),
                };
                if *shown != found {
                    *shown = found;
                    cx.notify();
                }
                return;
            }
            self.looking = None;
        }
        match self.form.read(cx).step() {
            CodeStep::Running(_) => {
                self.withdraw_sheet(window, cx);
                self.key = None;
                self.name = None;
                self.follow_steps(cx);
            }
            CodeStep::Name(_) => {
                self.withdraw_sheet(window, cx);
                self.key = None;
                self.progress = None;
                self.ask_name(window, cx);
            }
            CodeStep::InviteEnded(_) | CodeStep::PairingEnded => {
                self.withdraw_sheet(window, cx);
                self.progress = None;
            }
            CodeStep::S3Key(_) => {
                self.name = None;
                self.progress = None;
                self.present_sheet(window, cx);
                self.ask_key(window, cx);
            }
            CodeStep::Entering
            | CodeStep::Checking
            | CodeStep::JoinRequestSent
            | CodeStep::CallUnderWay
            | CodeStep::Damaged(_)
            | CodeStep::Ready => {
                let returned = self.key.take().is_some() || self.progress.take().is_some();
                self.name = None;
                let entered = self.form.read(cx).code().to_owned();
                self.code.update(cx, |code, cx| code.set_text(entered, window, cx));
                if !self.scanning && !matches!(self.form.read(cx).step(), CodeStep::Ready) {
                    let presented = self.sheet.is_some();
                    self.present_sheet(window, cx);
                    if returned && presented {
                        window.focus(&self.code.focus_handle(cx), cx);
                    }
                }
            }
        }
        cx.notify();
    }

    fn follow_steps(&mut self, cx: &mut Context<Self>) {
        if self.progress.is_some() {
            return;
        }
        let status = self.status.clone();
        let strings = self.context.strings.clone();
        let theme = self.context.theme.clone();
        self.progress = self.bootstrap.update(cx, |bootstrap, cx| {
            let steps = bootstrap.steps()?;
            Some(GpuiProgressContainer::following_steps(
                move |_, _| status.clone().into_any_element(),
                steps,
                strings,
                theme,
                cx,
            ))
        });
    }

    fn ask_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.name.is_some() {
            return;
        }
        let theme = self.context.theme.read(cx).theme();
        let name = name_editor("welcome-name", theme, &self.context.strings, window, cx);
        let events = cx.subscribe_in(&name, window, |view, _, event, window, cx| match event {
            EditorEvent::Edited => cx.notify(),
            EditorEvent::Submitted => view.join(cx),
            EditorEvent::Escaped => view.close(window, cx),
            EditorEvent::Blurred => {}
        });
        self.name = Some((name, events));
    }

    fn ask_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.key.is_some() {
            return;
        }
        let theme = self.context.theme.read(cx).theme();
        let fields = self.context.strings.clone().update(cx, |strings, cx| {
            GpuiS3KeyFields::new(String::new(), String::new(), strings, theme, window, cx)
        });
        let subscriptions = [&fields.access_key, &fields.secret_key].map(|editor| {
            editor.update(cx, |editor, _| {
                editor.set_submit_handler();
                editor.set_escape_handler();
            });
            cx.subscribe_in(editor, window, |view, _, event, window, cx| match event {
                EditorEvent::Edited => cx.notify(),
                EditorEvent::Submitted => view.submit_key(cx),
                EditorEvent::Escaped => view.escape(window, cx),
                EditorEvent::Blurred => {}
            })
        });
        self.key = Some(S3Key { fields, _subscriptions: subscriptions });
    }

    fn present_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.is_some() {
            return;
        }
        let view = cx.weak_entity();
        let face: SheetFace = Rc::new(move |covered, window, cx| match view.upgrade() {
            Some(view) => view.update(cx, |view, cx| view.sheet_face(covered, window, cx)),
            None => div().into_any_element(),
        });
        let view = cx.weak_entity();
        let cancel: WindowAction = Rc::new(move |window, cx| {
            // A released flow has withdrawn its sheet.
            drop(view.update(cx, |view, cx| view.escape(window, cx)));
        });
        let focus = self.code.focus_handle(cx);
        let request = SheetRequest { face, focus, cancel: Some(cancel), scrim: true };
        self.sheet =
            Some(self.context.stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx)));
    }

    fn withdraw_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.sheet.take() {
            self.context.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx));
        }
    }

    fn open_scanner(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        let accept = Rc::new({
            let view = view.clone();
            move |code: String, _: &mut Window, cx: &mut App| {
                // A released flow takes no code.
                view.update(cx, |view, cx| view.accept_scan(code, cx)).unwrap_or(Ok(()))
            }
        });
        let enter_code: WindowAction = Rc::new({
            let view = view.clone();
            move |window, cx| {
                drop(view.update(cx, |view, cx| {
                    view.scanning = false;
                    view.sync(window, cx);
                }));
            }
        });
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            drop(view.update(cx, |view, cx| view.close(window, cx)));
        });
        let scan = ScanCode {
            camera: self.context.scanner_camera.clone(),
            accept,
            enter_code,
            dismiss,
            bug_reporter: self.wiring.reporter().clone(),
        };
        let theme = self.context.theme.clone();
        let strings = self.context.strings.clone();
        GpuiWelcomeAddCodeScanning::open(scan, &self.context.stack, theme, strings, window, cx);
    }

    fn accept_scan(&mut self, code: String, cx: &mut Context<Self>) -> Result<(), BridgeError> {
        self.form.update(cx, |form, cx| {
            if form.accept_scan(code, cx) {
                return Ok(());
            }
            Err(form
                .error()
                .cloned()
                .unwrap_or_else(|| BridgeError::internal("A scanned code was refused")))
        })?;
        self.scanning = false;
        cx.notify();
        Ok(())
    }

    fn confirm(&mut self, cx: &mut Context<Self>) {
        self.form.update(cx, |form, cx| {
            if form.resumed_join().is_some() && form.code().is_empty() {
                form.resume_unfinished(cx);
            } else {
                form.submit(cx);
            }
        });
    }

    fn submit_key(&mut self, cx: &mut Context<Self>) {
        let Some(key) = &self.key else { return };
        let credentials = BridgeS3Credentials {
            access_key_id: key.fields.access_key.read(cx).text().to_owned(),
            secret_access_key: key.fields.secret_key.read(cx).text().to_owned(),
        };
        self.form.update(cx, |form, cx| form.submit_key(credentials, cx));
    }

    fn join(&mut self, cx: &mut Context<Self>) {
        let Some((name, _)) = &self.name else { return };
        let name = name.read(cx).text().to_owned();
        self.form.update(cx, |form, cx| form.submit_name(&name, cx));
    }

    /// Cancel on the sheet: the S3 key returns to the code, and the code closes the flow.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.form.read(cx).step(), CodeStep::S3Key(_)) {
            self.form.update(cx, |form, cx| form.clear_reading(cx));
        } else {
            self.close(window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.withdraw_sheet(window, cx);
        cx.emit(AddCodeEvent::Closed);
    }

    /// OK on an ended request: Enter code again, or the first screen after a resumed join, which
    /// has no code to return to.
    fn acknowledge_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.read(cx).resumed_join().is_some() {
            self.close(window, cx);
        } else {
            self.form.update(cx, |form, cx| form.acknowledge_end(cx));
        }
    }

    fn action(
        cx: &Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> WindowAction {
        let view = cx.weak_entity();
        Rc::new(move |window, cx| {
            drop(view.update(cx, |view, cx| run(view, window, cx)));
        })
    }

    fn sheet_face(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.context.theme.read(cx).theme();
        let strings = self.context.strings.clone();
        let cancel = Self::action(cx, Self::escape);
        let form = self.form.read(cx);
        if let (CodeStep::S3Key(_), Some(key)) = (form.step(), &self.key) {
            let error = form.error().cloned();
            let can_add = !key.fields.access_key.read(cx).text().trim().is_empty()
                && !key.fields.secret_key.read(cx).text().is_empty();
            let above = error.and_then(|error| {
                crate::failure_notice::FailureNotice {
                    id: "welcome-key-failure",
                    title: None,
                    advice: None,
                    error: &error,
                    retry: None,
                }
                .element(&self.context.stack, theme, &strings, window, cx)
            });
            let words = strings.read(cx);
            let fields = key
                .fields
                .element(above, words, TextDirection::translated(words), theme, window, cx)
                .into_any_element();
            return GpuiWelcomeAddCodeS3Key {
                fields,
                can_add,
                covered,
                cancel,
                add: Self::action(cx, |view, _, cx| view.submit_key(cx)),
                theme,
                strings,
            }
            .into_any_element();
        }
        let resumed_join = form
            .resumed_join()
            .filter(|_| form.code().trim().is_empty())
            .map(|invite| SharedString::from(invite.library_name.clone()));
        GpuiWelcomeAddCodeEntering {
            code: self.code.clone(),
            resumed_join,
            error: form.error().cloned(),
            can_continue: form.can_continue(),
            covered,
            cancel,
            confirm: Self::action(cx, |view, _, cx| view.confirm(cx)),
            stack: self.context.stack.clone(),
            theme,
            strings,
        }
        .into_any_element()
    }

    fn name_step(&mut self, invite: BridgeInviteInfo, cx: &mut Context<Self>) -> AnyElement {
        let Some((name, _)) = &self.name else { return div().into_any_element() };
        let name = name.clone();
        let strings = self.context.strings.read(cx);
        let title =
            text!(strings, Localizable, "You are invited to %@", invite.library_name).into_owned();
        let join = text!(strings, Localizable, "Join").into_owned();
        let can_confirm = !name.read(cx).text().trim().is_empty();
        GpuiWelcomeNameStep {
            title: title.into(),
            title_selector: "welcome-join-title",
            name,
            confirm_id: "welcome-join-confirm",
            confirm_label: join.into(),
            can_confirm,
            progress: None,
            error: self.form.read(cx).error().cloned(),
            cancel: Self::action(cx, Self::close),
            confirm: Self::action(cx, |view, _, cx| view.join(cx)),
            stack: self.context.stack.clone(),
            theme: self.context.theme.read(cx).theme(),
            strings: self.context.strings.clone(),
        }
        .into_any_element()
    }

    fn ended(&self, inviter: Option<&str>, cx: &Context<Self>) -> AnyElement {
        let strings = self.context.strings.read(cx);
        let (title, text) = match inviter {
            Some(inviter) => (
                text!(strings, Localizable, "This invite has ended").into_owned(),
                text!(strings, Localizable, "Ask %@ for a new one.", inviter).into_owned(),
            ),
            None => (
                text!(strings, Localizable, "This code has ended").into_owned(),
                text!(strings, Localizable, "Open Add device on your other device for a new one.")
                    .into_owned(),
            ),
        };
        GpuiWelcomeEnded {
            title: title.into(),
            text: text.into(),
            ok: Self::action(cx, Self::acknowledge_end),
            theme: self.context.theme.read(cx).theme(),
            strings: self.context.strings.clone(),
        }
        .into_any_element()
    }

    fn running(&self, running: &RunningCode, cx: &Context<Self>) -> AnyElement {
        let theme = self.context.theme.read(cx).theme();
        let strings = self.context.strings.clone();
        let bootstrap = self.bootstrap.read(cx);
        let confirmation = match bootstrap.status() {
            Some(BridgeBootstrapStatus::WaitingForApproval { confirmation }) => {
                Some(confirmation.clone())
            }
            _ => None,
        };
        let stop = Self::action(cx, |view, _, cx| {
            view.form.update(cx, |form, cx| form.cancel(cx));
        });
        match (running, confirmation) {
            (RunningCode::Invite(invite), confirmation) => GpuiWelcomeJoin {
                invite: invite.clone(),
                confirmation,
                progress: self.progress.clone(),
                cancel: bootstrap.cancellable().then_some(stop),
                theme,
                strings,
            }
            .into_any_element(),
            (RunningCode::Pairing, Some(confirmation)) => {
                GpuiWelcomeAddThisDevice { confirmation, theme, strings }.into_any_element()
            }
            (RunningCode::Pairing, None) | (RunningCode::Restore, _) => GpuiWelcomeAddCodeAdding {
                progress: self.progress.clone(),
                cancel: stop,
                theme,
                strings,
            }
            .into_any_element(),
        }
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcomeAddCode<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let form = self.form.read(cx);
        let content = match form.step() {
            CodeStep::Running(running) => self.running(running, cx),
            CodeStep::InviteEnded(invite) => self.ended(Some(&invite.inviter), cx),
            CodeStep::PairingEnded => self.ended(None, cx),
            CodeStep::Name(invite) => {
                let invite = invite.clone();
                self.name_step(invite, cx)
            }
            CodeStep::Entering
            | CodeStep::Checking
            | CodeStep::S3Key(_)
            | CodeStep::JoinRequestSent
            | CodeStep::CallUnderWay
            | CodeStep::Damaged(_)
            | CodeStep::Ready => div().into_any_element(),
        };
        div().size_full().child(content)
    }
}
