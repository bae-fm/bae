use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::LibraryStateWords,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeError, BridgeLibrary, BridgeLibraryState, BridgeMessage, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::{
    HostWiring, LaunchProblems, LibraryBootstrapHost, LibraryRemovalProgress, LibraryRemovals,
    RestoreFinishing, WelcomeListings,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, AlertAnswer, AlertButtonRole, AlertRequest, FloatingLogo, LogoSlot,
    PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiProgressContainer, GpuiProgressRing, ProgressLook};
use bae_gpui_services::{load_error::LoadError, this_computer::ThisComputer};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, EventEmitter, IntoElement,
    ParentElement, Render, StyleRefinement, Styled, Subscription, WeakEntity, Window,
};

use crate::{
    gpui_welcome_add_code::{AddCodeEvent, AddCodeStart, GpuiWelcomeAddCode},
    gpui_welcome_create::{CreateEvent, GpuiWelcomeCreate},
    gpui_welcome_library_details::GpuiWelcomeLibraryDetails,
    library_removal_alerts, GpuiWelcomeHome, RowRemoval, UnfinishedRemovalShown, WelcomeChoice,
};

/// A restore of this computer's copy of a library, whose code the welcome screen asks for at
/// once.
pub enum LibraryRestore<H: LibraryBootstrapHost> {
    /// Restore over the library's copy with the person's current restore code. The sheet says
    /// `warning`, what the restore does to the copy.
    Over { library_id: String, warning: BridgeMessage },
    /// Finish a restore that stopped partway, which the app's open of the library runs.
    Finish { library_id: String, finishing: RestoreFinishing<H> },
}

impl<H: LibraryBootstrapHost> LibraryRestore<H> {
    pub(crate) fn library_id(&self) -> &str {
        match self {
            Self::Over { library_id, .. } | Self::Finish { library_id, .. } => library_id,
        }
    }
}

impl<H: LibraryBootstrapHost> Clone for LibraryRestore<H> {
    fn clone(&self) -> Self {
        match self {
            Self::Over { library_id, warning } => {
                Self::Over { library_id: library_id.clone(), warning: warning.clone() }
            }
            Self::Finish { library_id, finishing } => {
                Self::Finish { library_id: library_id.clone(), finishing: finishing.clone() }
            }
        }
    }
}

/// What the app's running services give the welcome screen and its flows to show.
#[derive(Clone)]
pub struct GpuiWelcomeContext {
    pub listings: Entity<WelcomeListings>,
    pub launch_problems: LaunchProblems,
    pub computer: ThisComputer,
    /// A failed step the app ran for a library.
    pub load_error: Option<LoadError>,
    /// The library open under the screen's sheet, which the screen offers no removal of.
    pub open_library: Option<String>,
    /// Where a setup step's progress that can't be read is logged.
    pub feed_failed: fn(BridgeError),
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    pub stack: Entity<Presentations>,
}

/// What a command of the app's menu shows on the welcome screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddLibrary {
    /// The libraries, with each way to add one.
    Choices,
    ScanCode,
    EnterCode,
}

/// What the welcome screen asks the app to do.
pub enum WelcomeEvent<P> {
    Open(String),
    /// Open the library this screen made, saying what went wrong after it was made.
    Created(Arc<P>, Option<BridgeError>),
    /// Run the failed step again.
    Retry(LoadError),
    /// Offer to load the library on this computer again from where it is stored.
    Reset(String, BridgeStoredAt),
    /// The restore the app asked for, or the sheet the screen is in, was left.
    Left,
}

/// A flow that adds a library.
enum Flow<H: LibraryBootstrapHost> {
    Create(Entity<GpuiWelcomeCreate<H>>),
    Code(Entity<GpuiWelcomeAddCode<H>>),
}

/// The alert a removal waits on: its confirmation, or why it failed.
#[derive(PartialEq, Eq)]
enum RemovalAlert {
    Confirm(String),
    Failed(String),
}

/// The step of the removal that runs, or of the count before it, as its library's row shows it.
struct RunningRemoval {
    library_id: String,
    /// Whether the removal runs, and not the count before it.
    removing: bool,
    views: RowRemoval,
}

