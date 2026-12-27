//! The side pane's list of playlists, a playlist's page and what its owner does there.

use std::{collections::HashMap, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCanCreatePlaylist, BridgeCountLabel, BridgeCreditLine, BridgeCreditedName,
    BridgeDurationClock, BridgeDurationUnits, BridgeError, BridgeErrorCategory, BridgeListedTrack,
    BridgeMemberRef, BridgePlayOutcome, BridgePlaylistCard, BridgePlaylistCover,
    BridgePlaylistEntryRow, BridgePlaylistHead, BridgePlaylistListRow, BridgePlaylistSummary,
    BridgeSharing, BridgeTrackDisplay, BridgeTrackList, BridgeTrackRating, BridgeTrackRow,
};
use bae_gpui_bae_kit_services::{ImageStore, LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_views::{
    focus,
    shot_elements::Role,
    view_work_counter::{ViewWorkCounter, WindowWork},
    Presentations,
};
use bae_gpui_fake_core::{FakeImages, FakeLibrary, FakePlaylistPage, FakePlaylists};
use bae_gpui_library_kit::{Commands, TrackDrag};
use bae_gpui_playlists::{
    GpuiPlaylistSheets, GpuiPlaylistsList, GpuiPlaylistsPaneLeadContainer, PlaylistParts,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    drag_payload::TrackDragPayload,
    ui_store::{SheetRequest, UiStore},
};
use bae_gpui_work_budgets::{
    playlist_command, playlist_create, playlist_drag, playlist_drag_step, playlist_drop,
    playlist_edit, playlist_entry_play, playlist_open, playlist_remove, pressing_answer,
    WorkBudget,
};
use gpui::{
    div, point, px, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, Modifiers, MouseButton, ParentElement, Pixels, Point, Render,
    StatefulInteractiveElement, Styled, TestAppContext, Window, WindowAppearance, WindowId,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

mod delete_tests;

type Sheets = GpuiPlaylistSheets<bae_gpui_fake_core::FakeAppHandle>;

type List = GpuiPlaylistsList<
    bae_gpui_fake_core::FakeAppHandle,
    bae_gpui_fake_core::FakeOutputs,
    bae_gpui_fake_core::FakeAlbumCommands,
    FakeImages,
>;

/// The person's own playlist, and one another person made.
pub(super) const OWN: &str = "playlist-playlist-1";
const THEIRS: &str = "playlist-playlist-2";

/// The side pane's Playlists tab: its lead over the list or the open page.
pub(super) struct Pane {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    shown: Option<(Entity<GpuiPlaylistsPaneLeadContainer>, Entity<List>)>,
    /// Presents the sheets the pane asks for, over the window.
    sheets: Option<Entity<Sheets>>,
    /// Tracks listed elsewhere in the window, which a test drags onto the pane.
    tracks: Option<TrackDrag>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let pane = self.shown.clone().map(|(lead, list)| {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(lead)
                .child(div().flex_1().min_h_0().child(list))
        });
        let tracks = self.tracks.clone().map(|tracks| {
            div()
                .id("tracks-elsewhere")
                .debug_selector(|| "tracks-elsewhere".into())
                .absolute()
                .bottom_0()
                .right_0()
                .size(px(30.))
                .on_drag(tracks, |_, _, _, cx| cx.new(|_| gpui::Empty))
        });
        let content =
            div().size_full().relative().children(pane).children(tracks).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

fn card(number: usize, sharing: BridgeSharing) -> BridgePlaylistCard {
    BridgePlaylistCard {
        id: format!("playlist-{number}"),
        name: format!("Playlist Name {number}"),
        sharing,
        track_count: BridgeCountLabel { key: "core.library.track_count".into(), count: 3 },
        cover: BridgePlaylistCover::Single { cover: None },
    }
}

fn entry(number: usize) -> BridgePlaylistEntryRow {
    BridgePlaylistEntryRow {
        position_id: format!("position-{number}"),
        track_row: BridgeTrackRow {
            track: BridgeListedTrack {
                track_id: format!("track-{number}"),
                display: BridgeTrackDisplay {
                    title: format!("Track Title {number}"),
                    artist_line: Some(BridgeCreditLine {
                        names: vec![BridgeCreditedName {
                            name: "Artist Name".into(),
                            link: None,
                            join: None,
                        }],
                    }),
                    album_id: "album-1".into(),
                    release_id: "release-1".into(),
                    album_title: "Album Title".into(),
                    cover_image: None,
                },
                duration_clock: BridgeDurationClock {
                    negative: false,
                    hours: None,
                    minutes: 3,
                    seconds: 0,
                },
                duration_ms: Default::default(),
                rating: BridgeTrackRating::Hidden,
            },
            current: None,
        },
        number: number as u64,
        can_move_up: number > 1,
        can_move_down: number < 3,
    }
}

fn page(card: BridgePlaylistCard, yours: bool) -> FakePlaylistPage {
    FakePlaylistPage {
        head: BridgePlaylistHead {
            summary: BridgePlaylistSummary {
                owner: BridgeMemberRef {
                    member: "member-1".into(),
                    name: "Person Name".into(),
                    initials: "PN".into(),
                    avatar_version: None,
                },
                yours,
                header_sharing: yours.then_some(card.sharing),
                total_duration: Some(BridgeDurationUnits::MinutesOnly { minutes: 9 }),
                card,
            },
            empty: false,
        },
        entries: (1..=3).map(entry).collect(),
    }
}

fn household(library: &mut FakeLibrary) {
    let cards = [card(1, BridgeSharing::Private), card(2, BridgeSharing::Household)];
    library.playlists.rows = cards
        .iter()
        .enumerate()
        .map(|(index, card)| BridgePlaylistListRow { playlist: card.clone(), yours: index == 0 })
        .collect();
    library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    // The third page is the playlist that a create makes.
    let made = card(3, BridgeSharing::Private);
    library.playlists.pages = Arc::new(HashMap::from(
        [(cards[0].clone(), true), (cards[1].clone(), false), (made, true)]
            .map(|(card, yours)| (card.id.clone(), page(card, yours))),
    ));
    library.play = Some(Ok(BridgePlayOutcome::Playing));
    library.playlist_create = Some(Ok("playlist-3".into()));
    library.playlist_write = Some(Ok(()));
    library.tracks_of_choices = Some(Ok(ELSEWHERE.map(str::to_owned).to_vec()));
}

/// The tracks listed elsewhere in the window.
const ELSEWHERE: [&str; 2] = ["track-7", "track-8"];

/// Whether `window` draws the entries of `positions` in that order, top to bottom.
fn drawn_in_order(window: &mut HarnessWindow, positions: [&'static str; 3]) -> bool {
    let tops =
        positions.map(|entry| window.visual.debug_bounds(entry).expect("the entry is drawn").top());
    tops[0] < tops[1] && tops[1] < tops[2]
}

pub(super) struct Stage {
    pub(super) window: ComponentWindow<Pane>,
    ui: Entity<UiStore>,
    /// The session's reads, which a test answers again as core does.
    reads: Arc<FakePlaylists>,
    alert: Entity<AppErrorAlert>,
}

impl Stage {
    /// The list of the household's playlists.
    async fn list() -> Self {
        Self::list_over(|_| {}).await
    }

    /// The list over the household's library as `change` leaves it.
    async fn list_over(change: impl FnOnce(&mut FakeLibrary)) -> Self {
        let window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings, true, window, cx)
            });
            Pane { root, stack, theme, shown: None, sheets: None, tracks: None }
        })
        .await;
        let mut fake = FakeLibrary::new("playlists");
        household(&mut fake);
        change(&mut fake);
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let host = window.app.host.clone();
        let reads = handle.playlist_reads();
        let view = window.window;
        let (ui, alert) = window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |pane, window, cx| {
                    let images = ImageStore::new(
                        Arc::new(FakeImages::new(host.line.clone())),
                        cx.background_executor().clone(),
                    );
                    let services = TrackActionsFixture::new(
                        handle,
                        preset,
                        pane.stack.clone(),
                        pane.theme.clone(),
                        window,
                        cx,
                    );
                    let strings = english().into_entity(cx);
                    let sheets = cx.new(|cx| {
                        GpuiPlaylistSheets::new(
                            services.library.clone(),
                            services.ui.clone(),
                            services.unanswered.clone(),
                            strings.clone(),
                            pane.theme.clone(),
                            pane.stack.clone(),
                            window,
                            cx,
                        )
                    });
                    pane.sheets = Some(sheets);
                    let tracks = ELSEWHERE.map(str::to_owned).to_vec();
                    pane.tracks =
                        TrackDragPayload::new(&services.drags, tracks, BridgeTrackList::Release)
                            .map(Rc::new);
                    let parts = PlaylistParts::new(
                        services.library,
                        services.ui.clone(),
                        services.projections.clone(),
                        services.actions,
                        Rc::new(Commands::new(
                            services.ui.clone(),
                            strings.clone(),
                            services.playback_store,
                            services.unanswered,
                        )),
                        images,
                        strings.clone(),
                        pane.theme.clone(),
                        pane.stack.clone(),
                    );
                    let list = cx.new(|cx| GpuiPlaylistsList::new(parts, window, cx));
                    let lead = cx.new(|cx| {
                        GpuiPlaylistsPaneLeadContainer::new(
                            services.ui.clone(),
                            services.projections,
                            strings,
                            pane.theme.clone(),
                            cx,
                        )
                    });
                    pane.shown = Some((lead, list));
                    cx.notify();
                    (services.ui, services.alert)
                })
            })
            .unwrap();
        window.app.settle().unwrap();
        Self { window, ui, reads, alert }
    }

    /// The same window with the page of the playlist whose row is `row` open.
    pub(super) async fn page(row: &'static str) -> Self {
        let mut stage = Self::list().await;
        stage.click(playlist_open("Open a playlist"), row);
        stage
    }

    fn click(&mut self, budget: WorkBudget, id: &'static str) {
        self.window.counted(budget, |window| window.click(id));
    }

    fn calls(&self, name: &str) -> Vec<String> {
        self.window.app.host.line.arguments(name)
    }

    pub(super) fn shows(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    fn words(&mut self) -> Vec<String> {
        self.window.input.painted_words()
    }

    fn open_playlist(&self) -> Option<String> {
        self.window.app.cx.read(|cx| self.ui.read(cx).open_playlist_id().map(str::to_owned))
    }

    fn sheets(&self) -> Vec<SheetRequest> {
        self.window.app.cx.read(|cx| {
            self.ui.read(cx).sheets().iter().map(|sheet| sheet.request.clone()).collect()
        })
    }

    /// Type `words` into the field with the keys, a key at a time.
    fn type_words(&mut self, words: &str) {
        self.window.type_keys("Type a character", words);
    }

    /// Press the open sheet's *Create* or *Save*.
    fn confirm(&mut self, budget: WorkBudget) {
        self.click(budget, "playlist-sheet-confirm");
    }

    /// Deliver what the reads were given since the last settle.
    fn settle(&mut self) {
        self.window.app.settle().unwrap();
    }

    pub(super) fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        self.window.input.visual.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"))
    }

    /// A point a quarter of the way down the element `id`, or three quarters.
    fn quarter(&mut self, id: &'static str, quarters: f32) -> Point<Pixels> {
        let bounds = self.bounds(id);
        point(bounds.center().x, bounds.top() + bounds.size.height * (quarters / 4.))
    }

    /// Take hold of the middle of `from` and drag it to `to`, without letting
    /// go: a move that starts the drag, then one to `to`.
    pub(super) fn drag(
        &mut self,
        interaction: &'static str,
        from: &'static str,
        to: Point<Pixels>,
    ) {
        let start = self.bounds(from).center();
        self.window.counted(playlist_drag(interaction), |window| {
            let none = Modifiers::none();
            window.visual.simulate_mouse_down(start, MouseButton::Left, none);
            let started = start + point(px(0.), px(8.));
            window.visual.simulate_mouse_move(started, MouseButton::Left, none);
            window.visual.simulate_mouse_move(to, MouseButton::Left, none);
        });
    }

    /// Let go at `at`, after which core answers `answers` times.
    pub(super) fn release(&mut self, interaction: &'static str, at: Point<Pixels>, answers: usize) {
        self.window.counted(playlist_drop(interaction, answers), |window| {
            window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        });
    }

    /// Whether the page draws the entries of `positions` in that order.
    fn order(&mut self, positions: [&'static str; 3]) -> bool {
        drawn_in_order(&mut self.window.input, positions)
    }

    /// Whether the page draws the number `number` beside a row.
    fn numbered(&mut self, number: &str) -> bool {
        self.words().iter().any(|word| word == number)
    }

    /// Let the held move return, after which core's entries come in `order`, and
    /// check that the page draws them so before the write and after each answer of it.
    fn move_returns(&mut self, order: [usize; 3]) {
        let line = self.window.app.host.line.clone();
        let reads = self.reads.clone();
        line.change_on_next_write("move_entry", move || {
            reads.answer_entries("playlist-1", Some(one_track_thrice(order)));
        });
        let positions = order.map(|position| ENTRIES[position - 1]);
        self.window.counted(playlist_command("The write returns"), |window| {
            line.release("move_entry");
            let drawn = line.drawn_at_each_answer(|| {
                window.visual.run_until_parked();
                drawn_in_order(window, positions)
            });
            assert!(drawn.iter().all(|new_place| *new_place), "{drawn:?}");
        });
    }

    fn marks_a_place(&mut self) -> bool {
        self.shows("playlist-insert-line")
    }

    fn shown_error(&self) -> Option<String> {
        self.window.shown_error(&self.alert)
    }

    pub(super) fn finish(self) {
        self.window.finish();
    }
}

