//! A list's track menu, picks and Credits, over plain rows of the test window.

use std::{cell::RefCell, num::NonZeroU32, rc::Rc, sync::Arc};

use bae_gpui_album_tracks::TrackSaveAs;
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCreditRole, BridgeCreditedName, BridgeCreditsSection, BridgeDetailsCredit, BridgeError,
    BridgeListedTrack, BridgeNameLink, BridgePersonLink, BridgePlayOutcome, BridgeSavePreset,
    BridgeTermLabel, BridgeTrackCredits, BridgeTrackDisplay, BridgeTrackList, BridgeTrackRating,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    Library, LibraryProjectionStore, PlaybackStore, PreparedLibrary, QueueItemsAdded,
};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::{
    focus, view_work_counter::ViewWorkCounter, AnchorBounds, Presentations,
};
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAnswers, FakeAppHandle, FakeLibrary, FakeOutputs, FakeStream,
    OwedAnswers,
};
use bae_gpui_library_kit::{Dropped, ListedTrackActions, ListedTrackRow, QueueActions, TrackDrag};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    drag_payload::DragSession,
    outputs::Outputs,
    ui_store::{LibraryPage, UiStore},
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    Modifiers, MouseButton, ParentElement, Render, SharedString, Styled, TestAppContext, Window,
    WindowAppearance,
};

use crate::{component_window::ComponentWindow, test_strings::english};

type Actions = ListedTrackActions<FakeAppHandle, FakeOutputs, FakeAlbumCommands>;

const ROWS: [&str; 3] = ["row-1", "row-2", "row-3"];

fn list() -> BridgeTrackList {
    BridgeTrackList::Playlist { playlist_id: "playlist-1".into() }
}