/// The first-run and add-a-library screen: the libraries on this computer, or the step that
/// adds one.
pub struct GpuiWelcome<H: LibraryBootstrapHost> {
    wiring: HostWiring<H>,
    removals: Entity<LibraryRemovals<H>>,
    /// The restore the screen asks for over its list, which the app chose.
    restore: Option<LibraryRestore<H>>,
    context: GpuiWelcomeContext,
    flow: Option<(Flow<H>, Vec<Subscription>)>,
    /// The code flow that looks for what this computer has under way as the screen first shows.
    unfinished_setup: Option<(Entity<GpuiWelcomeAddCode<H>>, Vec<Subscription>)>,
    looked_for_setup: bool,
    /// The steps of the removal whose files are being deleted.
    finishing: Option<Entity<GpuiProgressContainer>>,
    running: Option<RunningRemoval>,
    /// The removal alert that is open or about to open.
    removal_alert: Option<RemovalAlert>,
    /// Its place in the window's stack, once open.
    removal_alert_entry: Option<PresentationId>,
    /// Where the screen leaves room for the logo that `logo` draws.
    logo_slot: Rc<LogoSlot>,
    logo: Entity<FloatingLogo>,
    _subscriptions: Vec<Subscription>,
}

impl<H: LibraryBootstrapHost> EventEmitter<WelcomeEvent<H::Prepared>> for GpuiWelcome<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcome<H> {
    pub fn new(
        wiring: HostWiring<H>,
        removals: Entity<LibraryRemovals<H>>,
        restore: Option<LibraryRestore<H>>,
        context: GpuiWelcomeContext,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = wiring.host().clone();
        let unanswered = wiring.unanswered().clone();
        let failed_open =
            context.load_error.as_ref().and_then(LoadError::failed_open).map(str::to_owned);
        context.listings.update(cx, |listings, cx| {
            listings.activate(failed_open, host, &removals, &unanswered, cx)
        });
        let asked = removals.clone();
        let subscriptions = vec![
            cx.on_release(move |_, cx| {
                // Leaving the screen withdraws a removal not yet confirmed.
                asked.update(cx, LibraryRemovals::withdraw);
            }),
            cx.observe(&context.listings, |_, _, cx| cx.notify()),
            cx.observe(&removals, |view, _, cx| view.removals_changed(cx)),
            cx.observe(&context.theme, |_, _, cx| cx.notify()),
            cx.observe(&context.strings, |_, _, cx| cx.notify()),
        ];
        let logo_slot = Rc::new(LogoSlot::default());
        let logo =
            cx.new(|cx| FloatingLogo::new(logo_slot.clone(), true, context.theme.clone(), cx));
        let mut view = Self {
            wiring,
            removals,
            restore,
            context,
            flow: None,
            unfinished_setup: None,
            looked_for_setup: false,
            finishing: None,
            running: None,
            removal_alert: None,
            removal_alert_entry: None,
            logo_slot,
            logo,
            _subscriptions: subscriptions,
        };
        view.removals_changed(cx);
        view
    }

    /// Whether the screen shows its libraries and choices, and no step that adds a library.
    pub fn offers_choices(&self) -> bool {
        self.flow.is_none()
    }

    /// Show what a command of the app's menu asks for.
    pub fn show_adding(&mut self, adding: AddLibrary, window: &mut Window, cx: &mut Context<Self>) {
        match adding {
            AddLibrary::Choices => {}
            AddLibrary::ScanCode => self.show_code(AddCodeStart::Scan, window, cx),
            AddLibrary::EnterCode => self.show_code(AddCodeStart::Enter, window, cx),
        }
        cx.notify();
    }

    /// Leave the sheet the screen is in, unless its step is creating a library.
    pub fn leave(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let creating = matches!(
            &self.flow,
            Some((Flow::Create(create), _)) if create.read(cx).creating(cx)
        );
        if !creating {
            cx.emit(WelcomeEvent::Left);
        }
    }

