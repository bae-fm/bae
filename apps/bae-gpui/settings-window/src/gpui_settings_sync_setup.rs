//! The sheet that sets up a library's cloud home: the person chooses a provider, signs in and
//! chooses a folder or fills S3's form, watches the setup run, and takes the restore code.

use std::{
    future::Future,
    mem,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, DisplayName, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme, ThemeSpace},
    BridgeCloudProvider, BridgeError, BridgeSaveSyncConfig, BridgeStorageLocation,
    BridgeStorageSetup, BridgeStorageSetupProgress, BridgeStorageSetupStep,
};
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_services::{
    RestoreCodeReveal, S3SetupFields, StorageFolderBrowser, StorageFolderWork, StorageSetupEnd,
    StorageSetupRunner, Sync as LibrarySync,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, focus, view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, EntitySheet, GpuiButton, GpuiSpinner,
    MotionSettings, Presentations, WindowAction,
};
use bae_gpui_components::{
    BoxRow, GpuiBox, GpuiNote, GpuiProgress, GpuiProgressContainer, GpuiProgressTrack, GpuiRadio,
    GpuiRestoreCode, GpuiSheet, GpuiSheetFooter, ProgressFill, ProgressLook, ProgressStep,
    SheetHeading, SheetLayout, StepLabel,
};
use bae_gpui_services::{
    cloud_sync_setup::CloudSyncSetup,
    restore_code_printing::{RestoreCodePrintAnswer, RestoreCodePrintError},
    ui_store::UiStore,
};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, Render, SharedString,
    StyleRefinement, Styled, Subscription, Task, WeakEntity, Window,
};

use crate::{gpui_invite_parts::sheet_failure, GpuiFolderPicker, GpuiS3Form};

const WIDTH: Pixels = px(460.);
/// How long a change of step takes to fade from the old step to the new one.
const FADE: Duration = Duration::from_millis(150);

/// Prints the restore code's page for a library stored at the location.
pub type PrintRestoreCode = Rc<
    dyn Fn(
        &str,
        &BridgeStorageLocation,
        &mut Window,
        &mut App,
    ) -> Task<Result<RestoreCodePrintAnswer, RestoreCodePrintError>>,
>;

/// Prints the restore code's page for a library stored at `location`, and says in the window why
/// it did not print. Dropping the task drops the print dialog's request.
pub(crate) fn print_restore_code(
    print: &PrintRestoreCode,
    code: &str,
    location: &BridgeStorageLocation,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let printed = print(code, location, window, cx);
    let window = window.window_handle().window_id();
    cx.spawn(async move |cx| {
        let Err(failure) = printed.await else { return };
        cx.update(|cx| {
            let line = failure.message(strings.read(cx)).into_owned();
            ui.update(cx, |ui, cx| ui.show_error(window, DisplayError::new(line), None, cx));
        });
    })
}

/// Opens in `stack` the causes of `error` under `title`, for a press that shows only for a
/// failure with causes. `operation` names the press in the report of one with none.
pub(crate) fn open_error_details(
    operation: &'static str,
    error: &DisplayError,
    title: SharedString,
    stack: WeakEntity<Presentations>,
    strings: &Entity<Strings>,
    reporter: &BugReports,
    window: &mut Window,
    cx: &mut App,
) {
    match error_details_opener(error, title, None, stack, strings) {
        Some(open) => open(window, cx),
        None => {
            let bug = AppBug::with_local_detail("The failure has no causes to show", &error.line);
            reporter.report(operation, bug);
        }
    }
}