fn track(number: usize, rating: BridgeTrackRating) -> BridgeListedTrack {
    BridgeListedTrack {
        track_id: format!("track-{number}"),
        display: BridgeTrackDisplay {
            title: format!("Track Title {number}"),
            artist_line: bae_gpui_bae_kit::BridgeCreditLine {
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
        duration_clock: bae_gpui_bae_kit::BridgeDurationClock {
            negative: false,
            hours: None,
            minutes: 3,
            seconds: 0,
        },
        duration_ms: Default::default(),
        rating,
    }
}

fn credits(number: usize, person: &str) -> BridgeTrackCredits {
    BridgeTrackCredits {
        track_id: format!("track-{number}"),
        title: format!("Track Title {number}"),
        position_text: number.to_string(),
        sections: vec![BridgeCreditsSection::Musicians {
            credits: vec![BridgeDetailsCredit {
                role: BridgeCreditRole {
                    role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                    qualifiers: Vec::new(),
                },
                people: vec![BridgeNameLink {
                    name: person.into(),
                    link: BridgePersonLink::Artist { id: "artist-1".into() },
                    picture: None,
                }],
                picture: None,
                tracks: None,
            }],
        }],
    }
}

/// One plain row for each track, which its list's menu and picks wrap.
struct Rows {
    actions: Actions,
    queue: Rc<QueueActions<FakeAppHandle>>,
    tracks: Vec<(BridgeListedTrack, FocusHandle, AnchorBounds)>,
    /// The rating each row drew last.
    drawn: Rc<RefCell<Vec<BridgeTrackRating>>>,
}

struct TrackRows {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    rows: Option<Rows>,
}

impl Render for TrackRows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let rows: Vec<_> = self
            .rows
            .iter()
            .flat_map(|rows| {
                rows.tracks.iter().enumerate().map(|(index, (track, focus, anchor))| {
                    let rating = rows.actions.shown_rating(track, cx);
                    rows.drawn.borrow_mut()[index] = rating;
                    let id = ROWS[index];
                    let row = div()
                        .id(SharedString::from(id))
                        .debug_selector(move || id.into())
                        .h(px(30.))
                        .w(px(300.))
                        .child(track.display.title.clone());
                    let actions = &rows.actions;
                    let track_id = track.track_id.clone();
                    let row = actions.attach_picks(row, track_id, list(), true, window, cx);
                    let listed = ListedTrackRow::Listed {
                        track: track.clone(),
                        list: list(),
                        play: None,
                        removal: None,
                    };
                    actions.attach_menu(row, listed, focus.clone(), anchor.clone())
                })
            })
            .collect();
        let drop = self.rows.as_ref().map(|rows| {
            let queue = rows.queue.clone();
            div()
                .id("queue-drop")
                .debug_selector(|| "queue-drop".into())
                .h(px(50.))
                .w(px(300.))
                .on_drop(move |drag: &TrackDrag, window, cx| {
                    queue.add_dropped(&Dropped::Tracks(drag.clone()), window, cx)
                })
        });
        let content =
            div().size_full().relative().children(rows).children(drop).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Stage {
    window: ComponentWindow<TrackRows>,
    ui: Entity<UiStore>,
    alert: Entity<AppErrorAlert>,
    drawn: Rc<RefCell<Vec<BridgeTrackRating>>>,
    queue: Rc<QueueActions<FakeAppHandle>>,
    session: Rc<DragSession>,
    /// The count of each add to the queue that the queue button shows.
    added: Rc<RefCell<Vec<u32>>>,
}

impl Stage {
    async fn open(rating: BridgeTrackRating, library: impl FnOnce(&mut FakeLibrary)) -> Self {
        let window = ComponentWindow::open(|window, cx| {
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
            TrackRows { root, stack, theme, rows: None }
        })
        .await;
        let mut fake = FakeLibrary::new("tracks");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_add = Some(Ok(NonZeroU32::new(3)));
        library(&mut fake);
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let drawn = Rc::new(RefCell::new(vec![rating; ROWS.len()]));
        let added = Rc::<RefCell<Vec<u32>>>::default();
        let host = window.app.host.clone();
        let view = window.window;
        let session = Rc::new(DragSession::default());
        let drags = session.clone();
        let (ui, alert, queue) = window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |stage, window, cx| {
                    let strings = cx.new(|_| english());
                    let unanswered = UnansweredCount::default();
                    let alert = cx.new(AppErrorAlert::new);
                    let window_id = window.window_handle().window_id();
                    alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
                    let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
                    let projections = cx.new(|cx| {
                        LibraryProjectionStore::new(
                            unanswered.clone(),
                            Rc::new(english()),
                            |error| panic!("{error}"),
                            cx,
                        )
                    });
                    // The buffered feed has its own line: these rows buffer nothing.
                    let (buffered, _feed) = LatestStream::track_buffered(
                        FakeStream::new(&OwedAnswers::default(), "feed_track_buffered"),
                        |error, _| panic!("the buffered feed failed ({error})"),
                        cx,
                    );
                    let playback_store = cx.new(|cx| {
                        PlaybackStore::new(
                            buffered,
                            unanswered.clone(),
                            |error| panic!("an upcoming read did not close ({error})"),
                            cx,
                        )
                    });
                    let counts = added.clone();
                    cx.subscribe(&playback_store, move |_, _, event: &QueueItemsAdded, _| {
                        counts.borrow_mut().push(event.0.get());
                    })
                    .detach();
                    let calls = handle.outputs(host);
                    let save_as = TrackSaveAs {
                        export: handle.export(),
                        outputs: cx.new(|_| Outputs::new(calls)),
                        last_save_preset: cx.new(|_| -> BridgeSavePreset { preset }),
                        open_formats: Rc::new(|_, _| panic!("no sheet opens Settings")),
                        choose_file: Rc::new(|_, _, _, _, _| None),
                        stack: stage.stack.clone(),
                        theme: stage.theme.clone(),
                        strings: strings.clone(),
                    };
                    let library = Rc::new(Library::new(
                        handle.clone(),
                        Arc::new(RecordingBugReporter::default()),
                    ));
                    let queue = Rc::new(QueueActions::new(
                        library.clone(),
                        ui.clone(),
                        strings.clone(),
                        playback_store.clone(),
                        drags.clone(),
                        unanswered.clone(),
                    ));
                    let actions = ListedTrackActions::new(
                        library,
                        ui.clone(),
                        projections,
                        playback_store,
                        save_as,
                        drags,
                        unanswered,
                        Rc::new(|error| panic!("{error}")),
                        cx,
                    );
                    let tracks = (1..=ROWS.len())
                        .map(|number| {
                            let focus = cx.focus_handle().tab_stop(true);
                            (track(number, rating), focus, AnchorBounds::default())
                        })
                        .collect();
                    stage.rows =
                        Some(Rows { actions, queue: queue.clone(), tracks, drawn: drawn.clone() });
                    cx.notify();
                    (ui, alert, queue)
                })
            })
            .unwrap();
        window.app.settle().unwrap();
        Self { window, ui, alert, drawn, queue, session, added }
    }

    fn click_row(&mut self, id: &'static str, modifiers: Modifiers) {
        self.window.input("Click a row", |window| {
            let bounds = window.visual.debug_bounds(id).expect("the row is drawn");
            window.visual.simulate_click(bounds.center(), modifiers);
        });
    }

    fn open_menu(&mut self, id: &'static str) {
        self.window.input("Open a row's menu", |window| {
            let bounds = window.visual.debug_bounds(id).expect("the row is drawn");
            let at = bounds.origin + point(px(10.), px(10.));
            window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
            window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        });
    }

    /// Choose a line of the open menu, which may draw once more for each answer
    /// it shows.
    fn choose(&mut self, line: &'static str, answers: usize) {
        let budget = WorkBudget::discrete("Choose a menu line")
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.window.counted(budget, |window| window.click(line));
    }

    fn calls(&self, name: &str) -> Vec<String> {
        let calls = self.window.app.host.line.calls();
        calls.into_iter().filter(|call| call.name == name).map(|call| call.arguments).collect()
    }

    fn picked(&self) -> Vec<String> {
        self.window.app.cx.read(|cx| self.ui.read(cx).picked_tracks(cx).iter().cloned().collect())
    }

    fn shown_error(&mut self) -> Option<String> {
        let id = self.window.window.window_id();
        self.window
            .app
            .cx
            .read(|cx| self.alert.read(cx).shown(id).map(|shown| shown.error.line.clone()))
    }

    fn page(&self) -> Option<LibraryPage> {
        self.window.app.cx.read(|cx| self.ui.read(cx).library_pages().last().cloned())
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    fn finish(self) {
        self.window.finish();
    }
}

