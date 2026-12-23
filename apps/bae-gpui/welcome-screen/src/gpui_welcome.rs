use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme, BridgeError};
use bae_gpui_bae_kit_services::{
    HostWiring, LaunchProblems, LibraryBootstrapHost, LibraryListing, LibraryRemovalProgress,
    LibraryRemovals, WelcomeListings,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest, Presentations};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::{load_error::LoadError, scanner_camera::ScannerCamera};
use gpui::{
    div, App, AppContext, Context, Entity, EventEmitter, IntoElement, ParentElement, Render,
    Styled, Subscription, Window,
};

use crate::{
    gpui_welcome_add_code::{AddCodeEvent, AddCodeStart, GpuiWelcomeAddCode},
    gpui_welcome_create::{CreateEvent, GpuiWelcomeCreate},
    GpuiWelcomeHome, HomeListing, UnfinishedRemovalShown, WelcomeChoice,
};

/// What the app's running services give the welcome screen and its flows to show.
#[derive(Clone)]
pub struct GpuiWelcomeContext {
    pub listings: Entity<WelcomeListings>,
    pub launch_problems: LaunchProblems,
    /// The name this computer goes by among the person's devices.
    pub device_name: String,
    /// The camera that reads codes.
    pub scanner_camera: ScannerCamera,
    /// A failed step the app ran for a library.
    pub load_error: Option<LoadError>,
    /// Where a setup step's progress that can't be read is logged.
    pub feed_failed: fn(BridgeError),
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    pub stack: Entity<Presentations>,
}

/// What the welcome screen asks the app to do.
pub enum WelcomeEvent<P> {
    Open(String),
    /// Open the library this screen made, saying what went wrong after it was made.
    Created(Arc<P>, Option<BridgeError>),
    /// Run the failed step again.
    Retry(LoadError),
}

/// A flow that adds a library.
enum Flow<H: LibraryBootstrapHost> {
    Create(Entity<GpuiWelcomeCreate<H>>),
    Code(Entity<GpuiWelcomeAddCode<H>>),
}

/// The first-run and add-a-library screen: the libraries on this computer, or the step that
/// adds one.
pub struct GpuiWelcome<H: LibraryBootstrapHost> {
    wiring: HostWiring<H>,
    removals: Entity<LibraryRemovals<H>>,
    context: GpuiWelcomeContext,
    flow: Option<(Flow<H>, Vec<Subscription>)>,
    /// The code flow that looks for what this computer has under way as the screen first shows.
    unfinished_setup: Option<(Entity<GpuiWelcomeAddCode<H>>, Vec<Subscription>)>,
    looked_for_setup: bool,
    /// The steps of the removal whose files are being deleted.
    finishing: Option<Entity<GpuiProgressContainer>>,
    _subscriptions: Vec<Subscription>,
}

impl<H: LibraryBootstrapHost> EventEmitter<WelcomeEvent<H::Prepared>> for GpuiWelcome<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcome<H> {
    pub fn new(
        wiring: HostWiring<H>,
        removals: Entity<LibraryRemovals<H>>,
        context: GpuiWelcomeContext,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = wiring.host().clone();
        let unanswered = wiring.unanswered().clone();
        context
            .listings
            .update(cx, |listings, cx| listings.activate(host, &removals, &unanswered, cx));
        let listings = context.listings.clone();
        let subscriptions = vec![
            cx.on_release(move |_, cx| {
                listings.update(cx, |listings, _| listings.deactivate());
            }),
            cx.observe(&context.listings, |_, _, cx| cx.notify()),
            cx.observe(&removals, |view, _, cx| view.removals_changed(cx)),
            cx.observe(&context.theme, |_, _, cx| cx.notify()),
            cx.observe(&context.strings, |_, _, cx| cx.notify()),
        ];
        let mut view = Self {
            wiring,
            removals,
            context,
            flow: None,
            unfinished_setup: None,
            looked_for_setup: false,
            finishing: None,
            _subscriptions: subscriptions,
        };
        view.removals_changed(cx);
        view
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
        cx.notify();
    }