/// What the setup sheet takes from the window that opens it.
pub struct SyncSetupParts<S, C> {
    /// Sets up S3 storage, follows and cancels a run, and makes the restore code.
    sync: Arc<S>,
    /// Signs in to a provider, lists its folders and connects the chosen one.
    calls: Arc<C>,
    /// The providers the person chooses from, in the order shown.
    providers: Vec<BridgeCloudProvider>,
    print: PrintRestoreCode,
    /// The window's stack, which keeps the sheets it shows.
    stack: WeakEntity<Presentations>,
    /// Says in the window's alert why the restore code did not print.
    ui: Entity<UiStore>,
    /// The restore code of the last step, which the Sync page shows after it.
    reveal: Entity<RestoreCodeReveal>,
    /// Hears a setup whose steps could not be read.
    reporter: BugReports,
    unanswered: UnansweredCount,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl<S, C> SyncSetupParts<S, C> {
    pub fn new(
        sync: Arc<S>,
        calls: Arc<C>,
        providers: Vec<BridgeCloudProvider>,
        print: PrintRestoreCode,
        stack: WeakEntity<Presentations>,
        ui: Entity<UiStore>,
        reveal: Entity<RestoreCodeReveal>,
        reporter: BugReports,
        unanswered: UnansweredCount,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self {
            sync,
            calls,
            providers,
            print,
            stack,
            ui,
            reveal,
            reporter,
            unanswered,
            theme,
            strings,
        }
    }
}

/// What a step of the sheet shows.
enum Step {
    /// The providers, one of which the person chose.
    Providers { radios: Vec<FocusHandle> },
    /// Dropbox's or OneDrive's sign-in and folder choice.
    Folder {
        picker: Entity<GpuiFolderPicker>,
        browser: Entity<StorageFolderBrowser>,
        /// Why the last setup of a folder failed, unless the picker says it.
        failure: Option<BridgeError>,
        _changes: [Subscription; 2],
    },
    /// S3's form.
    S3 { form: Entity<GpuiS3Form> },
    /// The storage is connected: the restore code.
    RestoreCode { code: Entity<GpuiRestoreCode>, stored: BridgeStorageLocation },
}

/// The focus of each control a page draws itself.
struct Focuses {
    cancel: FocusHandle,
    primary: FocusHandle,
    new_folder: FocusHandle,
    look_again: FocusHandle,
    details: FocusHandle,
}

/// Whether the running setup can be cancelled.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RunCancel {
    Offered,
    /// The person cancelled it, and core is undoing it.
    Undoing,
    /// It is past its point of no return.
    Past,
}

/// A running setup, which stands in place of the step's fields.
struct Connecting {
    progress: Entity<GpuiProgressContainer>,
    cancel: RunCancel,
}

struct Page {
    /// Tells the elements of one page from those of the page that fades out.
    number: usize,
    step: Step,
    connecting: Option<Connecting>,
    focus: Focuses,
}

/// The page that fades out under the current one.
struct Leaving {
    page: Page,
    began: Instant,
}

/// The sheet where a person sets up their library's cloud home.
pub struct GpuiSettingsSyncSetup<S: LibrarySync, C> {
    parts: SyncSetupParts<S, C>,
    /// Hears Done on the restore code.
    done: WindowAction,
    /// The provider chosen in the list, whose steps follow.
    choice: BridgeCloudProvider,
    page: Page,
    leaving: Option<Leaving>,
    /// How many pages the sheet has made.
    pages: usize,
    run: Entity<StorageSetupRunner>,
    presented: Option<EntitySheet>,
    /// The print dialog's request, which closing the sheet or its window drops.
    printing: Task<()>,
    _subscriptions: [Subscription; 4],
}