    fn removals_changed(&mut self, cx: &mut Context<Self>) {
        let strings = self.context.strings.clone();
        let theme = self.context.theme.clone();
        let running = matches!(
            self.removals.read(cx).progress(),
            Some(LibraryRemovalProgress::FinishingFiles(_))
        );
        if !running {
            self.finishing = None;
        } else if self.finishing.is_none() {
            self.finishing = self.removals.update(cx, |removals, cx| {
                let Some(LibraryRemovalProgress::FinishingFiles(steps)) = removals.progress()
                else {
                    return None;
                };
                Some(GpuiProgressContainer::following_steps(
                    |_, _| div().into_any_element(),
                    steps.steps(),
                    strings,
                    theme,
                    cx,
                ))
            });
        }
        self.follow_running(cx);
        cx.notify();
    }

    /// Make the view of the step the running count or removal is on, once for each.
    fn follow_running(&mut self, cx: &mut Context<Self>) {
        let running = match self.removals.read(cx).progress() {
            Some(LibraryRemovalProgress::Counting { library, .. }) => {
                Some((library.clone(), false))
            }
            Some(LibraryRemovalProgress::Removing { library, .. }) => Some((library.clone(), true)),
            Some(LibraryRemovalProgress::FinishingFiles(_)) | None => None,
        };
        let shown = self.running.as_ref().map(|run| (&run.library_id, run.removing));
        if running.as_ref().map(|(library, removing)| (&library.id, *removing)) == shown {
            return;
        }
        self.running = running.and_then(|(library, removing)| {
            let library_id = library.id.clone();
            let views = self.removal_steps(library, cx)?;
            Some(RunningRemoval { library_id, removing, views })
        });
    }

