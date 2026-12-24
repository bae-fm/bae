//! The side pane's list of playlists, a playlist's page and what its owner does there.

use std::{collections::HashMap, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCanCreatePlaylist, BridgeCountLabel, BridgeCreditLine, BridgeCreditedName,
    BridgeDurationClock, BridgeDurationUnits, BridgeError, BridgeErrorCategory, BridgeListedTrack,
    BridgeMemberRef, BridgePlayOutcome, BridgePlaylistCard, BridgePlaylistCover,
    BridgePlaylistEntryRow, BridgePlaylistHead, BridgePlaylistListRow, BridgePlaylistSummary,
    BridgeSharing, BridgeTrackDisplay, BridgeTrackList, BridgeTrackRating, BridgeTrackRow,
};
use bae_gpui_bae_kit_services::{ImageStore, LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeImages, FakeLibrary, FakePlaylistPage, FakePlaylists};
use bae_gpui_library_kit::Commands;
use bae_gpui_playlists::{
    GpuiPlaylistSheets, GpuiPlaylistsList, GpuiPlaylistsPaneLeadContainer, PlaylistParts,
};
use bae_gpui_services::ui_store::{SheetRequest, UiStore};
use bae_gpui_work_budgets::{
    playlist_command, playlist_create, playlist_edit, playlist_entry_play, playlist_open,
    playlist_remove, WorkBudget,
};
use gpui::{
    div, point, px, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers, MouseButton,
    ParentElement, Render, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

type Sheets = GpuiPlaylistSheets<bae_gpui_fake_core::FakeAppHandle>;

type List = GpuiPlaylistsList<
    bae_gpui_fake_core::FakeAppHandle,
    bae_gpui_fake_core::FakeOutputs,
    bae_gpui_fake_core::FakeAlbumCommands,
    FakeImages,
>;

/// The person's own playlist, and one another person made.
const OWN: &str = "playlist-playlist-1";
const THEIRS: &str = "playlist-playlist-2";

/// The side pane's Playlists tab: its lead over the list or the open page.
struct Pane {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    shown: Option<(Entity<GpuiPlaylistsPaneLeadContainer>, Entity<List>)>,
    /// Presents the sheets the pane asks for, over the window.
    sheets: Option<Entity<Sheets>>,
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
        let content = div().size_full().relative().children(pane).child(self.stack.clone());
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
                    artist_line: BridgeCreditLine {
                        names: vec![BridgeCreditedName {
                            name: "Artist Name".into(),
                            link: None,
                            join: None,
                        }],
                    },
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
}

struct Stage {
    window: ComponentWindow<Pane>,
    ui: Entity<UiStore>,
    /// The session's reads, which a test answers again as core does.
    reads: Arc<FakePlaylists>,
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
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings, true, window, cx)
            });
            Pane { root, stack, theme, shown: None, sheets: None }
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
        let ui = window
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
                        host,
                        preset,
                        pane.stack.clone(),
                        pane.theme.clone(),
                        window,
                        cx,
                    );
                    let strings = cx.new(|_| english());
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
                    let list = cx.new(|cx| GpuiPlaylistsList::new(parts, cx));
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
                    services.ui
                })
            })
            .unwrap();
        window.app.settle().unwrap();
        Self { window, ui, reads }
    }

    /// The same window with the page of the playlist whose row is `row` open.
    async fn page(row: &'static str) -> Self {
        let mut stage = Self::list().await;
        stage.click(playlist_open("Open a playlist"), row);
        stage
    }

    fn click(&mut self, budget: WorkBudget, id: &'static str) {
        self.window.counted(budget, |window| window.click(id));
    }

    fn calls(&self, name: &str) -> Vec<String> {
        let calls = self.window.app.host.line.calls();
        calls.into_iter().filter(|call| call.name == name).map(|call| call.arguments).collect()
    }

    fn shows(&mut self, id: &'static str) -> bool {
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
        for character in words.chars() {
            self.window
                .input("Type a character", |window| window.type_text(&character.to_string()));
        }
    }

    /// Press the open sheet's *Create* or *Save*.
    fn confirm(&mut self, budget: WorkBudget) {
        self.click(budget, "playlist-sheet-confirm");
    }

    /// Deliver what the reads were given since the last settle.
    fn settle(&mut self) {
        self.window.app.settle().unwrap();
    }

    fn finish(self) {
        self.window.finish();
    }
}

#[gpui::test]
async fn clicking_a_playlist_opens_its_page(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    assert_eq!(stage.open_playlist().as_deref(), Some("playlist-1"));
    for entry in ["entry-position-1", "entry-position-2", "entry-position-3"] {
        assert!(stage.shows(entry), "{:?}", stage.words());
    }
    assert!(!stage.shows(THEIRS));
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
async fn saving_renames_the_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
    stage.type_words("Renamed");
    stage.window.input.activate_accessibility();
    stage.settle();
    stage.window.counted(WorkBudget::discrete("Everyone"), |window| {
        window.screen_reader_click("RadioButton", "Everyone")
    });
    stage.confirm(playlist_command("Save"));
    assert_eq!(stage.calls("edit"), ["playlist-1, Renamed, Household"]);
    assert!(!stage.shows("sheet"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn deleting_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(WorkBudget::discrete("Delete playlist…"), "menu-line-2");
    assert!(stage.calls("delete").is_empty(), "nothing is deleted before the person says so");
    stage.click(playlist_command("Delete"), "alert-answer-0");
    assert_eq!(stage.calls("delete"), ["playlist-1"]);
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS));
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
        reads.answer_entries("playlist-1", vec![entry(1), entry(3)]);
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
async fn a_playlist_deleted_elsewhere_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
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