impl<S, C> GpuiSettingsSyncSetup<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    /// Show the sheet over the window of `parts.stack`. `done` hears the person finish setup.
    pub fn open(
        parts: SyncSetupParts<S, C>,
        done: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        // A released stack has closed with its window.
        let Some(stack) = parts.stack.upgrade() else { return };
        let sheet = cx.new(|cx| Self::new(parts, Rc::new(done), window, cx));
        let focus = sheet.read(cx).initial_focus(cx);
        let presented =
            EntitySheet::open(&stack, &sheet, focus, Self::face, Self::escape, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    fn new(
        parts: SyncSetupParts<S, C>,
        done: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let run = cx.new(|_| StorageSetupRunner::default());
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe_in(&run, window, |sheet, _, window, cx| sheet.run_changed(window, cx)),
            cx.subscribe_in(&run, window, |sheet, _, end, window, cx| {
                sheet.run_ended(end, window, cx)
            }),
        ];
        let choice = parts.providers.first().cloned().expect("setup offers a provider");
        let mut sheet = Self {
            parts,
            done,
            choice,
            page: Page {
                number: 0,
                step: Step::Providers { radios: Vec::new() },
                connecting: None,
                focus: Self::focuses(cx),
            },
            leaving: None,
            pages: 0,
            run,
            presented: None,
            printing: Task::ready(()),
            _subscriptions: subscriptions,
        };
        // A build with one provider has no list and starts on the provider's own step.
        sheet.page.step = if sheet.parts.providers.len() == 1 {
            sheet.provider_step(window, cx)
        } else {
            Self::providers_step(&sheet.parts.providers, cx)
        };
        sheet
    }

    fn focuses(cx: &mut Context<Self>) -> Focuses {
        Focuses {
            cancel: cx.focus_handle().tab_stop(true),
            primary: cx.focus_handle().tab_stop(true),
            new_folder: cx.focus_handle().tab_stop(true),
            look_again: cx.focus_handle().tab_stop(true),
            details: cx.focus_handle(),
        }
    }

    fn providers_step(providers: &[BridgeCloudProvider], cx: &mut Context<Self>) -> Step {
        let radios = providers.iter().map(|_| cx.focus_handle().tab_stop(true)).collect();
        Step::Providers { radios }
    }

    /// The chosen provider's own step: S3's form, or the folder choice, which signs in as it
    /// opens.
    fn provider_step(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Step {
        let sheet = cx.weak_entity();
        let SyncSetupParts { theme, strings, stack, unanswered, calls, .. } = &self.parts;
        if self.choice == BridgeCloudProvider::S3 {
            let set_up = sheet.clone();
            let form = cx.new(|cx| {
                GpuiS3Form::new(
                    S3SetupFields::default(),
                    Rc::new(move |config, window, cx| {
                        // A released sheet has closed.
                        set_up.update_unless_released(cx, |sheet, cx| {
                            sheet.set_up_s3(config, window, cx)
                        });
                    }),
                    Rc::new(move |window, cx| {
                        sheet.update_unless_released(cx, |sheet, cx| sheet.cancel(window, cx));
                    }),
                    stack.clone(),
                    theme.clone(),
                    strings.clone(),
                    window,
                    cx,
                )
            });
            return Step::S3 { form };
        }
        let browser = calls
            .clone()
            .folder_browser(self.choice.clone(), unanswered.clone())
            .expect("setup offers the providers this build signs in to");
        let browser = cx.new(|_| browser);
        let picker = cx.new(|cx| {
            GpuiFolderPicker::new(
                browser.clone(),
                stack.clone(),
                theme.clone(),
                strings.clone(),
                window,
                cx,
            )
        });
        let mut naming = false;
        let changes = [
            // While a call runs the step draws Cancel alone, and the control that had the keys
            // leaves with the folders, so Cancel takes them.
            // A call of the picker's is later than the setup that failed, whose failure goes.
            cx.observe_in(&browser, window, |sheet, browser, window, cx| {
                if browser.read(cx).working().is_some() {
                    if let Step::Folder { browser: shown, failure, .. } = &mut sheet.page.step {
                        if *shown == browser {
                            *failure = None;
                            window.focus(&sheet.page.focus.cancel, cx);
                        }
                    }
                }
                cx.notify();
            }),
            // The picker draws its own changes. The sheet's buttons follow whether a folder is
            // being named.
            cx.observe(&picker, move |_, picker, cx| {
                if mem::replace(&mut naming, picker.read(cx).is_naming()) != naming {
                    cx.notify();
                }
            }),
        ];
        browser.update(cx, |browser, cx| browser.sign_in(cx));
        Step::Folder { picker, browser, failure: None, _changes: changes }
    }

    /// Where the keys go when the sheet shows its current page.
    fn initial_focus(&self, cx: &App) -> FocusHandle {
        match &self.page.step {
            Step::Providers { radios } => {
                let chosen = self.parts.providers.iter().position(|p| *p == self.choice);
                radios[chosen.expect("the choice is one of the providers")].clone()
            }
            Step::Folder { .. } => self.page.focus.cancel.clone(),
            Step::S3 { form } => form.focus_handle(cx),
            Step::RestoreCode { .. } => self.page.focus.primary.clone(),
        }
    }

    /// Show `step`, fading from the page the sheet showed to it.
    fn show(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        self.pages += 1;
        let page = Page { number: self.pages, step, connecting: None, focus: Self::focuses(cx) };
        let old = mem::replace(&mut self.page, page);
        if let Step::Folder { picker, .. } = &old.step {
            picker.update(cx, |picker, _| picker.leave());
        }
        let still = MotionSettings::holds_still(window, cx);
        self.leaving =
            (!still).then(|| Leaving { page: old, began: cx.background_executor().now() });
        window.focus(&self.initial_focus(cx), cx);
        cx.notify();
    }

    fn choose(&mut self, provider: BridgeCloudProvider, cx: &mut Context<Self>) {
        self.choice = provider;
        cx.notify();
    }

    fn continue_to_provider(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let step = self.provider_step(window, cx);
        self.show(step, window, cx);
    }

    /// The step's Cancel: stop the setup that runs, or go back to the providers, or close the
    /// sheet where the build has no list of them.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page.connecting.is_some() {
            self.run.update(cx, |run, cx| run.cancel(cx));
        } else if matches!(self.page.step, Step::Providers { .. })
            || self.parts.providers.len() == 1
        {
            self.close(window, cx);
        } else {
            let step = Self::providers_step(&self.parts.providers, cx);
            self.show(step, window, cx);
        }
    }

    /// Escape does what the step's Cancel does. The restore code's screen has none.
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.page.step, Step::RestoreCode { .. }) {
            self.cancel(window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run.update(cx, |run, cx| run.leave(cx));
        // The page after the sheet shows the code masked.
        if let Step::RestoreCode { .. } = &self.page.step {
            self.parts.reveal.update(cx, |reveal, cx| reveal.hide(cx));
        }
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        (self.done)(window, cx);
    }

    fn connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Step::Folder { browser, failure, .. } = &mut self.page.step else { return };
        let Some(target) = browser.read(cx).target().cloned() else { return };
        *failure = None;
        browser.update(cx, |browser, cx| browser.clear_problem(cx));
        let calls = self.parts.calls.clone();
        let operation = move |run| calls.connect(target.location, run);
        self.start(Some(target.name), operation, window, cx);
    }

    fn set_up_s3(
        &mut self,
        config: BridgeSaveSyncConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sync = self.parts.sync.clone();
        self.start(None, move |run| sync.save_sync_config(config, run), window, cx);
    }

    /// Run `operation` as the sheet's setup and show its steps. `folder` is the chosen folder,
    /// which the check of it names.
    fn start<Operation>(
        &mut self,
        folder: Option<String>,
        operation: impl FnOnce(Arc<S::Run>) -> Operation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) where
        Operation: Future<Output = Result<BridgeStorageSetup, BridgeError>> + 'static,
    {
        let (sync, cancel) = (self.parts.sync.clone(), self.parts.sync.clone());
        let unanswered = self.parts.unanswered.clone();
        let reporter = self.parts.reporter.clone();
        let read_failed = move |error: BridgeError| {
            let bug = AppBug::of_error("Following the storage setup failed", &error);
            reporter.report("Follow a storage setup", bug);
        };
        self.run.update(cx, |run, cx| {
            run.run(
                move || sync.follow_storage_setup(),
                operation,
                move || cancel.cancel_storage_setup(),
                &unanswered,
                read_failed,
                cx,
            )
        });
        // A step shows its fields only while no setup runs, so `run` started this one.
        let steps = self.run.read(cx).steps(cx).expect("the setup just started has its steps");
        let (strings, theme) = (self.parts.strings.clone(), self.parts.theme.clone());
        let progress = cx.new(|cx| {
            let idle = |_: &Strings, _: &App| div().into_any_element();
            GpuiProgressContainer::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        let step = move |step: Option<&BridgeStorageSetupProgress>| {
            step.map(|step| setup_step(step, folder.as_deref()))
        };
        GpuiProgressContainer::follow_values(&progress, &steps, step, cx);
        self.page.connecting = Some(Connecting { progress, cancel: RunCancel::Offered });
        window.focus(&self.page.focus.cancel, cx);
        cx.notify();
    }

    fn run_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(connecting) = &mut self.page.connecting else { return };
        let run = self.run.read(cx);
        if run.is_running() {
            let cancel = if run.is_cancelling() {
                RunCancel::Undoing
            } else if run.cancel_offered(cx) {
                RunCancel::Offered
            } else {
                RunCancel::Past
            };
            if mem::replace(&mut connecting.cancel, cancel) != cancel {
                cx.notify();
            }
        } else {
            // A cancelled run ends with nothing to say: the step's fields come back.
            self.page.connecting = None;
            window.focus(&self.initial_focus(cx), cx);
            cx.notify();
        }
    }

    fn run_ended(&mut self, end: &StorageSetupEnd, window: &mut Window, cx: &mut Context<Self>) {
        match end {
            // The setup's step stays as it is while it fades out.
            StorageSetupEnd::Connected(setup) => {
                let step = self.restore_code_step(setup.location.clone(), cx);
                self.show(step, window, cx);
            }
            StorageSetupEnd::Failed(error) => {
                self.page.connecting = None;
                match &mut self.page.step {
                    Step::S3 { form } => form.update(cx, |form, cx| form.refuse(error, cx)),
                    Step::Folder { browser, failure, .. } => {
                        if !browser.update(cx, |browser, cx| browser.place(error, cx)) {
                            *failure = Some(error.clone());
                        }
                    }
                    Step::Providers { .. } | Step::RestoreCode { .. } => {
                        unreachable!("only a provider's step runs a setup")
                    }
                }
                window.focus(&self.initial_focus(cx), cx);
                cx.notify();
            }
        }
    }

    fn restore_code_step(&mut self, stored: BridgeStorageLocation, cx: &mut Context<Self>) -> Step {
        let SyncSetupParts { sync, unanswered, theme, strings, stack, reveal, .. } = &self.parts;
        reveal.update(cx, |reveal, cx| reveal.open(sync.clone(), unanswered, cx));
        let title = text!(strings.read(cx), Localizable, "Restore code").into_owned();
        let needs_s3_key = matches!(stored, BridgeStorageLocation::S3 { .. });
        let (stack, words) = (stack.clone(), strings.clone());
        let reporter = self.parts.reporter.clone();
        let sheet = cx.weak_entity();
        let code = cx.new(|cx| {
            let mut code = GpuiRestoreCode::new(
                reveal.clone(),
                strings.clone(),
                theme.clone(),
                move |code, window, cx| {
                    // A released sheet has closed.
                    sheet.update_unless_released(cx, |sheet, cx| sheet.print(code, window, cx));
                },
                move |error: &DisplayError, window, cx| {
                    open_error_details(
                        "Open the restore code failure's details",
                        error,
                        error.line.clone().into(),
                        stack.clone(),
                        &words,
                        &reporter,
                        window,
                        cx,
                    )
                },
                cx,
            );
            code.title = Some(title.into());
            code.needs_s3_key = needs_s3_key;
            code
        });
        Step::RestoreCode { code, stored }
    }

    /// Print the restore code's page, and say in the window why it did not print.
    fn print(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Step::RestoreCode { stored, .. } = &self.page.step else { return };
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        self.printing =
            print_restore_code(&self.parts.print, code, stored, ui, strings, window, cx);
    }

    fn title(&self, page: &Page, strings: &Strings) -> SharedString {
        let title = match page.step {
            Step::Providers { .. } => text!(strings, Localizable, "Set up sync"),
            _ => {
                let provider = self.choice.display_name(strings).into_owned();
                text!(strings, Localizable, "Set up sync: %@", provider)
            }
        };
        title.into_owned().into()
    }

    /// The sheet's frame around the pages, which the sheet draws as a view.
    fn face(&self, sheet: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Headed {
                name: self.title(&self.page, self.parts.strings.read(cx)),
            },
            content: sheet.clone().into_any_element(),
            footer: None,
            theme: self.parts.theme.read(cx).theme(),
            dimmed: covered,
        }
        .into_any_element()
    }

    /// A page: its heading over its step.
    fn page_element(&self, page: &Page, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let message = matches!(page.step, Step::Providers { .. })
            .then(|| text!(strings, Core, "ui.gpui.sync_setup.choose_home").into_owned().into());
        let heading = SheetHeading { title: self.title(page, strings), message };
        let heading = heading.element(theme, cx);
        let body = match (&page.connecting, &page.step) {
            (Some(connecting), _) => self.connecting_step(page, connecting, theme, cx),
            (None, Step::Providers { radios }) => {
                self.providers_list(page, radios, theme, window, cx)
            }
            (None, Step::S3 { form }) => vec![form.clone().into_any_element()],
            (None, Step::Folder { picker, browser, failure, .. }) => {
                self.folder_step(page, picker, browser, failure.as_ref(), theme, window, cx)
            }
            (None, Step::RestoreCode { code, .. }) => {
                let strings = self.parts.strings.read(cx);
                let label = text!(strings, Localizable, "Done").into_owned().into();
                let done = self.primary(page, "sync-setup-done", label, true, Self::finish, cx);
                // The code's section keeps a section's space under the sheet's heading.
                let code = div().mt(ThemeSpace::GROUP + ThemeSpace::LINE).child(code.clone());
                vec![code.into_any_element(), footer(Vec::new(), vec![done]).into_any_element()]
            }
        };
        div()
            .id(("sync-setup-page", page.number))
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(heading)
            .children(body)
            .into_any_element()
    }

    fn providers_list(
        &self,
        page: &Page,
        radios: &[FocusHandle],
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let strings = self.parts.strings.read(cx);
        let sheet = cx.weak_entity();
        let rows = self
            .parts
            .providers
            .iter()
            .zip(radios)
            .map(|(provider, focus)| {
                let (id, summary) = provider_row(provider, strings);
                let name = provider.display_name(strings).into_owned();
                let (sheet, chosen) = (sheet.clone(), provider.clone());
                BoxRow::Control(GpuiRadio::element(
                    Control::new(id, name, focus),
                    Some(&summary),
                    *provider == self.choice,
                    theme,
                    move |_, cx| {
                        let chosen = chosen.clone();
                        sheet.update_unless_released(cx, |sheet, cx| sheet.choose(chosen, cx));
                    },
                    cx,
                ))
            })
            .collect();
        let continue_label = text!(strings, Localizable, "Continue").into_owned().into();
        let providers = GpuiBox { rows, empty: None }.element(theme, strings, window, cx);
        let buttons = vec![
            self.cancel_button(page, true, theme, cx),
            self.primary(
                page,
                "sync-setup-continue",
                continue_label,
                true,
                Self::continue_to_provider,
                cx,
            ),
        ];
        vec![providers.into_any_element(), footer(Vec::new(), buttons).into_any_element()]
    }

    fn folder_step(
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

    /// The running setup: its steps, or its cancel under way, over Cancel.
    fn connecting_step(
        &self,
        page: &Page,
        connecting: &Connecting,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let line = if connecting.cancel == RunCancel::Undoing {
            let strings = self.parts.strings.read(cx);
            GpuiSpinner::new(text!(strings, Localizable, "Cancelling…"), theme).into_any_element()
        } else {
            AnyView::from(connecting.progress.clone())
                .cached(StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height()))
                .into_any_element()
        };
        let mut body = vec![line];
        if connecting.cancel != RunCancel::Past {
            let offered = connecting.cancel == RunCancel::Offered;
            let cancel = self.cancel_button(page, offered, theme, cx);
            body.push(footer(Vec::new(), vec![cancel]).into_any_element());
        }
        body
    }

    fn cancel_button(
        &self,
        page: &Page,
        enabled: bool,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.parts.strings.read(cx);
        let label = text!(strings, Localizable, "Cancel").into_owned();
        let sheet = cx.weak_entity();
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new("sync-setup-cancel", label, &page.focus.cancel).enabled(enabled),
                theme,
                ButtonAction::Press,
                move |window, cx| {
                    // A released sheet has closed.
                    sheet.update_unless_released(cx, |sheet, cx| sheet.cancel(window, cx));
                },
                cx,
            )
            .into_any_element()
    }

    /// The page's one primary button.
    fn primary(
        &self,
        page: &Page,
        id: &'static str,
        label: SharedString,
        enabled: bool,
        press: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let sheet = cx.weak_entity();
        GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new(id, label, &page.focus.primary).enabled(enabled),
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    sheet.update_unless_released(cx, |sheet, cx| press(sheet, window, cx));
                },
                cx,
            )
            .into_any_element()
    }
}