    /// The views of the step the count or removal of `library` that runs is on: its words, over
    /// the line its row shows while no step runs, and its ring, which turns meanwhile.
    fn removal_steps(&self, library: BridgeLibrary, cx: &mut Context<Self>) -> Option<RowRemoval> {
        let (strings, theme) = (self.context.strings.clone(), self.context.theme.clone());
        let row_theme = theme.clone();
        let line = move |strings: &Strings, cx: &App| {
            let theme = row_theme.read(cx).theme();
            let unreadable = matches!(library.state, BridgeLibraryState::Unreadable { .. });
            let color =
                if unreadable { GpuiThemeColor::DANGER } else { GpuiThemeColor::TEXT_SECONDARY };
            let line = library.state_line(strings).map(|line| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(color))
                    .child(shown_text(line.into_owned(), cx))
            });
            div().children(line).into_any_element()
        };
        self.removals.update(cx, |removals, cx| {
            let progress = removals.progress()?;
            let turning = GpuiProgressRing::turning_ring(theme.clone(), cx);
            let turning = move |_: &Strings, _: &App| turning.clone().into_any_element();
            let ring = step_view(&strings, &theme, ProgressLook::Ring, progress, turning, cx)?;
            let line = step_view(&strings, &theme, ProgressLook::Note, progress, line, cx)?;
            Some(RowRemoval { line, ring })
        })
    }

    /// Once the screen has drawn, close the alert of a removal that no longer waits on it, and
    /// open the one the removal now waits on.
    fn present_removal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let removals = self.removals.read(cx);
        let wanted = removals
            .confirmation()
            .map(|pending| RemovalAlert::Confirm(pending.library.id.clone()))
            .or_else(|| {
                removals.failure().map(|failed| RemovalAlert::Failed(failed.library.id.clone()))
            });
        if wanted == self.removal_alert {
            return;
        }
        self.removal_alert = wanted;
        cx.defer_in(window, Self::follow_removal_alert);
    }

    fn follow_removal_alert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // An answered alert has left the stack already, which withdrawing it again leaves as is.
        if let Some(entry) = self.removal_alert_entry.take() {
            self.context.stack.update(cx, |stack, cx| stack.withdraw(entry, window, cx));
        }
        let view = cx.weak_entity();
        let answer = |answer: fn(&mut LibraryRemovals<H>, &mut Context<LibraryRemovals<H>>)| {
            answer_removal(view.clone(), answer)
        };
        let dismiss = answer(LibraryRemovals::dismiss);
        let strings = self.context.strings.read(cx);
        let removals = self.removals.read(cx);
        let request = if let Some(pending) = removals.confirmation() {
            let confirm = answer(LibraryRemovals::confirm);
            Some(library_removal_alerts::confirmation(pending, strings, confirm, dismiss))
        } else if let Some(failed) = removals.failure() {
            let retry = answer(LibraryRemovals::retry);
            library_removal_alerts::failure(failed, strings, retry, dismiss)
        } else {
            return;
        };
        match request {
            Some(request) => {
                self.removal_alert_entry = Some(
                    self.context
                        .stack
                        .update(cx, |stack, cx| stack.open_alert(request, window, cx)),
                );
            }
            None => self.removals.update(cx, LibraryRemovals::dismiss),
        }
    }

    /// Look for an unfinished join, then a restore, on the screen's first showing, and show the
    /// one that goes on.
    fn resume_unfinished(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.looked_for_setup {
            if let Some(restore) = self.restore.clone() {
                self.looked_for_setup = true;
                self.show_code(AddCodeStart::Restore(restore), window, cx);
            }
        }
        if !self.looked_for_setup {
            self.looked_for_setup = true;
            self.unfinished_setup = Some(self.code_flow(AddCodeStart::Resume, window, cx));
        }
        let goes_on = self
            .unfinished_setup
            .as_ref()
            .is_some_and(|(flow, _)| flow.read(cx).looking().is_none());
        if goes_on && self.flow.is_none() {
            if let Some((flow, subscriptions)) = self.unfinished_setup.take() {
                self.enter_flow(Flow::Code(flow), subscriptions, cx);
            }
        }
    }

    /// Show a step that adds a library in place of the first screen, which withdraws a removal
    /// not yet confirmed.
    fn enter_flow(
        &mut self,
        flow: Flow<H>,
        subscriptions: Vec<Subscription>,
        cx: &mut Context<Self>,
    ) {
        self.removals.update(cx, LibraryRemovals::withdraw);
        self.flow = Some((flow, subscriptions));
    }

    fn code_flow(
        &self,
        start: AddCodeStart<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<GpuiWelcomeAddCode<H>>, Vec<Subscription>) {
        let (wiring, context) = (self.wiring.clone(), self.context.clone());
        let flow = cx.new(|cx| GpuiWelcomeAddCode::new(wiring, context, start, window, cx));
        let subscriptions = vec![
            cx.subscribe(&flow, |view, _, event, cx| match event {
                AddCodeEvent::Closed => {
                    view.flow = None;
                    if view.restore.is_some() {
                        cx.emit(WelcomeEvent::Left);
                    }
                    cx.notify();
                }
                AddCodeEvent::FinishAgain(library_id) => {
                    cx.emit(WelcomeEvent::Open(library_id.clone()));
                }
                AddCodeEvent::Ready(prepared, warning) => {
                    cx.emit(WelcomeEvent::Created(prepared.clone(), warning.clone()));
                }
            }),
            cx.observe(&flow, |_, _, cx| cx.notify()),
        ];
        (flow, subscriptions)
    }

    fn show_code(&mut self, start: AddCodeStart<H>, window: &mut Window, cx: &mut Context<Self>) {
        let (flow, subscriptions) = self.code_flow(start, window, cx);
        self.enter_flow(Flow::Code(flow), subscriptions, cx);
    }

    fn show_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (wiring, context) = (self.wiring.clone(), self.context.clone());
        let create = cx.new(|cx| GpuiWelcomeCreate::new(wiring, context, window, cx));
        let events = cx.subscribe(&create, |view, _, event, cx| match event {
            CreateEvent::Cancelled => {
                view.flow = None;
                cx.notify();
            }
            CreateEvent::Created(prepared) => {
                cx.emit(WelcomeEvent::Created(prepared.clone(), None));
            }
        });
        self.enter_flow(Flow::Create(create), vec![events], cx);
    }

    /// Ask whether to discard the unreadable unfinished join or restore. A removal's question
    /// would come over this one, so it is withdrawn.
    fn ask_to_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.removals.update(cx, LibraryRemovals::withdraw);
        let strings = self.context.strings.read(cx);
        let title = text!(strings, Localizable, "Discard the unfinished join?").into_owned();
        let message = text!(strings, Core, "ui.gpui.join.discard.message").into_owned();
        let discard_label = text!(strings, Localizable, "Discard").into_owned();
        let view = cx.weak_entity();
        let discard = AlertAnswer {
            label: discard_label.into(),
            role: AlertButtonRole::Destructive,
            choose: Rc::new(move |_, cx| {
                // A released screen has nothing left to discard from.
                view.update_unless_released(cx, |view, cx| {
                    if let Some((flow, _)) = &view.unfinished_setup {
                        flow.update(cx, |flow, cx| flow.confirm_discard(cx));
                    }
                });
            }),
        };
        let cancel = AlertAnswer::cancel(Rc::new(|_, _| ()), strings);
        let request = AlertRequest {
            title: title.into(),
            message: Some(message.into()),
            details: None,
            suppression: None,
            first_answer: discard,
            other_answers: vec![cancel],
            states_failure: false,
        };
        self.context.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }

    fn choose(&mut self, choice: WelcomeChoice, window: &mut Window, cx: &mut Context<Self>) {
        match choice {
            WelcomeChoice::Create => self.show_create(window, cx),
            WelcomeChoice::ScanCode => self.show_code(AddCodeStart::Scan, window, cx),
            WelcomeChoice::EnterCode => self.show_code(AddCodeStart::Enter, window, cx),
            WelcomeChoice::DiscardInstallation => self.ask_to_discard(window, cx),
            WelcomeChoice::Open(id) => cx.emit(WelcomeEvent::Open(id)),
            WelcomeChoice::Retry(load) => cx.emit(WelcomeEvent::Retry(load)),
            WelcomeChoice::Reset(id, from) => cx.emit(WelcomeEvent::Reset(id, from)),
            WelcomeChoice::Details { library, anchor } => {
                let context = &self.context;
                GpuiWelcomeLibraryDetails::open(
                    library,
                    anchor,
                    &self.wiring,
                    &context.stack,
                    &context.theme,
                    &context.strings,
                    context.computer.now.clone(),
                    window,
                    cx,
                );
            }
            WelcomeChoice::Remove(library) => {
                self.removals.update(cx, |removals, cx| removals.ask(library, cx));
            }
            WelcomeChoice::FinishDeletion(library) => {
                self.removals.update(cx, |removals, cx| removals.finish_deletion(library, cx));
            }
            WelcomeChoice::RetryListing => {
                let host = self.wiring.host().clone();
                let unanswered = self.wiring.unanswered().clone();
                self.context
                    .listings
                    .update(cx, |listings, cx| listings.refresh(host, &unanswered, cx));
            }
            WelcomeChoice::FinishRemoval => {
                self.removals.update(cx, |removals, cx| removals.finish_files(cx));
            }
        }
        cx.notify();
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcome<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.logo_slot.clear();
        self.resume_unfinished(window, cx);
        self.present_removal(window, cx);
        match &self.flow {
            Some((Flow::Create(create), _)) => return create.clone().into_any_element(),
            Some((Flow::Code(code), _)) if code.read(cx).takes_window(cx) => {
                return code.clone().into_any_element();
            }
            Some((Flow::Code(_), _)) | None => {}
        }
        let context = &self.context;
        let listing = context.listings.read(cx).state().clone();
        let found = self.unfinished_setup.as_ref().and_then(|(flow, _)| flow.read(cx).looking());
        let removals = self.removals.read(cx);
        let unfinished = removals.leftover().map(|removal| UnfinishedRemovalShown {
            error: removal.error.clone(),
            can_retry: removal.can_retry,
            finishing: self.finishing.clone().map(IntoElement::into_any_element),
        });
        let weak = cx.entity().downgrade();
        let choose = Rc::new(move |choice, window: &mut Window, cx: &mut App| {
            // A released screen has nothing left to choose on.
            weak.update_unless_released(cx, |view, cx| view.choose(choice, window, cx));
        });
        let theme = context.theme.read(cx).theme();
        let slot = self.logo_slot.clone();
        let home = GpuiWelcomeHome {
            logo: Rc::new(move |side, cx| slot.element(side, cx)),
            listing,
            launch_problem: context.launch_problems.sign_in_problem(context.strings.read(cx)),
            load_error: context.load_error.clone(),
            setup_error: found.and_then(|found| found.error.clone()),
            unreadable_installation: found.and_then(|found| found.unreadable.clone()),
            unfinished,
            running: self.running.as_ref().map(|run| (run.library_id.clone(), run.views.clone())),
            busy: removals.removing(),
            open_library: context.open_library.clone(),
            choose,
            stack: context.stack.clone(),
            theme,
            strings: context.strings.clone(),
        };
        div().size_full().child(home).into_any_element()
    }
}

