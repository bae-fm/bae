//! A window that docks the side pane at its end over a fake library. It makes the pane while
//! the store presents it and drops it when not.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    line_clock::LineNow,
    strings::DesktopTimeZone,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCanCreatePlaylist, BridgeMemberRef, BridgePlayOutcome, BridgePlaybackValueState,
    BridgePlaylistCard, BridgePlaylistCover, BridgePlaylistHead, BridgePlaylistListRow,
    BridgePlaylistSummary, BridgeSharing,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, HistoryStore, ImageStore, PlaybackStore, PreparedLibrary,
};
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAppHandle, FakeHistory, FakeImages, FakeLibrary, FakeOutputs,
    FakePlaylistPage, FakeUpcomingAnswer,
};
use bae_gpui_library_kit::{Commands, QueueActions};
use bae_gpui_playback_panes::{GpuiSidePaneContainer, SidePaneParts};
use bae_gpui_playlists::PlaylistParts;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{SidePaneTab, UiStore},
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement,
    Pixels, Point, Render, Styled, Window, WindowAppearance,
};

use super::{history_stage::NOON, queue_window};
use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

/// The playlist the fake library has.
pub(super) const PLAYLIST: &str = "playlist-1";

type Pane = GpuiSidePaneContainer<FakeAppHandle, FakeOutputs, FakeAlbumCommands, FakeImages>;

/// Makes the pane, each time the window shows it.
type MakePane = Rc<dyn Fn(&mut Window, &mut Context<Root>) -> Entity<Pane>>;

pub(super) struct Root {
    focus: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    make: Option<MakePane>,
    pane: Option<Entity<Pane>>,
}

impl Root {
    /// Make or drop the pane as the store presents it or not.
    fn follow(&mut self, ui: &Entity<UiStore>, window: &mut Window, cx: &mut Context<Self>) {
        let presented = ui.read(cx).side_pane().0;
        if presented != self.pane.is_some() {
            let make = self.make.clone().expect("the library is open");
            self.pane = presented.then(|| make(window, cx));
            cx.notify();
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div()
            .size_full()
            .relative()
            .flex()
            .justify_end()
            .children(self.pane.clone())
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.focus), cx)
    }
}

pub(super) struct SidePaneWindow {
    pub window: ComponentWindow<Root>,
    pub ui: Entity<UiStore>,
    pub store: Entity<PlaybackStore>,
    pub history: Arc<FakeHistory>,
    /// How many times the pane asked to be closed.
    pub closed: Rc<Cell<usize>>,
    /// The alert that shows a failed call's error.
    pub alert: Entity<AppErrorAlert>,
    /// The bugs the pane has reported that its test has not taken.
    pub bugs: Rc<RefCell<Vec<String>>>,
}

/// One playlist the person owns, with no tracks.
pub(super) fn playlist(library: &mut FakeLibrary) {
    let card = BridgePlaylistCard {
        id: PLAYLIST.into(),
        name: "Playlist Name".into(),
        sharing: BridgeSharing::Private,
        track_count: bae_gpui_bae_kit::BridgeCountLabel {
            key: "core.library.track_count".into(),
            count: 0,
        },
        cover: BridgePlaylistCover::Single { cover: None },
    };
    let owner = BridgeMemberRef {
        member: "member-1".into(),
        name: "First Name".into(),
        initials: "F".into(),
        avatar_version: None,
    };
    library.playlists.rows = vec![BridgePlaylistListRow { playlist: card.clone(), yours: true }];
    let summary = BridgePlaylistSummary {
        owner,
        yours: true,
        header_sharing: Some(BridgeSharing::Private),
        total_duration: None,
        card,
    };
    let head = BridgePlaylistHead { summary, empty: true };
    let page = FakePlaylistPage { head, entries: Vec::new() };
    library.playlists.pages = Arc::new(HashMap::from([(PLAYLIST.to_owned(), page)]));
}

impl SidePaneWindow {
    /// The window with the pane presented on `tab`, over a library with no playlists whose
    /// history `give` fills.
    pub(super) async fn open(tab: SidePaneTab, give: impl FnOnce(&FakeHistory)) -> Self {
        Self::open_with(Some(tab), give, |_| {}).await
    }