impl<S, C> Render for GpuiSettingsSyncSetup<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let now = cx.background_executor().now();
        if self.leaving.as_ref().is_some_and(|leaving| now - leaving.began >= FADE) {
            self.leaving = None;
        }
        let page = self.page_element(&self.page, window, cx);
        let fade = self.leaving.as_ref().map(|leaving| {
            let shown = (now - leaving.began).as_secs_f32() / FADE.as_secs_f32();
            (shown, self.page_element(&leaving.page, window, cx))
        });
        let color = self.parts.theme.read(cx).theme().color(GpuiThemeColor::TEXT_PRIMARY);
        let Some((shown, old)) = fade else {
            return div().w_full().text_color(color).child(page);
        };
        window.request_animation_frame();
        div()
            .relative()
            .w_full()
            .overflow_hidden()
            .text_color(color)
            // The old page takes no key, and the new one over it takes the pointer.
            .child(
                focus::leaving(div())
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .opacity(1. - shown)
                    .child(old),
            )
            .child(div().relative().w_full().occlude().opacity(shown).child(page))
    }
}

fn footer(leading: Vec<AnyElement>, trailing: Vec<AnyElement>) -> GpuiSheetFooter {
    GpuiSheetFooter { leading, trailing }
}

/// The row of `provider` in the list: its control's id and what the provider is.
fn provider_row(provider: &BridgeCloudProvider, strings: &Strings) -> (&'static str, String) {
    let (id, summary) = match provider {
        BridgeCloudProvider::Dropbox => {
            ("sync-setup-dropbox", text!(strings, Localizable, "A shared folder in your Dropbox."))
        }
        BridgeCloudProvider::OneDrive => {
            ("sync-setup-onedrive", text!(strings, Localizable, "A folder in your OneDrive."))
        }
        BridgeCloudProvider::S3 => {
            ("sync-setup-s3", text!(strings, Localizable, "S3 storage you manage."))
        }
        BridgeCloudProvider::CloudKit => unreachable!("these desktops offer no iCloud"),
        BridgeCloudProvider::OwnComputer => {
            unreachable!("the list of what this build sets up leaves it out")
        }
    };
    (id, summary.into_owned())
}

/// What the sheet shows of `step`: core's words for it, or that the chosen `folder` is checked.
fn setup_step(step: &BridgeStorageSetupProgress, folder: Option<&str>) -> ProgressStep {
    let mut shown = ProgressStep::setup(step);
    if let (BridgeStorageSetupStep::CheckingLocation, Some(folder)) = (&step.step, folder) {
        shown.label = StepLabel::CheckingFolder(folder.to_owned());
    }
    shown
}
