use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails, text, text_direction::TextDirection, BridgeBootstrapStatus,
    BridgeError, BridgeInviteInfo, BridgeS3Credentials,
};
use bae_gpui_bae_kit_services::{
    BootstrapCodeForm, CodeStep, CodeTarget, FinishAgain, HostWiring, LibraryBootstrap,
    LibraryBootstrapHost, PreparedSetup, RestoreFinishing, RunningCode,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{
    NoticeLook, NoticeRow, PresentationId, SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiProgressContainer, GpuiS3KeyFields};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_settings_window::{GpuiWelcomeAddCodeScanning, ScanCode};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, EventEmitter, Focusable, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, Window,
};

use crate::{
    gpui_welcome_add_code_adding::GpuiWelcomeAddCodeAdding,
    gpui_welcome_add_code_entering::{CodeRequest, GpuiWelcomeAddCodeEntering},
    gpui_welcome_add_code_s3_key::GpuiWelcomeAddCodeS3Key,
    gpui_welcome_add_this_device::GpuiWelcomeAddThisDevice,
    gpui_welcome_add_this_device_ended::GpuiWelcomeAddThisDeviceEnded,
    gpui_welcome_bootstrap_status::{following_progress, GpuiWelcomeBootstrapStatus, Waiting},
    gpui_welcome_join::GpuiWelcomeJoin,
    gpui_welcome_join_ended::GpuiWelcomeJoinEnded,
    gpui_welcome_name_step::{name_editor, GpuiWelcomeNameStep},
    GpuiWelcomeContext, LibraryRestore,
};

/// How the flow starts.
pub(crate) enum AddCodeStart<H: LibraryBootstrapHost> {
    Enter,
    Scan,
    /// Look for an unfinished join, then a restore, showing nothing until one goes on.
    Resume,
    /// Restore over this computer's copy of a library.
    Restore(LibraryRestore<H>),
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
    /// Open this library again, which finishes its restore from what core kept.
    FinishAgain(String),
    Ready(Arc<P>, Option<BridgeError>),
}

struct S3Key {
    fields: GpuiS3KeyFields,
    _subscriptions: [Subscription; 2],
}