    /// [`Self::open`] with one playlist, or with the pane hidden without `tab`.
    pub(super) async fn open_with(
        tab: Option<SidePaneTab>,
        give: impl FnOnce(&FakeHistory),
        change: impl FnOnce(&mut FakeLibrary),
    ) -> Self {
        let mut window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            cx.set_reduce_motion(true);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = english().into_entity(cx);
            let focus_handle = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(
                    focus_handle.clone(),
                    theme.clone(),
                    strings.clone(),
                    true,
                    window,
                    cx,
                )
            });
            Root { focus: focus_handle, stack, theme, make: None, pane: None }
        })
        .await;
        let mut fake = FakeLibrary::new("side-pane");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_add = Some(Ok(std::num::NonZeroU32::new(1)));
        fake.upcoming = Some(FakeUpcomingAnswer::Entries(Vec::new()));
        fake.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
        let history = fake.history.clone();
        give(&history);
        change(&mut fake);
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let host = window.app.host.clone();
        let closed = Rc::new(Cell::new(0));
        let closing = closed.clone();
        let bugs = Rc::new(RefCell::new(Vec::new()));
        let reported = bugs.clone();
        let made = Rc::new(RefCell::new(None));
        let shown = made.clone();
        let view = window.window;
        window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |root, window, cx| {
                    let images = ImageStore::new(
                        Arc::new(FakeImages::new(host.line.clone())),
                        cx.background_executor().clone(),
                    );
                    let services = TrackActionsFixture::new(
                        handle,
                        preset,
                        root.stack.clone(),
                        root.theme.clone(),
                        window,
                        cx,
                    );
                    let strings = services.strings.clone();
                    let queue = Rc::new(QueueActions::new(
                        services.library.clone(),
                        services.ui.clone(),
                        strings.clone(),
                        services.playback_store.clone(),
                        services.drags.clone(),
                        services.unanswered.clone(),
                    ));
                    let playlists = PlaylistParts::new(
                        services.library.clone(),
                        services.ui.clone(),
                        services.projections.clone(),
                        services.actions.clone(),
                        Rc::new(Commands::new(
                            services.ui.clone(),
                            strings.clone(),
                            services.playback_store.clone(),
                            services.unanswered.clone(),
                        )),
                        images.clone(),
                        strings,
                        root.theme.clone(),
                        root.stack.clone(),
                    );
                    let library = services.library.clone();
                    let (history, history_list) = HistoryStore::new(
                        move |member| library.history_list(member),
                        services.unanswered.clone(),
                        |error| panic!("a history read did not close ({error})"),
                        cx,
                    );
                    let history = cx.new(|_| history);
                    let zone = DeviceTimeZone::default();
                    zone.set(Some(DesktopTimeZone::UTC));
                    let zone = cx.new(|_| zone);
                    let ui = services.ui.clone();
                    let store = services.playback_store.clone();
                    let (actions, projections) = (services.actions, services.projections);
                    let playback = store.clone();
                    let presenting = ui.clone();
                    root.focus.focus(window, cx);
                    root.make = Some(Rc::new(move |window, cx| {
                        let now: LineNow = Rc::new(|| NOON);
                        let parts = SidePaneParts::new(
                            actions.clone(),
                            images.clone(),
                            playback.clone(),
                            queue.clone(),
                            projections.clone(),
                            playlists.clone(),
                            history.clone(),
                            history_list.clone(),
                            zone.clone(),
                            now,
                            {
                                let reported = reported.clone();
                                Rc::new(move |bug| reported.borrow_mut().push(bug.to_string()))
                            },
                            Rc::new(|_, error| panic!("{error}")),
                            Rc::new(|_, error, _| panic!("{error}")),
                        );
                        let (closing, ui) = (closing.clone(), presenting.clone());
                        let close = Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
                            closing.set(closing.get() + 1);
                            ui.update(cx, |ui, cx| ui.set_side_pane_presented(false, cx));
                        });
                        cx.new(|cx| Pane::new(parts, close, window, cx))
                    }));
                    cx.observe_in(&ui, window, |root, ui, window, cx| root.follow(&ui, window, cx))
                        .detach();
                    if let Some(tab) = tab {
                        ui.update(cx, |ui, cx| ui.open_side_pane(tab, cx));
                    }
                    *shown.borrow_mut() = Some((ui, store, services.alert, services.unanswered));
                })
            })
            .unwrap();
        let (ui, store, alert, unanswered) =
            made.borrow_mut().take().expect("the pane's parts were made");
        window.app.also_await(move |_| unanswered.value());
        window.app.settle().unwrap();
        Self { window, ui, store, history, closed, alert, bugs }
    }

    /// Core says playback is in `state`, over an empty queue.
    pub(super) fn reports(&mut self, state: BridgePlaybackValueState) {
        let store = self.store.clone();
        self.window.app.cx.update(|cx| {
            store.update(cx, |store, cx| Self::report(store, state, cx));
        });
        self.settle();
    }

    fn report(
        store: &mut PlaybackStore,
        state: BridgePlaybackValueState,
        cx: &mut Context<PlaybackStore>,
    ) {
        queue_window::answer(store, Vec::new(), false, false, cx);
        store.apply(state, cx);
    }

    pub(super) fn settle(&mut self) {
        self.window.app.settle().unwrap();
    }

    /// The words on screen.
    pub(super) fn words(&mut self) -> Vec<String> {
        self.window.input.painted_words()
    }

    pub(super) fn shows(&mut self, words: &str) -> bool {
        self.words().iter().any(|shown| shown == words)
    }

    /// Where the control of `role` named `name` is, when one shows.
    pub(super) fn bounds(&mut self, role: Role, name: &str) -> Option<Bounds<Pixels>> {
        self.window
            .input
            .painted_elements()
            .into_iter()
            .find(|(painted, label, _)| *painted == role && label == name)
            .map(|(_, _, bounds)| bounds)
    }

    /// The middle of the control of `role` named `name`, when one shows.
    pub(super) fn find(&mut self, role: Role, name: &str) -> Option<Point<Pixels>> {
        self.bounds(role, name).map(|bounds| bounds.center())
    }

    /// Click the control of `role` named `name` as a person does, within `budget`.
    pub(super) fn press(&mut self, role: Role, name: &str, budget: WorkBudget) {
        self.press_answered(role, name, None, budget);
    }

    /// [`Self::press`], then core's word that playback is in `answer`, within the same budget.
    pub(super) fn press_answered(
        &mut self,
        role: Role,
        name: &str,
        answer: Option<BridgePlaybackValueState>,
        budget: WorkBudget,
    ) {
        let at = self.find(role, name).unwrap_or_else(|| panic!("{name} shows"));
        self.press_at(at, answer, budget);
    }

    /// [`Self::press_answered`] at the point `at`.
    pub(super) fn press_at(
        &mut self,
        at: Point<Pixels>,
        answer: Option<BridgePlaybackValueState>,
        budget: WorkBudget,
    ) {
        self.window.input.visual.simulate_mouse_move(at, None, Modifiers::none());
        self.settle();
        let store = self.store.clone();
        let input = &mut self.window.input;
        self.window.app.counted(budget, |app| {
            input.visual.simulate_click(at, Modifiers::none());
            if let Some(state) = answer {
                app.settle().unwrap();
                app.cx.update(|cx| {
                    store.update(cx, |store, cx| Self::report(store, state, cx));
                });
            }
        });
    }

    /// Show or hide the pane as the window bar's *Queue* button does, within `budget`.
    pub(super) fn toggle(&mut self, budget: WorkBudget) {
        let ui = self.ui.clone();
        self.window.app.counted(budget, |app| {
            app.cx.update(|cx| ui.update(cx, |ui, cx| ui.toggle_side_pane(cx)));
        });
    }

    pub(super) fn finish(self) {
        assert_eq!(*self.bugs.borrow(), Vec::<String>::new());
        self.window.finish();
    }
}