/// The action of an alert's button: answer the removal, so that the screen asks again for what
/// the removal waits on next.
fn answer_removal<H: LibraryBootstrapHost>(
    view: WeakEntity<GpuiWelcome<H>>,
    answer: fn(&mut LibraryRemovals<H>, &mut Context<LibraryRemovals<H>>),
) -> WindowAction {
    Rc::new(move |_, cx| {
        // A released screen has withdrawn its question.
        view.update_unless_released(cx, |view, cx| {
            view.removal_alert = None;
            view.removals.update(cx, answer);
        });
    })
}

/// The view, in `look`, of the step the running count or removal is on, over `idle` while no
/// step runs; none for a finishing of files, which shows its own steps.
fn step_view(
    strings: &Entity<Strings>,
    theme: &Entity<GpuiWindowTheme>,
    look: ProgressLook,
    progress: &LibraryRemovalProgress,
    idle: impl Fn(&Strings, &App) -> AnyElement + 'static,
    cx: &mut App,
) -> Option<Entity<GpuiProgressContainer>> {
    match progress {
        LibraryRemovalProgress::Counting { opening, .. } => {
            let view = waiting_view(strings, theme, look, idle, cx);
            GpuiProgressContainer::follow_steps(&view, opening.steps(), cx);
            Some(view)
        }
        LibraryRemovalProgress::Removing { opening, closing, .. } => {
            // The open's steps show until the close's do.
            let view = match opening {
                Some(opening) => {
                    let open = waiting_view(strings, theme, look, idle, cx);
                    GpuiProgressContainer::follow_steps(&open, opening.steps(), cx);
                    let open = move |_: &Strings, _: &App| open.clone().into_any_element();
                    waiting_view(strings, theme, look, open, cx)
                }
                None => waiting_view(strings, theme, look, idle, cx),
            };
            GpuiProgressContainer::follow_steps(&view, closing.steps(), cx);
            Some(view)
        }
        LibraryRemovalProgress::FinishingFiles(_) => None,
    }
}

/// A view of a call's steps in `look` that shows `idle` until it follows one that runs.
fn waiting_view(
    strings: &Entity<Strings>,
    theme: &Entity<GpuiWindowTheme>,
    look: ProgressLook,
    idle: impl Fn(&Strings, &App) -> AnyElement + 'static,
    cx: &mut App,
) -> Entity<GpuiProgressContainer> {
    let (strings, theme) = (strings.clone(), theme.clone());
    cx.new(|cx| GpuiProgressContainer::new(strings, theme, look, idle, cx))
}

/// The welcome screen as a window shows it: the screen, kept as it is while its logo floats,
/// with the logo over it.
pub fn welcome_element<H: LibraryBootstrapHost>(
    welcome: &Entity<GpuiWelcome<H>>,
    cx: &App,
) -> AnyElement {
    let logo = welcome.read(cx).logo.clone();
    div()
        .size_full()
        .relative()
        .child(AnyView::from(welcome.clone()).cached(StyleRefinement::default().size_full()))
        .child(logo)
        .into_any_element()
}
