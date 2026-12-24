//! A settled window of History's page over a fake core that holds the plays a
//! test gives it.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    line_clock::LineNow,
    strings::{DesktopTimeZone, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeDay, BridgeHistoryMember, BridgeHistoryPlay, BridgeHistoryShown, BridgeListCountExtra,
    BridgeMemberRef, BridgePlayOutcome,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, HistoryStore, ImageStore, PreparedLibrary};
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::{fake_history_play, fake_listed_track, FakeHistory, FakeLibrary};
use bae_gpui_playback_panes::GpuiHistoryPage;
use bae_gpui_services::ui_store::UiStore;
use bae_gpui_work_budgets::{
    history_double_click, history_menu_line, history_menu_open, history_pick, WorkBudget,
};
use gpui::{
    div, point, px, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels, Render, Styled, Window,
    WindowAppearance,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

/// 2026-01-01 at noon UTC, the moment the stage's clock reads as it opens.
pub(super) const NOON: i64 = 1_767_268_800_000;
pub(super) const GUEST: &str = "member-2";
pub(super) const OTHER: &str = "member-3";

type Page = GpuiHistoryPage<
    bae_gpui_fake_core::FakeAppHandle,
    bae_gpui_fake_core::FakeOutputs,
    bae_gpui_fake_core::FakeAlbumCommands,
    bae_gpui_fake_core::FakeAppHandle,
>;

pub(super) struct Pane {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    page: Option<Entity<Page>>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().children(self.page.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

pub(super) struct Stage {
    pub(super) window: ComponentWindow<Pane>,
    pub(super) ui: Entity<UiStore>,
    pub(super) history: Arc<FakeHistory>,
    pub(super) now: Rc<Cell<i64>>,
    /// The zone the device is in.
    pub(super) zone: Entity<DeviceTimeZone>,
    /// The first failures of the page's reads, which it only logs.
    pub(super) logged: Rc<RefCell<Vec<String>>>,
}

/// The `number`th play, of its own track, by the person of `member`.
pub(super) fn play(number: usize, member: &str, day: u8, opens_day: bool) -> BridgeHistoryPlay {
    let (year, month, day) = if day == 0 { (2025, 12, 31) } else { (2026, 1, day) };
    let name = match member {
        GUEST => "Guest Name",
        OTHER => "Other Name",
        _ => "First Name",
    };
    let mut track = fake_listed_track(&format!("track-{number}"));
    track.display.title = title(number);
    track.display.album_id = format!("album-{number}");
    track.display.release_id = format!("release-{number}");
    BridgeHistoryPlay {
        track,
        played_on: BridgeDay { year, month, day },
        opens_day,
        started_at: NOON - number as i64 * 60_000,
        member: BridgeMemberRef {
            member: member.into(),
            name: name.into(),
            initials: name[..1].into(),
            avatar_version: None,
        },
        ..fake_history_play(&format!("play-{number}"), member)
    }
}

pub(super) fn title(number: usize) -> String {
    format!("Track Title {number}")
}

/// History's menu while it shows the plays of `member`, or everyone's.
pub(super) fn menu(member: Option<&str>) -> BridgeListCountExtra {
    let people = [("member-1", "First Name"), (GUEST, "Guest Name"), (OTHER, "Other Name")];
    let shown = match people.iter().find(|(id, _)| Some(*id) == member) {
        Some((_, name)) => BridgeHistoryShown::Member { name: (*name).into() },
        None => BridgeHistoryShown::Everyone,
    };
    BridgeListCountExtra::History {
        members: people
            .iter()
            .map(|(id, name)| BridgeHistoryMember {
                member: (*id).into(),
                name: (*name).into(),
                chosen: Some(*id) == member,
            })
            .collect(),
        shown,
    }
}

/// Everyone's plays, newest first: two of today, one of yesterday.
pub(super) fn three_plays() -> Vec<BridgeHistoryPlay> {
    vec![play(1, "member-1", 1, true), play(2, "member-1", 1, false), play(3, GUEST, 0, true)]
}

/// Give `history` the three plays and the guest's one.
pub(super) fn give_three(history: &FakeHistory) {
    history.give(None, three_plays(), menu(None));
    history.give(Some(GUEST), vec![play(3, GUEST, 0, true)], menu(Some(GUEST)));
}

impl Stage {
    /// Open the page over a core whose history `give` fills.
    pub(super) async fn open(give: impl FnOnce(&FakeHistory)) -> Self {
        Self::open_with(english(), give).await
    }

    /// [`Self::open`] with the page's rows worded by `strings`.
    pub(super) async fn open_with(strings: Strings, give: impl FnOnce(&FakeHistory)) -> Self {
        let mut window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            Pane { root, stack, theme, page: None }
        })
        .await;
        let mut fake = FakeLibrary::new("history");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_add = Some(Ok(std::num::NonZeroU32::new(1)));
        let history = fake.history.clone();
        give(&history);
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let host = window.app.host.clone();
        let now = Rc::new(Cell::new(NOON));
        let logged = Rc::<RefCell<Vec<String>>>::default();
        let view = window.window;
        let (ui, unanswered, zone) = window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |pane, window, cx| {
                    let TrackActionsFixture {
                        actions,
                        ui,
                        library,
                        unanswered,
                        strings: worded,
                        ..
                    } = TrackActionsFixture::new(
                        handle.clone(),
                        host,
                        preset,
                        pane.stack.clone(),
                        pane.theme.clone(),
                        window,
                        cx,
                    );
                    worded.update(cx, |worded, _| *worded = strings);
                    let (store, list) = HistoryStore::new(
                        move |member| library.history_list(member),
                        unanswered.clone(),
                        |error| panic!("a history read did not close ({error})"),
                        cx,
                    );
                    let zone = DeviceTimeZone::default();
                    zone.set(Some(DesktopTimeZone::UTC));
                    let zone = cx.new(|_| zone);
                    let device_zone = zone.clone();
                    let clock = now.clone();
                    let log = logged.clone();
                    let history = cx.new(|_| store);
                    let images = ImageStore::new(handle.clone(), cx.background_executor().clone());
                    let now: LineNow = Rc::new(move || clock.get());
                    pane.page = Some(cx.new(|cx| {
                        GpuiHistoryPage::new(
                            history,
                            list,
                            actions,
                            images,
                            device_zone,
                            now,
                            Rc::new(move |_, error| log.borrow_mut().push(error.to_string())),
                            Rc::new(|_, error, _| panic!("{error}")),
                            window,
                            cx,
                        )
                    }));
                    cx.notify();
                    (ui, unanswered, zone)
                })
            })
            .unwrap();
        window.app.also_await(move |_| unanswered.value());
        window.app.settle().unwrap();
        Self { window, ui, history, now, zone, logged }
    }

    /// The painted box of the words `words`, which are painted once.
    pub(super) fn words(&mut self, words: &str) -> Bounds<Pixels> {
        let painted = self.window.input.painted_texts();
        let found: Vec<_> = painted.iter().filter(|(text, _)| text == words).collect();
        assert_eq!(found.len(), 1, "{words} in {painted:?}");
        found[0].1
    }

    /// The painted box of the button named `name`.
    pub(super) fn button(&mut self, name: &str) -> Bounds<Pixels> {
        let painted = self.window.input.painted_elements();
        let found = painted.iter().find(|(role, label, _)| *role == Role::Button && label == name);
        found.unwrap_or_else(|| panic!("no button {name} in {painted:?}")).2
    }

    pub(super) fn shows(&mut self, words: &str) -> bool {
        self.window.input.painted_words().iter().any(|text| text == words)
    }

    /// The titles of the plays on screen, top to bottom.
    pub(super) fn titles(&mut self) -> Vec<String> {
        self.placed_titles().into_iter().map(|(title, _)| title).collect()
    }

    /// The titles of the plays on screen with their tops, top to bottom.
    pub(super) fn placed_titles(&mut self) -> Vec<(String, Pixels)> {
        let mut titles: Vec<_> = self
            .window
            .input
            .painted_texts()
            .into_iter()
            .filter(|(text, _)| text.starts_with("Track Title "))
            .map(|(text, bounds)| (text, bounds.origin.y))
            .collect();
        titles.sort_by(|a, b| a.1.partial_cmp(&b.1).expect("tops are numbers"));
        titles
    }

    /// Move the pointer to `at`, where the row under it takes the hover, as it
    /// does before a person presses.
    pub(super) fn point_at(&mut self, at: gpui::Point<Pixels>) {
        self.window.input.visual.simulate_mouse_move(at, None, Modifiers::none());
        self.window.app.settle().unwrap();
    }

    /// Point at the words and click them, as a person presses a menu line or a
    /// control, within `budget`.
    pub(super) fn click_words(&mut self, words: &str, budget: WorkBudget) {
        let at = self.words(words).center();
        self.point_at(at);
        self.window.counted(budget, |window| {
            window.visual.simulate_click(at, Modifiers::none());
        });
    }

    /// Ctrl-click the words of a play's row.
    pub(super) fn pick(&mut self, words: &str) {
        let at = self.words(words).center();
        self.point_at(at);
        self.window.counted(history_pick(), |window| {
            window.visual.simulate_click(at, Modifiers::control());
        });
    }

    /// Right-click the play's row, then press the menu line `line`.
    pub(super) fn choose(&mut self, number: usize, line: &'static str) {
        let at = self.words(&title(number)).center();
        self.point_at(at);
        self.window.counted(history_menu_open(), |window| {
            window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
            window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        });
        self.window.counted(history_menu_line(), |window| window.click(line));
    }

    pub(super) fn double_click(&mut self, at: gpui::Point<Pixels>) {
        self.point_at(at);
        self.window.counted(history_double_click(), |window| {
            for click_count in 1..=2 {
                window.visual.simulate_event(MouseDownEvent {
                    button: MouseButton::Left,
                    position: at,
                    modifiers: Modifiers::none(),
                    click_count,
                    first_mouse: false,
                });
                window.visual.simulate_event(MouseUpEvent {
                    button: MouseButton::Left,
                    position: at,
                    modifiers: Modifiers::none(),
                    click_count,
                });
            }
        });
    }

    /// Scroll the plays down by `lines` with the wheel, over the middle of the
    /// window.
    pub(super) fn scroll_down(&mut self, lines: f32) {
        self.window.input.wheel(point(px(400.), px(300.)), point(0., -lines));
        self.window.app.settle().unwrap();
    }

    /// Hold the work since it was last counted to `budget`.
    pub(super) fn check_work(&mut self, budget: WorkBudget) {
        budget.check(&self.window.app.take_work()).unwrap_or_else(|error| panic!("{error}"));
    }

    pub(super) fn finish(self) {
        self.window.finish();
    }
}