#[gpui::test]
async fn reverse_picks_send_one_queue_command(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(BridgeTrackRating::Hidden, |_| {}).await;
    for row in ["row-3", "row-2", "row-1"] {
        stage.click_row(row, Modifiers::control());
    }
    assert_eq!(stage.picked(), ["track-1", "track-2", "track-3"]);

    stage.open_menu("row-1");
    // Play 3 tracks, Play next, Add to queue.
    stage.choose("menu-line-2", 0);

    let tracks = ["track-1", "track-2", "track-3"];
    assert_eq!(stage.calls("add_picked_to_queue"), [format!("{:?}, {tracks:?}", list())]);
    assert_eq!(*stage.added.borrow(), [3]);
    stage.finish();
}

#[gpui::test]
async fn failed_heart_write_returns_the_row_to_its_stored_heart(_cx: &mut TestAppContext) {
    let stored = BridgeTrackRating::Heart { hearted: false };
    let mut stage = Stage::open(stored, |library| {
        library.album_writes.write = Some(Err(BridgeError::internal("The write failed")));
    })
    .await;
    stage.window.app.host.line.hold("set_hearted");

    stage.open_menu("row-1");
    // Play, Play next, Add to queue, a divider, Add heart.
    stage.choose("menu-line-4", 0);
    assert_eq!(stage.drawn.borrow()[0], BridgeTrackRating::Heart { hearted: true });
    assert_eq!(stage.shown_error(), None);

    let line = stage.window.app.host.line.clone();
    stage.window.counted(WorkBudget::discrete("Answer the write"), |_| {
        line.release("set_hearted");
    });

    assert_eq!(stage.drawn.borrow()[0], stored);
    assert!(stage.shown_error().is_some());
    stage.finish();
}

#[gpui::test]
async fn shift_click_picks_the_rows_between_and_a_click_clears(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(BridgeTrackRating::Hidden, |library| {
        let range = ["track-1", "track-2", "track-3"].map(str::to_owned).to_vec();
        library.track_lists.range = Some(Ok(range));
    })
    .await;
    stage.click_row("row-1", Modifiers::control());
    let budget = WorkBudget::discrete("Shift-click a row")
        .allow_draws(3, "GPUI draws the press, the release and the range core answers");
    stage.window.counted(budget, |window| {
        let bounds = window.visual.debug_bounds("row-3").expect("the row is drawn");
        window.visual.simulate_click(bounds.center(), Modifiers::shift());
    });
    assert_eq!(stage.picked(), ["track-1", "track-2", "track-3"]);
    assert_eq!(stage.calls("ids_between"), [format!("{:?}, track-1, track-3", list())]);

    stage.click_row("row-2", Modifiers::none());
    assert!(stage.picked().is_empty());
    stage.finish();
}

