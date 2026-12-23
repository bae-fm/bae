use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeError};
use bae_gpui_bae_kit_services::{
    HostWiring, LaunchProblems, LibraryBootstrapHost, LibraryListing, LibraryRemovalProgress,
    LibraryRemovals, WelcomeListings,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::load_error::LoadError;
use gpui::{
    div, AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, Window,
};

use crate::{
    gpui_welcome_create::{CreateEvent, GpuiWelcomeCreate},
    GpuiWelcomeHome, HomeListing, UnfinishedRemovalShown, WelcomeChoice,
};

/// What the app's running services give the welcome screen.
pub struct GpuiWelcomeContext<H: LibraryBootstrapHost> {
    pub wiring: HostWiring<H>,
    pub listings: Entity<WelcomeListings>,
    pub removals: Entity<LibraryRemovals<H>>,
    pub launch_problems: LaunchProblems,
    /// The name this computer goes by among the person's devices.
    pub device_name: String,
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
    /// Open the library this screen made.
    Created(Arc<P>),
    /// Run the failed step again.
    Retry(LoadError),
}

/// The first-run and add-a-library screen: the libraries on this computer, or the step that
/// creates one.
pub struct GpuiWelcome<H: LibraryBootstrapHost> {
    context: GpuiWelcomeContext<H>,
    create: Option<(Entity<GpuiWelcomeCreate<H>>, Subscription)>,
    /// The steps of the removal whose files are being deleted.
    finishing: Option<Entity<GpuiProgressContainer>>,
    _subscriptions: Vec<Subscription>,
}

impl<H: LibraryBootstrapHost> EventEmitter<WelcomeEvent<H::Prepared>> for GpuiWelcome<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcome<H> {
    pub fn new(context: GpuiWelcomeContext<H>, cx: &mut Context<Self>) -> Self {
        let host = context.wiring.host().clone();
        let removals = context.removals.clone();
        let unanswered = context.wiring.unanswered().clone();
        context
            .listings
            .update(cx, |listings, cx| listings.activate(host, &removals, &unanswered, cx));
        let listings = context.listings.clone();
        let subscriptions = vec![
            cx.on_release(move |_, cx| {
                listings.update(cx, |listings, _| listings.deactivate());
            }),
            cx.observe(&context.listings, |_, _, cx| cx.notify()),
            cx.observe(&context.removals, |view, _, cx| view.removals_changed(cx)),
            cx.observe(&context.theme, |_, _, cx| cx.notify()),
            cx.observe(&context.strings, |_, _, cx| cx.notify()),
        ];
        let mut view =
            Self { context, create: None, finishing: None, _subscriptions: subscriptions };
        view.removals_changed(cx);
        view
    }

    fn removals_changed(&mut self, cx: &mut Context<Self>) {
        let strings = self.context.strings.clone();
        let theme = self.context.theme.clone();
        let running = matches!(
            self.context.removals.read(cx).progress(),
            Some(LibraryRemovalProgress::FinishingFiles(_))
        );
        if !running {
            self.finishing = None;
        } else if self.finishing.is_none() {
            self.finishing = self.context.removals.update(cx, |removals, cx| {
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

    fn choose(&mut self, choice: WelcomeChoice, window: &mut Window, cx: &mut Context<Self>) {
        match choice {
            WelcomeChoice::Create => {
                let context = &self.context;
                let (wiring, device_name, feed_failed) =
                    (context.wiring.clone(), context.device_name.clone(), context.feed_failed);
                let (theme, strings, stack) =
                    (context.theme.clone(), context.strings.clone(), context.stack.clone());
                let create = cx.new(|cx| {
                    GpuiWelcomeCreate::new(
                        wiring,
                        device_name,
                        feed_failed,
                        theme,
                        strings,
                        stack,
                        window,
                        cx,
                    )
                });
                let events = cx.subscribe(&create, |view, _, event, cx| match event {
                    CreateEvent::Cancelled => {
                        view.create = None;
                        cx.notify();
                    }
                    CreateEvent::Created(prepared) => {
                        cx.emit(WelcomeEvent::Created(prepared.clone()));
                    }
                });
                self.create = Some((create, events));
            }
            WelcomeChoice::Open(id) => cx.emit(WelcomeEvent::Open(id)),
            WelcomeChoice::Retry(load) => cx.emit(WelcomeEvent::Retry(load)),
            WelcomeChoice::RetryListing => {
                let host = self.context.wiring.host().clone();
                let unanswered = self.context.wiring.unanswered().clone();
                self.context
                    .listings
                    .update(cx, |listings, cx| listings.refresh(host, &unanswered, cx).detach());
            }
            WelcomeChoice::FinishRemoval => {
                self.context.removals.update(cx, |removals, cx| removals.finish_files(cx));
            }
        }
        cx.notify();
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcome<H> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((create, _)) = &self.create {
            return create.clone().into_any_element();
        }
        let context = &self.context;
        let listing = match context.listings.read(cx).state() {
            LibraryListing::Loading => HomeListing::Loading,
            LibraryListing::Listed(listing) => HomeListing::Listed(listing.libraries.clone()),
            LibraryListing::Failed(error) => HomeListing::Failed(error.clone()),
        };
        let removals = context.removals.read(cx);
        let unfinished = removals.leftover().map(|removal| UnfinishedRemovalShown {
            error: removal.error.clone(),
            files_remain: removal.files_remain,
            finishing: self.finishing.clone().map(IntoElement::into_any_element),
        });
        let weak = cx.entity().downgrade();
        let choose = Rc::new(move |choice, window: &mut Window, cx: &mut gpui::App| {
            // A released screen has nothing left to choose on.
            drop(weak.update(cx, |view, cx| view.choose(choice, window, cx)));
        });
        let theme = context.theme.read(cx).theme();
        GpuiWelcomeHome {
            listing,
            launch_problem: context.launch_problems.sign_in_problem(context.strings.read(cx)),
            load_error: context.load_error.clone(),
            unfinished,
            busy: removals.progress().is_some(),
            choose,
            stack: context.stack.clone(),
            theme,
            strings: context.strings.clone(),
        }
        .into_any_element()
    }
}