/// What the flow's step holds to take its input or show its progress.
enum StepView {
    None,
    Name { editor: Entity<TextEditor>, _events: Subscription },
    Key(S3Key),
    Progress(Entity<GpuiProgressContainer>),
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
    step_view: StepView,
    status: Entity<GpuiWelcomeBootstrapStatus<H>>,
    sheet: Option<PresentationId>,
    /// Whether the look at launch resumed a join, whose ending has no code to return to while
    /// none is typed.
    join_resumed_at_launch: bool,
    /// The restore of a library's copy that the flow is for.
    restore: Option<LibraryRestore<H>>,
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
        start: AddCodeStart<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let restore = match &start {
            AddCodeStart::Restore(restore) => Some(restore.clone()),
            AddCodeStart::Enter | AddCodeStart::Scan | AddCodeStart::Resume => None,
        };
        let target = match &restore {
            Some(restore) => CodeTarget::RestoreOver(restore.library_id().to_owned()),
            None => CodeTarget::Add,
        };
        let bootstrap = match &restore {
            Some(LibraryRestore::Finish {
                finishing: RestoreFinishing::Running(finishing),
                ..
            }) => finishing.clone(),
            Some(_) | None => cx.new(|_| LibraryBootstrap::default()),
        };
        let form = cx.new(|cx| {
            BootstrapCodeForm::new(
                wiring.host().clone(),
                bootstrap.clone(),
                target,
                context.computer.name.clone(),
                wiring.reporter().clone(),
                wiring.unanswered().clone(),
                context.feed_failed,
                cx,
            )
        });
        let strings = context.strings.read(cx);
        let options = EditorOptions {
            id: "welcome-code".into(),
            label: text!(strings, Localizable, "Restore code or invite").into_owned().into(),
            placeholder: text!(strings, Localizable, "Restore code or invite").into_owned().into(),
            input: InputKind::GroupedCode,
        };
        let entered = form.read(cx).code().to_owned();
        let code = BoxedField::editor(
            options,
            entered,
            context.strings.clone(),
            context.theme.clone(),
            window,
            cx,
        );
        code.update(cx, |code, _| code.set_escape_handler());
        let status = cx.new(|cx| {
            GpuiWelcomeBootstrapStatus::new(
                bootstrap.clone(),
                Waiting::Connecting,
                context.theme.clone(),
                context.strings.clone(),
                context.stack.clone(),
                cx,
            )
        });
        let subscriptions = vec![
            cx.subscribe_in(&code, window, |view, code, event, window, cx| match event {
                EditorEvent::Edited { .. } => {
                    let text = code.read(cx).text().to_owned();
                    view.form.update(cx, |form, cx| form.edit(text, cx));
                }
                EditorEvent::Escaped => view.close(window, cx),
                EditorEvent::Submitted | EditorEvent::Blurred => {}
            }),
            cx.observe_in(&form, window, |view, _, window, cx| view.sync(window, cx)),
            cx.subscribe_in(&form, window, |view, _, setup: &PreparedSetup<_>, window, cx| {
                view.withdraw_sheet(window, cx);
                cx.emit(AddCodeEvent::Ready(setup.library.clone(), setup.warning.clone()));
            }),
            cx.subscribe(&form, |view, _, _: &FinishAgain, cx| {
                let restore = view.restore.as_ref().expect("only a finishing is tried again");
                cx.emit(AddCodeEvent::FinishAgain(restore.library_id().to_owned()));
            }),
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
            step_view: StepView::None,
            status,
            sheet: None,
            join_resumed_at_launch: false,
            restore,
            scanning,
            looking,
            _subscriptions: subscriptions,
        };
        match start {
            AddCodeStart::Scan => view.open_scanner(window, cx),
            AddCodeStart::Resume => view.form.update(cx, |form, cx| form.resume_unfinished(cx)),
            AddCodeStart::Restore(LibraryRestore::Finish { finishing, .. }) => {
                view.form.update(cx, |form, cx| match finishing {
                    RestoreFinishing::Running(_) => form.show_finishing(cx),
                    RestoreFinishing::Stopped(error) => form.show_stopped_finishing(error, cx),
                });
            }
            AddCodeStart::Enter | AddCodeStart::Restore(LibraryRestore::Over { .. }) => {}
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
        if let Some(shown) = &mut self.looking {
            let form = self.form.read(cx);
            if !matches!(form.step(), CodeStep::Running(_)) {
                // The look changes the screen only when it finds something or fails.
                let found = UnfinishedSetupShown {
                    unreadable: match form.step() {
                        CodeStep::Damaged(library_id) => Some(library_id.clone()),
                        _ => None,
                    },
                    // The unreadable installation has its own row, and the form logs why.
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
            self.join_resumed_at_launch =
                matches!(self.form.read(cx).step(), CodeStep::Running(RunningCode::Invite(_)));
        }
        match self.form.read(cx).step() {
            CodeStep::Running(_) => {
                self.withdraw_sheet(window, cx);
                self.follow_steps(cx);
            }
            CodeStep::Name(_) => {
                self.withdraw_sheet(window, cx);
                self.ask_name(window, cx);
            }
            CodeStep::InviteEnded(_) | CodeStep::PairingEnded => {
                self.withdraw_sheet(window, cx);
                self.step_view = StepView::None;
            }
            CodeStep::S3Key(_) => {
                self.present_sheet(window, cx);
                self.ask_key(window, cx);
            }
            // The app opens the library, and the last step's view stays until it does.
            CodeStep::Ready => self.withdraw_sheet(window, cx),
            CodeStep::Entering | CodeStep::Checking | CodeStep::Damaged(_) => {
                let left = std::mem::replace(&mut self.step_view, StepView::None);
                let returned = matches!(left, StepView::Key(_) | StepView::Progress(_));
                let entered = self.form.read(cx).code().to_owned();
                self.code.update(cx, |code, cx| code.set_text(entered, window, cx));
                if !self.scanning {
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
        if matches!(self.step_view, StepView::Progress(_)) {
            return;
        }
        let status = self.status.clone();
        let strings = self.context.strings.clone();
        let theme = self.context.theme.clone();
        let progress = following_progress(&self.bootstrap, status, strings, theme, cx);
        self.step_view = progress.map_or(StepView::None, StepView::Progress);
    }

    fn ask_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.step_view, StepView::Name { .. }) {
            return;
        }
        let theme = self.context.theme.clone();
        let name = name_editor("welcome-name", theme, &self.context.strings, window, cx);
        let events = cx.subscribe_in(&name, window, |view, _, event, window, cx| match event {
            EditorEvent::Edited { .. } => cx.notify(),
            EditorEvent::Escaped => view.close(window, cx),
            EditorEvent::Submitted | EditorEvent::Blurred => {}
        });
        self.step_view = StepView::Name { editor: name, _events: events };
    }

    fn ask_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.step_view, StepView::Key(_)) {
            return;
        }
        let theme = self.context.theme.clone();
        let strings = &self.context.strings;
        let fields = GpuiS3KeyFields::new(String::new(), String::new(), strings, theme, window, cx);
        let subscriptions = [&fields.access_key, &fields.secret_key].map(|editor| {
            editor.update(cx, |editor, _| editor.set_escape_handler());
            cx.subscribe_in(editor, window, |view, _, event, window, cx| match event {
                EditorEvent::Edited { .. } => cx.notify(),
                EditorEvent::Escaped => view.escape(window, cx),
                EditorEvent::Submitted | EditorEvent::Blurred => {}
            })
        });
        self.step_view = StepView::Key(S3Key { fields, _subscriptions: subscriptions });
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
            view.update_unless_released(cx, |view, cx| view.escape(window, cx));
        });
        let focus = self.code.focus_handle(cx);
        let request =
            SheetRequest { face, focus, cancel: Some(cancel), scrim: true, independent: false };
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
                view.update_unless_released(cx, |view, cx| {
                    view.scanning = false;
                    view.sync(window, cx);
                });
            }
        });
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            view.update_unless_released(cx, |view, cx| {
                // Leaving the scanner keeps a restore on its sheet.
                if view.restore.is_some() {
                    view.scanning = false;
                    view.sync(window, cx);
                } else {
                    view.close(window, cx);
                }
            });
        });
        let scan = ScanCode {
            camera: self.context.computer.scanner_camera.clone(),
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
        self.form.update(cx, |form, cx| form.confirm(cx));
    }

    fn submit_key(&mut self, cx: &mut Context<Self>) {
        let StepView::Key(key) = &self.step_view else { return };
        let credentials = BridgeS3Credentials {
            access_key_id: key.fields.access_key.read(cx).text().to_owned(),
            secret_access_key: key.fields.secret_key.read(cx).text().to_owned(),
        };
        self.form.update(cx, |form, cx| form.submit_key(credentials, cx));
    }

    fn join(&mut self, cx: &mut Context<Self>) {
        let StepView::Name { editor: name, .. } = &self.step_view else { return };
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

    /// OK on an ended request: Enter code again, or the first screen after the join resumed at
    /// launch, which has no code to return to. A pairing was asked for with a code.
    fn acknowledge_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.form.read(cx);
        let resumed = self.join_resumed_at_launch
            && matches!(form.step(), CodeStep::InviteEnded(_))
            && form.code().is_empty();
        if resumed {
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
            view.update_unless_released(cx, |view, cx| run(view, window, cx));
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
        if let (CodeStep::S3Key(_), StepView::Key(key)) = (form.step(), &self.step_view) {
            let error = form.error().cloned();
            let can_add = !key.fields.access_key.read(cx).text().trim().is_empty()
                && !key.fields.secret_key.read(cx).text().is_empty();
            let above = error.and_then(|error| {
                crate::failure_notice::FailureNotice {
                    id: "welcome-key-failure",
                    title: None,
                    error: &error,
                    button: None,
                    look: NoticeLook::Quiet(NoticeRow::default()),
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
        let request = match &self.restore {
            None => CodeRequest::Add,
            Some(restore) => {
                let scan = Self::action(cx, |view, window, cx| {
                    view.scanning = true;
                    view.withdraw_sheet(window, cx);
                    view.open_scanner(window, cx);
                });
                match restore {
                    LibraryRestore::Over { warning, .. } => {
                        CodeRequest::RestoreOver { warning: warning.clone(), scan }
                    }
                    LibraryRestore::Finish { .. } => CodeRequest::FinishRestore { scan },
                }
            }
        };
        GpuiWelcomeAddCodeEntering {
            request,
            code: self.code.clone(),
            resumed_join,
            error: form.error().cloned(),
            unreached: form.unreached(),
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
        let StepView::Name { editor: name, .. } = &self.step_view else {
            return div().into_any_element();
        };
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
            can_cancel: true,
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

    fn join_ended(&self, inviter: String, cx: &Context<Self>) -> AnyElement {
        GpuiWelcomeJoinEnded {
            inviter,
            ok: Self::action(cx, Self::acknowledge_end),
            theme: self.context.theme.read(cx).theme(),
            strings: self.context.strings.clone(),
        }
        .into_any_element()
    }

    fn pairing_ended(&self, cx: &Context<Self>) -> AnyElement {
        GpuiWelcomeAddThisDeviceEnded {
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
        let progress = match &self.step_view {
            StepView::Progress(progress) => Some(progress.clone()),
            StepView::None | StepView::Name { .. } | StepView::Key(_) => None,
        };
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
                progress,
                unanswered: bootstrap.unanswered(),
                cancel: bootstrap.cancellable().then_some(stop),
                theme,
                strings,
            }
            .into_any_element(),
            (RunningCode::Pairing, Some(confirmation)) => {
                GpuiWelcomeAddThisDevice { confirmation, theme, strings }.into_any_element()
            }
            (RunningCode::Pairing, None) | (RunningCode::Restore, _) => GpuiWelcomeAddCodeAdding {
                progress,
                cancel: bootstrap.cancellable().then_some(stop),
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
            CodeStep::InviteEnded(invite) => self.join_ended(invite.inviter.clone(), cx),
            CodeStep::PairingEnded => self.pairing_ended(cx),
            CodeStep::Name(invite) => {
                let invite = invite.clone();
                self.name_step(invite, cx)
            }
            CodeStep::Entering
            | CodeStep::Checking
            | CodeStep::S3Key(_)
            | CodeStep::Damaged(_)
            | CodeStep::Ready => div().into_any_element(),
        };
        div().size_full().child(content)
    }
}