pub(super) const ENTRIES: [&str; 3] = ["entry-position-1", "entry-position-2", "entry-position-3"];

/// Three entries that all hold one track, so only its position names a row.
fn one_track_thrice(order: [usize; 3]) -> Vec<BridgePlaylistEntryRow> {
    order
        .into_iter()
        .enumerate()
        .map(|(index, position)| {
            let mut entry = entry(position);
            entry.track_row.track = self::entry(1).track_row.track;
            entry.number = index as u64 + 1;
            entry
        })
        .collect()
}

#[gpui::test]
async fn clicking_a_playlist_opens_its_page(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    assert_eq!(stage.open_playlist().as_deref(), Some("playlist-1"));
    for entry in ["entry-position-1", "entry-position-2", "entry-position-3"] {
        assert!(stage.shows(entry), "{:?}", stage.words());
    }
    assert!(!stage.shows(THEIRS));
    for read in ["subscribe_playlists", "subscribe_playlist_head", "subscribe_playlist_entries"] {
        assert_eq!(stage.calls(read).len(), 1, "{read}");
    }

    // Opened again after an entry left, the page shows no row from before while
    // the read of its entries is unanswered.
    stage.click(WorkBudget::discrete("Back to Playlists"), "playlists-back");
    stage.reads.answer_entries("playlist-1", Some(vec![entry(1), entry(3)]));
    let line = stage.window.app.host.line.clone();
    stage.window.counted(playlist_open("Open a playlist"), |window| {
        window.click(OWN);
        window.visual.run_until_parked();
        // The head answers before the entries.
        assert!(line.hand_on("subscribe_playlist_head"), "the head read owes no answer");
        window.visual.run_until_parked();
        let drawn = ENTRIES.iter().filter(|&&id| window.visual.debug_bounds(id).is_some());
        assert_eq!(drawn.count(), 0, "{:?}", window.painted_words());
    });
    assert!(!stage.shows("entry-position-2"), "{:?}", stage.words());
    assert!(stage.shows("entry-position-1") && stage.shows("entry-position-3"));
    stage.finish();
}