    /// Look for an unfinished join, then a restore, on the screen's first showing, and show the
    /// one that goes on.
    fn resume_unfinished(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
                self.flow = Some((Flow::Code(flow), subscriptions));
            }
        }
    }

    fn code_flow(
        &self,
        start: AddCodeStart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<GpuiWelcomeAddCode<H>>, Vec<Subscription>) {
        let (wiring, context) = (self.wiring.clone(), self.context.clone());
        let flow = cx.new(|cx| GpuiWelcomeAddCode::new(wiring, context, start, window, cx));
        let subscriptions = vec![
            cx.subscribe(&flow, |view, _, event, cx| match event {
                AddCodeEvent::Closed => {
                    view.flow = None;
                    cx.notify();
                }
                AddCodeEvent::Ready(prepared, warning) => {
                    cx.emit(WelcomeEvent::Created(prepared.clone(), warning.clone()));
                }
            }),
            cx.observe(&flow, |_, _, cx| cx.notify()),
        ];
        (flow, subscriptions)
    }

    fn show_code(&mut self, start: AddCodeStart, window: &mut Window, cx: &mut Context<Self>) {
        let (flow, subscriptions) = self.code_flow(start, window, cx);
        self.flow = Some((Flow::Code(flow), subscriptions));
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
        self.flow = Some((Flow::Create(create), vec![events]));
    }

    fn ask_to_discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let strings = self.context.strings.read(cx);
        let title = text!(strings, Localizable, "Discard the unfinished join?").into_owned();
        let message = text!(strings, Core, "ui.gpui.join.discard.message").into_owned();
        let discard_label = text!(strings, Localizable, "Discard").into_owned();
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let view = cx.weak_entity();
        let discard = AlertAnswer {
            label: discard_label.into(),
            role: AlertButtonRole::Destructive,
            choose: Rc::new(move |_, cx| {
                // A released screen has nothing left to discard from.
                drop(view.update(cx, |view, cx| {
                    if let Some((flow, _)) = &view.unfinished_setup {
                        flow.update(cx, |flow, cx| flow.confirm_discard(cx));
                    }
                }));
            }),
        };
        let cancel = AlertAnswer {
            label: cancel_label.into(),
            role: AlertButtonRole::Cancel,
            choose: Rc::new(|_, _| ()),
        };
        let request = AlertRequest {
            title: title.into(),
            message: Some(message.into()),
            details: None,
            suppression: None,
            answers: vec![discard, cancel],
            states_failure: false,
            scrim: true,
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
            WelcomeChoice::RetryListing => {
                let host = self.wiring.host().clone();
                let unanswered = self.wiring.unanswered().clone();
                self.context
                    .listings
                    .update(cx, |listings, cx| listings.refresh(host, &unanswered, cx).detach());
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
        self.resume_unfinished(window, cx);
        match &self.flow {
            Some((Flow::Create(create), _)) => return create.clone().into_any_element(),
            Some((Flow::Code(code), _)) if code.read(cx).takes_window(cx) => {
                return code.clone().into_any_element();
            }
            Some((Flow::Code(_), _)) | None => {}
        }
        let context = &self.context;
        let listing = match context.listings.read(cx).state() {
            LibraryListing::Loading => HomeListing::Loading,
            LibraryListing::Listed(listing) => HomeListing::Listed(listing.libraries.clone()),
            LibraryListing::Failed(error) => HomeListing::Failed(error.clone()),
        };
        let found = self.unfinished_setup.as_ref().and_then(|(flow, _)| flow.read(cx).looking());
        let removals = self.removals.read(cx);
        let unfinished = removals.leftover().map(|removal| UnfinishedRemovalShown {
            error: removal.error.clone(),
            files_remain: removal.files_remain,
            finishing: self.finishing.clone().map(IntoElement::into_any_element),
        });
        let weak = cx.entity().downgrade();
        let choose = Rc::new(move |choice, window: &mut Window, cx: &mut App| {
            // A released screen has nothing left to choose on.
            drop(weak.update(cx, |view, cx| view.choose(choice, window, cx)));
        });
        let theme = context.theme.read(cx).theme();
        let home = GpuiWelcomeHome {
            listing,
            launch_problem: context.launch_problems.sign_in_problem(context.strings.read(cx)),
            load_error: context.load_error.clone(),
            setup_error: found.and_then(|found| found.error.clone()),
            unreadable_installation: found.and_then(|found| found.unreadable.clone()),
            unfinished,
            busy: removals.progress().is_some(),
            choose,
            stack: context.stack.clone(),
            theme,
            strings: context.strings.clone(),
        };
        div().size_full().child(home).into_any_element()
    }
}