#[gpui::test]
async fn play_on_one_track_plays_its_release_from_it(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(BridgeTrackRating::Hidden, |_| {}).await;
    stage.open_menu("row-2");
    stage.choose("menu-line-0", 0);
    assert_eq!(stage.calls("play_release"), [r#"release-1, Some("track-2"), false"#]);
    stage.finish();
}

/// Open the Credits of the row's track from its menu, over a library whose
/// Credits answer as `answers` set them.
async fn credits_stage(
    answers: impl FnOnce(&mut FakeAnswers<String, Option<BridgeTrackCredits>>),
) -> Stage {
    Stage::open(BridgeTrackRating::Hidden, |library| {
        let mut credits = FakeAnswers::default();
        answers(&mut credits);
        library.albums.credits = Arc::new(credits);
    })
    .await
}

/// Play, Play next, Add to queue, a divider, Credits.
const CREDITS_LINE: &str = "menu-line-4";

#[gpui::test]
async fn credits_show_their_first_answer_and_a_name_opens_its_person(_cx: &mut TestAppContext) {
    let mut stage = credits_stage(|answers| {
        answers.set("track-1".into(), vec![Ok(Some(credits(1, "Juno Vale")))]);
    })
    .await;
    stage.open_menu("row-1");
    stage.choose(CREDITS_LINE, 1);
    let painted = stage.window.input.painted_texts();
    let texts: Vec<_> = painted.iter().map(|(text, _)| text.as_str()).collect();
    for text in ["Track Title 1", "Track 1", "Musicians", "Juno Vale", "Piano"] {
        assert!(texts.contains(&text), "{text} is not in {texts:?}");
    }

    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();
    let tree = stage.window.input.tree();
    let nodes: Vec<_> = tree["nodes"].as_object().unwrap().values().collect();
    for (role, label) in [("Group", "Musicians"), ("Link", "Juno Vale")] {
        assert!(
            nodes.iter().any(|node| node["aria"]["role"] == role && node["aria"]["label"] == label),
            "no {role} named {label}: {tree}"
        );
    }

    stage.choose("track-credit-0-0-0", 0);
    assert!(!stage.shows("track-credits"));
    assert_eq!(stage.page(), Some(LibraryPage::Person("artist-1".into())));
    stage.finish();
}

#[gpui::test]
async fn credits_ignore_a_late_answer_for_an_earlier_track(_cx: &mut TestAppContext) {
    let mut stage = credits_stage(|answers| {
        answers.set("track-1".into(), vec![Ok(Some(credits(1, "Juno Vale")))]);
        answers.set("track-2".into(), vec![Ok(Some(credits(2, "Tomas Reye")))]);
    })
    .await;
    stage.open_menu("row-1");
    // Press the line, close the popover, then open the other track's before
    // the first read answers.
    let input = &mut stage.window.input;
    input.click(CREDITS_LINE);
    input.shortcut("escape");
    let bounds = input.visual.debug_bounds("row-2").expect("the row is drawn");
    input.visual.simulate_mouse_down(bounds.center(), MouseButton::Right, Modifiers::none());
    input.click(CREDITS_LINE);
    stage.window.app.settle().unwrap();

    let painted = stage.window.input.painted_texts();
    assert!(painted.iter().any(|(text, _)| text == "Tomas Reye"), "{painted:?}");
    assert!(!painted.iter().any(|(text, _)| text == "Juno Vale"), "{painted:?}");
    stage.window.input("Close the popover", |window| window.shortcut("escape"));
    stage.finish();
}

#[gpui::test]
async fn credits_close_when_their_track_leaves_the_library(_cx: &mut TestAppContext) {
    let mut stage = credits_stage(|answers| {
        answers.set("track-1".into(), vec![Ok(Some(credits(1, "Juno Vale"))), Ok(None)]);
    })
    .await;
    stage.open_menu("row-1");
    stage.choose(CREDITS_LINE, 2);
    assert!(!stage.shows("track-credits"));
    stage.finish();
}

mod drop_preserves_source_order {
    use bae_gpui_bae_kit::{
        BridgeSortCriterion, BridgeSortDirection, BridgeSortField, BridgeTrackChoice,
    };
    use bae_gpui_services::drag_payload::{AlbumDragPayload, TrackDragPayload};

    use super::*;

    impl Stage {
        /// Drag the row at `from` and drop it on the queue.
        fn drag_to_queue(&mut self, from: &'static str) {
            let budget = WorkBudget::discrete("Drag a row to the queue")
                .allow_draws(5, "GPUI draws the press, the drag, the drop and each answer");
            self.window.counted(budget, |window| {
                let row = window.visual.debug_bounds(from).expect("the row is drawn").center();
                let queue = window.visual.debug_bounds("queue-drop").expect("the queue").center();
                let none = Modifiers::none();
                window.visual.simulate_mouse_down(row, MouseButton::Left, none);
                window.visual.simulate_mouse_move(queue, MouseButton::Left, none);
                window.visual.simulate_mouse_up(queue, MouseButton::Left, none);
            });
        }

        /// Drop what `dropped` carries on the queue.
        fn drop_on_queue(&mut self, dropped: Dropped) {
            let queue = self.queue.clone();
            let view = self.window.window;
            self.window.app.cx.update(|cx| {
                view.update(cx, |_, window, cx| queue.add_dropped(&dropped, window, cx)).unwrap();
            });
            self.window.app.settle().unwrap();
        }
    }

    /// Core's order of a drop's tracks, a repeated one among them.
    const ORDERED: [&str; 3] = ["track-1", "track-3", "track-1"];

    fn answering(library: &mut FakeLibrary) {
        library.tracks_of_choices = Some(Ok(ORDERED.map(str::to_owned).to_vec()));
    }

    #[gpui::test]
    async fn reverse_picks_drop_in_the_order_core_reads(_cx: &mut TestAppContext) {
        let mut stage = Stage::open(BridgeTrackRating::Hidden, answering).await;
        stage.click_row("row-3", Modifiers::control());
        stage.click_row("row-1", Modifiers::control());

        stage.drag_to_queue("row-3");

        let picked = ["track-1", "track-3"].map(str::to_owned).to_vec();
        let choices = vec![BridgeTrackChoice::Picked { list: list(), track_ids: picked }];
        assert_eq!(stage.calls("track_ids_of_choices"), [format!("{choices:?}, [], false")]);
        assert_eq!(stage.calls("add_to_queue"), [format!("{ORDERED:?}")]);
        stage.finish();
    }

    #[gpui::test]
    async fn grouped_albums_drop_in_the_grids_order(_cx: &mut TestAppContext) {
        let mut stage = Stage::open(BridgeTrackRating::Hidden, answering).await;
        let albums = vec!["album-2".to_owned(), "album-1".to_owned()];
        let sort = vec![BridgeSortCriterion {
            field: BridgeSortField::DateAdded,
            direction: BridgeSortDirection::Descending,
        }];
        let drag = AlbumDragPayload::new(&stage.session, albums.clone(), sort.clone(), true)
            .expect("the drag has albums");

        stage.drop_on_queue(Dropped::Albums(Rc::new(drag)));

        let choices = vec![BridgeTrackChoice::Albums { album_ids: albums }];
        assert_eq!(stage.calls("track_ids_of_choices"), [format!("{choices:?}, {sort:?}, true")]);
        assert_eq!(stage.calls("add_to_queue"), [format!("{ORDERED:?}")]);
        stage.finish();
    }

    #[gpui::test]
    async fn a_drop_that_names_no_track_adds_none_and_says_why(_cx: &mut TestAppContext) {
        let mut stage = Stage::open(BridgeTrackRating::Hidden, |library| {
            library.tracks_of_choices =
                Some(Err(BridgeError::internal("The track is not in the library")));
        })
        .await;

        stage.drag_to_queue("row-2");

        assert!(stage.calls("add_to_queue").is_empty());
        assert!(stage.shown_error().is_some());
        stage.finish();
    }

    #[gpui::test]
    async fn a_drag_from_a_closed_library_adds_none(_cx: &mut TestAppContext) {
        let mut stage = Stage::open(BridgeTrackRating::Hidden, answering).await;
        let closed = DragSession::default();
        let drag = TrackDragPayload::new(&closed, vec!["track-1".into()], list())
            .expect("the drag has a track");
        drop(closed);

        stage.drop_on_queue(Dropped::Tracks(Rc::new(drag)));

        assert!(stage.calls("track_ids_of_choices").is_empty());
        assert!(stage.calls("add_to_queue").is_empty());
        assert_eq!(stage.shown_error(), None);
        stage.finish();
    }
}