#[gpui::test]
async fn back_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Back to Playlists"), "playlists-back");
    assert!(stage.shows(OWN) && stage.shows(THEIRS));
    assert!(!stage.shows("entry-position-1"));
    assert_eq!(stage.open_playlist(), None);
    stage.finish();
}

#[gpui::test]
async fn new_playlist_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    let request = SheetRequest::NewPlaylist { list: BridgeTrackList::Release, tracks: Vec::new() };
    assert_eq!(stage.sheets(), [request]);
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn create_opens_the_new_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.confirm(playlist_create("Create"));
    assert_eq!(stage.calls("create_of_picked"), ["Release, Evening, Private, []"]);
    assert_eq!(stage.open_playlist().as_deref(), Some("playlist-3"));
    assert!(!stage.shows("sheet") && stage.shows("entry-position-1"), "{:?}", stage.words());
    assert!(stage.words().iter().any(|words| words == "Playlist Name 3"), "{:?}", stage.words());
    assert!(stage.sheets().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_blank_name_creates_nothing(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("  ");
    stage.window.input("Press Enter", |window| window.visual.simulate_keystrokes("enter"));
    assert!(stage.calls("create_of_picked").is_empty());
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_create_does_not_open_the_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.window.app.host.line.hold("create_of_picked");
    stage.confirm(playlist_command("Create"));
    assert_eq!(stage.calls("create_of_picked").len(), 1);
    stage.click(WorkBudget::discrete("Cancel"), "playlist-sheet-cancel");
    stage.window.app.host.line.release("create_of_picked");
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(!stage.shows("sheet") && stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn escape_closes_the_sheet_while_create_runs(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.window.app.host.line.hold("create_of_picked");
    stage.confirm(playlist_command("Create"));
    stage.window.input("Press Escape", |window| window.visual.simulate_keystrokes("escape"));
    assert!(!stage.shows("sheet") && stage.shows(THEIRS), "{:?}", stage.words());
    assert_eq!(stage.calls("create_of_picked").len(), 1);
    stage.window.app.host.line.release("create_of_picked");
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn a_failed_create_stays_in_the_sheet(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| library.playlist_create = Some(Err(busy()))).await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.confirm(playlist_command("Create"));
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.words().iter().any(|words| words == "Details"), "{:?}", stage.words());
    assert_eq!(stage.open_playlist(), None);
    stage.finish();
}

#[gpui::test]
async fn play_plays_the_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(playlist_command("Play"), "playlist-play");
    assert_eq!(stage.calls("play_playlist"), ["playlist-1, None, false"]);
    stage.finish();
}

#[gpui::test]
async fn shuffle_plays_the_playlist_shuffled(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(playlist_command("Shuffle"), "menu-line-0");
    assert_eq!(stage.calls("play_playlist"), ["playlist-1, None, true"]);
    stage.finish();
}

mod saving_renames_the_playlist {
    use super::*;

    #[gpui::test]
    async fn edit_opens_the_sheet(_cx: &mut TestAppContext) {
        let mut stage = Stage::page(OWN).await;
        stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
        stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
        let request = SheetRequest::EditPlaylist {
            playlist_id: "playlist-1".into(),
            name: "Playlist Name 1".into(),
            sharing: BridgeSharing::Private,
        };
        assert_eq!(stage.sheets(), [request]);
        assert!(stage.shows("sheet"), "{:?}", stage.words());
        stage.finish();
    }

    #[gpui::test]
    async fn save_writes_the_name_and_who_sees_it(_cx: &mut TestAppContext) {
        let mut stage = Stage::page(OWN).await;
        stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
        stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
        stage.type_words("Renamed");
        stage.window.input.activate_accessibility();
        stage.settle();
        stage.window.counted(WorkBudget::discrete("Everyone"), |window| {
            window.screen_reader_click("RadioButton", "Everyone")
        });
        let reads = stage.reads.clone();
        stage.window.app.host.line.change_on_next_write("edit", move || {
            let mut renamed = card(1, BridgeSharing::Household);
            renamed.name = "Renamed".into();
            reads.answer_head("playlist-1", Some(page(renamed, true).head));
        });
        stage.confirm(
            playlist_command("Save").allow_draws(
                4,
                "GPUI draws the press, the release, the new head and core's answer",
            ),
        );
        assert_eq!(stage.calls("edit"), ["playlist-1, Renamed, Household"]);
        assert!(!stage.shows("sheet"), "{:?}", stage.words());
        let words = stage.words();
        assert!(words.iter().any(|words| words == "Renamed"), "{words:?}");
        assert!(!words.iter().any(|words| words == "Playlist Name 1"), "{words:?}");
        stage.finish();
    }
}

#[gpui::test]
async fn escape_closes_the_sheet_a_menu_opened_while_save_runs(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
    stage.type_words("Renamed");
    stage.window.app.host.line.hold("edit");
    stage.confirm(playlist_command("Save"));
    stage.window.input("Press Escape", |window| window.visual.simulate_keystrokes("escape"));
    assert!(!stage.shows("sheet") && stage.shows("entry-position-1"), "{:?}", stage.words());
    assert_eq!(stage.calls("edit").len(), 1);
    stage.window.app.host.line.release("edit");
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn double_click_plays_from_the_entry(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let budget = playlist_entry_play("Double-click an entry");
    stage.window.counted(budget, |window| {
        let bounds = window.visual.debug_bounds("entry-position-2").expect("the entry is drawn");
        window.visual.simulate_click(bounds.center(), Modifiers::none());
        window.visual.simulate_event(gpui::MouseDownEvent {
            position: bounds.center(),
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
        window.visual.simulate_event(gpui::MouseUpEvent {
            position: bounds.center(),
            button: MouseButton::Left,
            click_count: 2,
            ..Default::default()
        });
    });
    assert_eq!(stage.calls("play_playlist"), [r#"playlist-1, Some("position-2"), false"#]);
    stage.finish();
}

#[gpui::test]
async fn removing_takes_the_entry_off(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.window.input("Open the entry's menu", |window| {
        let bounds = window.visual.debug_bounds("entry-position-2").expect("the entry is drawn");
        let at = bounds.origin + point(px(10.), px(10.));
        window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    });
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    let reads = stage.reads.clone();
    stage.window.counted(playlist_remove("Remove from playlist"), |window| {
        window.screen_reader_click("MenuItemRadio", "Remove from playlist");
        reads.answer_entries("playlist-1", Some(vec![entry(1), entry(3)]));
    });
    assert_eq!(stage.calls("remove_entry"), ["playlist-1, position-2"]);
    assert!(!stage.shows("entry-position-2"), "{:?}", stage.words());
    assert!(stage.shows("entry-position-1") && stage.shows("entry-position-3"));
    stage.finish();
}

fn busy() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "Test read failure".into(),
    }
}

#[gpui::test]
async fn retry_reads_a_failed_list_again(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.reads.answer_rows(Err(busy()));
    stage.settle();
    assert!(!stage.shows(OWN), "{:?}", stage.words());
    stage.window.input.activate_accessibility();
    stage.settle();
    stage
        .window
        .counted(playlist_command("Retry"), |window| window.screen_reader_click("Button", "Retry"));
    assert!(stage.shows(OWN) && stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn retry_reads_a_failed_page_again(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.fail_entries("playlist-1", busy());
    stage.settle();
    assert!(!stage.shows("entry-position-1"), "{:?}", stage.words());
    stage.window.input.activate_accessibility();
    stage.settle();
    stage
        .window
        .counted(playlist_open("Retry"), |window| window.screen_reader_click("Button", "Retry"));
    assert!(stage.shows("entry-position-1"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn another_persons_playlist_is_not_edited_or_deleted(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(THEIRS).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    assert!(stage.shows("menu-line-0"));
    assert!(!stage.shows("menu-line-1"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn dragging_an_entry_draws_its_new_place_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_entries("playlist-1", Some(one_track_thrice([1, 2, 3])));
    stage.settle();
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    assert!(stage.marks_a_place());
    // The dragged copy hangs the entry's number, as its row does.
    let thirds = stage.words().into_iter().filter(|word| word == "3").count();
    assert_eq!(thirds, 2, "{:?}", stage.words());
    assert!(stage.calls("move_entry").is_empty());
    stage.release("Drop it", above_the_first, 0);
    assert_eq!(
        stage.calls("move_entry"),
        [r#"playlist-1, position-3, Beside { place: Before { position_id: "position-1" } }"#]
    );
    assert!(stage.order([ENTRIES[2], ENTRIES[0], ENTRIES[1]]), "{:?}", stage.words());
    assert!(!stage.numbered("1") && !stage.numbered("2"), "{:?}", stage.words());
    assert!(!stage.marks_a_place());
    stage.move_returns([3, 1, 2]);
    assert!(stage.numbered("1") && stage.numbered("2"), "{:?}", stage.words());

    // The entry that is now first goes back below the last one.
    line.hold("move_entry");
    let below_the_last = stage.quarter(ENTRIES[1], 3.);
    stage.drag("Drag the first entry below the last", ENTRIES[2], below_the_last);
    stage.release("Drop it", below_the_last, 0);
    assert_eq!(
        stage.calls("move_entry")[1..],
        [r#"playlist-1, position-3, Beside { place: After { position_id: "position-2" } }"#]
    );
    assert!(stage.order(ENTRIES), "{:?}", stage.words());
    stage.move_returns([1, 2, 3]);
    stage.finish();
}

#[gpui::test]
async fn dropping_an_entry_beside_its_own_place_writes_nothing(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_third = stage.quarter(ENTRIES[2], 1.);
    stage.drag("Drag the second entry onto its own place", ENTRIES[1], above_the_third);
    assert!(!stage.marks_a_place());
    stage.release("Drop it", above_the_third, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn an_entry_dropped_outside_the_page_stays(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let outside = point(stage.bounds(ENTRIES[0]).center().x, px(4.));
    stage.drag("Drag the third entry off the page", ENTRIES[2], outside);
    assert!(!stage.marks_a_place());
    stage.release("Drop it", outside, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES) && stage.numbered("3"));
    stage.finish();
}

#[gpui::test]
async fn a_move_that_fails_puts_the_row_back(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| {
        library.playlist_write = Some(Err(busy()));
    })
    .await;
    stage.click(playlist_open("Open a playlist"), OWN);
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let below_the_third = stage.quarter(ENTRIES[2], 3.);
    stage.drag("Drag the first entry below the third", ENTRIES[0], below_the_third);
    stage.release("Drop it", below_the_third, 0);
    assert!(stage.order([ENTRIES[1], ENTRIES[2], ENTRIES[0]]));
    stage.window.counted(playlist_command("The write fails"), |_| line.release("move_entry"));
    assert!(stage.order(ENTRIES), "{:?}", stage.words());
    assert!(stage.shown_error().is_some());
    stage.finish();
}

#[gpui::test]
async fn a_read_that_fails_during_a_move_takes_the_rows_away(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let line = stage.window.app.host.line.clone();
    line.hold("move_entry");
    let below_the_third = stage.quarter(ENTRIES[2], 3.);
    stage.drag("Drag the first entry below the third", ENTRIES[0], below_the_third);
    stage.release("Drop it", below_the_third, 0);
    stage.reads.fail_entries("playlist-1", busy());
    stage.settle();
    assert!(ENTRIES.iter().all(|entry| !stage.shows(entry)), "{:?}", stage.words());
    line.release("move_entry");
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn a_playlist_that_stops_being_yours_mid_drag_takes_no_drop(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let above_the_first = stage.quarter(ENTRIES[0], 1.);
    stage.drag("Drag the third entry above the first", ENTRIES[2], above_the_first);
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), false).head));
    stage.settle();
    stage.release("Drop it", above_the_first, 0);
    assert!(stage.calls("move_entry").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_between_entries_are_added_there(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let line = stage.window.app.host.line.clone();
    line.hold("insert_tracks");
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(stage.marks_a_place());
    stage.release("Drop them", below_the_first, 1);
    assert_eq!(
        stage.calls("insert_tracks"),
        [
            r#"playlist-1, ["track-7", "track-8"], Beside { place: After { position_id: "position-1" } }"#
        ]
    );
    // The line stays where the tracks go until the write returns.
    assert!(stage.marks_a_place());
    stage.window.counted(playlist_command("The write returns"), |_| line.release("insert_tracks"));
    assert!(!stage.marks_a_place());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_that_stops_being_yours_mid_drag_takes_no_tracks(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(stage.marks_a_place());
    stage.reads.answer_head("playlist-1", Some(page(card(1, BridgeSharing::Private), false).head));
    stage.settle();
    assert!(!stage.marks_a_place());
    let below_the_second = stage.quarter(ENTRIES[1], 3.);
    stage.window.counted(playlist_drag_step(), |window| {
        let none = Modifiers::none();
        window.visual.simulate_mouse_move(below_the_second, MouseButton::Left, none);
    });
    assert!(!stage.marks_a_place());
    stage.release("Drop them", below_the_second, 0);
    assert!(stage.calls("insert_tracks").is_empty());
    assert!(stage.order(ENTRIES));
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_on_an_empty_playlist_start_it(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| {
        let pages = Arc::get_mut(&mut library.playlists.pages).expect("no read shares the pages");
        let own = pages.get_mut("playlist-1").expect("the person's playlist has a page");
        own.entries.clear();
        own.head.empty = true;
    })
    .await;
    stage.click(playlist_open("Open a playlist"), OWN);
    let under_the_head = point(stage.bounds("playlist-options").left(), px(400.));
    stage.drag("Drag tracks onto the empty playlist", "tracks-elsewhere", under_the_head);
    assert!(stage.marks_a_place());
    stage.release("Drop them", under_the_head, 1);
    assert_eq!(stage.calls("insert_tracks"), [r#"playlist-1, ["track-7", "track-8"], Start"#]);
    stage.finish();
}

#[gpui::test]
async fn another_persons_playlist_takes_no_tracks(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(THEIRS).await;
    let below_the_first = stage.quarter(ENTRIES[0], 3.);
    stage.drag("Drag tracks below the first entry", "tracks-elsewhere", below_the_first);
    assert!(!stage.marks_a_place());
    stage.release("Drop them", below_the_first, 0);
    assert!(stage.calls("insert_tracks").is_empty());
    stage.finish();
}

#[gpui::test]
async fn tracks_dropped_on_a_playlists_row_go_to_its_end(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    let row = stage.bounds(OWN).center();
    stage.drag("Drag tracks onto a playlist", "tracks-elsewhere", row);
    // The playlist's row alone is marked, until the drop.
    assert!(stage.bounds("row-drop-mark").contains(&row));
    stage.release("Drop them", row, 1);
    assert!(!stage.shows("row-drop-mark"));
    assert_eq!(stage.calls("append_tracks"), [r#"playlist-1, ["track-7", "track-8"]"#]);
    let theirs = stage.bounds(THEIRS).center();
    stage.drag("Drag tracks onto another person's playlist", "tracks-elsewhere", theirs);
    assert!(!stage.shows("row-drop-mark"));
    stage.release("Drop them", theirs, 0);
    assert_eq!(stage.calls("append_tracks").len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_person_without_a_profile_makes_no_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| {
        library.playlists.rows.clear();
        library.playlists.can_create = BridgeCanCreatePlaylist { can_create: false };
    })
    .await;
    let words = stage.words();
    assert!(
        words.iter().any(|word| word == "Playlists appear once you have a profile."),
        "{words:?}"
    );
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    assert!(stage.sheets().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_hears_each_playlist_as_one_button(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.window.input.activate_accessibility();
    stage.settle();
    let buttons: Vec<String> = stage
        .window
        .input
        .painted_elements()
        .into_iter()
        .filter(|(role, name, _)| *role == Role::Button && name.starts_with("Playlist Name"))
        .map(|(_, name, _)| name)
        .collect();
    assert_eq!(
        buttons,
        ["Playlist Name 1, 3 tracks · Only me", "Playlist Name 2, 3 tracks · Everyone"]
    );
    stage.finish();
}

#[gpui::test]
async fn a_rename_made_elsewhere_redraws_no_entry(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let mut head = page(card(1, BridgeSharing::Private), true).head;
    head.summary.card.name = "Renamed Playlist".into();
    let reads = stage.reads.clone();
    let work = stage.window.app.counted(pressing_answer("The head answers"), |_| {
        reads.answer_head("playlist-1", Some(head));
    });
    assert_eq!(entry_renders(&work), 0);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Renamed Playlist"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn a_rating_made_elsewhere_redraws_its_row_alone(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    let mut entries: Vec<_> = (1..=3).map(entry).collect();
    entries[1].track_row.track.rating = BridgeTrackRating::Heart { hearted: true };
    let reads = stage.reads.clone();
    let work = stage.window.app.counted(pressing_answer("The entries answer"), |_| {
        reads.answer_entries("playlist-1", Some(entries));
    });
    assert_eq!(entry_renders(&work), 1);
    stage.finish();
}

/// How many times entries' rows rendered in `work`.
fn entry_renders(work: &HashMap<WindowId, WindowWork>) -> usize {
    work.values()
        .flat_map(|window| &window.renders)
        .filter(|(view, _)| view.ends_with("::PlaylistEntryView"))
        .flat_map(|(_, instances)| instances.values())
        .sum()
}
