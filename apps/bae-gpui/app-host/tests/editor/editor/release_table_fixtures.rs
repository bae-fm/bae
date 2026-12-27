//! The track table and the release header, each in a window of its own over the fake form.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_credits_after, diagnostics::BugReports, BridgeArtistField, BridgePeopleStanding,
    BridgeTrackArtistDisplay, BridgeTrackChange, BridgeTrackTableRun, BridgeTrackTableSide,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeImages, FakePeople, FakePeopleFixtures, FakeReleaseEditForm, FakeReleaseEditSnapshot,
};
use bae_gpui_release_editing::{
    AuditionActions, GpuiImportTable, GpuiReleaseMetadataHeader, ReleaseFieldsSetup,
    ReleaseIdentitySlots, ReleaseTrackTableActions, SheetCaptionActions, SheetLineSource,
    TrackTableSetup,
};
use gpui::{
    div, px, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, ScrollHandle, StatefulInteractiveElement, Styled, Window,
};

use super::host::{opening, set_field, EditorHost, PartSetup};
use crate::component_window::ComponentWindow;
use bae_gpui_app_host::credit_fixtures::field_of;
pub(super) use bae_gpui_app_host::folder_fixtures::{one_side, preview, track_row};

pub(super) type Table = GpuiImportTable<FakePeople, FakeImages>;
pub(super) type Header = GpuiReleaseMetadataHeader<FakePeople, FakeImages>;
pub(super) type TableWindow = ComponentWindow<EditorHost<TableStage>>;
pub(super) type HeaderWindow = ComponentWindow<EditorHost<Header>>;

/// One test of `$check` for each table width, in a module of the check's name. An `async` check
/// runs as a GPUI test.
macro_rules! at_widths {
    (async $check:ident: $($case:ident => $width:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[gpui::test]
                async fn $case(_cx: &mut gpui::TestAppContext) {
                    super::$check($width).await;
                }
            )+
        }
    };
    ($check:ident: $($case:ident => $width:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[test]
                fn $case() {
                    super::$check($width);
                }
            )+
        }
    };
}
pub(super) use at_widths;

/// The table in a column that scrolls up and down, as an editor's page does.
pub(super) struct TableStage {
    pub(super) table: Entity<Table>,
    pub(super) width: Pixels,
    pub(super) scroll: ScrollHandle,
    /// What the rows' Play and Stop buttons asked for, in order.
    pub(super) played: Rc<RefCell<Vec<String>>>,
}

impl Render for TableStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .id("table-page")
            .w(self.width)
            .h(px(400.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.table.clone())
    }
}

/// What a change to a track makes of the form, as core makes its row.
pub(super) fn change_track(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    let ReleaseFormChange::Track { id, file: _, change } = change else {
        panic!("the table sends its tracks' changes, not {change:?}");
    };
    let sides = form.tracks.as_mut().expect("the form has tracks");
    let rows = sides.iter_mut().flat_map(|side| &mut side.runs).flat_map(|run| match run {
        BridgeTrackTableRun::Track { row } => std::slice::from_mut(row),
        BridgeTrackTableRun::Sheet { rows, .. } => rows,
    });
    let row = rows.into_iter().find(|row| &row.track.id == id).expect("the track is listed");
    match change {
        BridgeTrackChange::Title { title } => row.track.title.clone_from(title),
        BridgeTrackChange::Artists { edit } => {
            let own = match &row.artist {
                BridgeTrackArtistDisplay::Own { field } => {
                    field.credits.iter().map(|credit| credit.credited.clone()).collect()
                }
                BridgeTrackArtistDisplay::AlbumArtist | BridgeTrackArtistDisplay::Empty => {
                    Vec::new()
                }
            };
            let assignments = bridge_credits_after(own, edit.clone());
            row.artist = match field_of(&assignments) {
                Some(field) => BridgeTrackArtistDisplay::Own {
                    field: BridgeArtistField { standing: BridgePeopleStanding::New, ..field },
                },
                None => BridgeTrackArtistDisplay::AlbumArtist,
            };
        }
    }
}

fn show_tracks(
    stage: &mut TableStage,
    form: &FakeReleaseEditForm,
    window: &mut Window,
    cx: &mut Context<TableStage>,
) {
    let sides = form.snapshot().tracks.clone().expect("the form has tracks");
    stage.table.update(cx, |table, cx| table.set_sides(sides, window, cx));
}

/// What the rows' Play and Stop buttons have asked for.
pub(super) fn played(window: &mut TableWindow) -> Vec<String> {
    let view = window.window;
    window.app.cx.update(|cx| {
        view.read_with(cx, |host, cx| host.part.read(cx).played.borrow().clone()).unwrap()
    })
}

/// The table over `sides`, `width` wide, with the people picker reading `fixtures`.
pub(super) async fn open_table(
    sides: Vec<BridgeTrackTableSide>,
    width: Pixels,
    fixtures: FakePeopleFixtures,
) -> TableWindow {
    open_table_in("en-US", sides, width, fixtures).await
}

/// The table as [`open_table`] opens it, in `language`.
pub(super) async fn open_table_in(
    language: &'static str,
    sides: Vec<BridgeTrackTableSide>,
    width: Pixels,
    fixtures: FakePeopleFixtures,
) -> TableWindow {
    let mut form = opening();
    form.tracks = Some(sides.clone());
    let build = move |setup: PartSetup, window: &mut Window, cx: &mut Context<TableStage>| {
        let played = Rc::new(RefCell::new(Vec::new()));
        let (previews, stops, plays) = (played.clone(), played.clone(), played.clone());
        let actions = ReleaseTrackTableActions {
            sheet_caption: SheetCaptionActions {
                open: Rc::new(|_, _, _, _| {}),
                place: Rc::new(|_, _, _, _| {}),
                bind: Rc::new(|_, _, _, _, _| {}),
                choices: SheetLineSource::Listed(BugReports::new(Arc::new(
                    RecordingBugReporter::default(),
                ))),
            },
            audition: AuditionActions {
                preview: Rc::new(move |target, _| {
                    previews.borrow_mut().push(format!("preview {target:?}"))
                }),
                stop_preview: Rc::new(move |_| stops.borrow_mut().push("stop".into())),
            },
            play_track: Some(Rc::new(move |track, _| {
                plays.borrow_mut().push(format!("play {track}"))
            })),
        };
        let people = setup.people_services(fixtures, cx);
        let table_setup = TrackTableSetup::new(
            setup.writer.clone(),
            setup.commands.clone(),
            Rc::new(actions),
            people,
            setup.stack.clone(),
        );
        let table = cx.new(|cx| GpuiImportTable::new(table_setup, sides, window, cx));
        let scroll = ScrollHandle::new();
        TableStage { table, width, scroll, played }
    };
    EditorHost::open_in(language, form, change_track, build, show_tracks).await
}

/// What the fields of the header's identity send, as the form takes it.
fn change_identity(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    use bae_gpui_bae_kit::BridgeCandidateEditField as Field;
    match change {
        ReleaseFormChange::Field {
            field: field @ (Field::AlbumTitle | Field::AlbumYear),
            value,
        } => set_field(form, *field, value),
        other => panic!("the test edits the identity's fields, not {other:?}"),
    }
}

/// The release header over the form, with a plain tile for its cover.
pub(super) async fn open_header() -> HeaderWindow {
    let build = |setup: PartSetup, window: &mut Window, cx: &mut Context<Header>| {
        let people = setup.people_services(FakePeopleFixtures::default(), cx);
        let PartSetup { values, offers, writer, commands, theme, stack, strings, .. } = setup;
        let fields = ReleaseFieldsSetup { writer, commands, stack, strings, theme };
        let slots = ReleaseIdentitySlots {
            cover: Rc::new(|_, _| div().size_full().into_any_element()),
            audio_facts: Rc::new(|_, _| None),
            album_row: Rc::new(|_, _| None),
        };
        GpuiReleaseMetadataHeader::new(fields, people, slots, values, offers, None, window, cx)
    };
    let show = |header: &mut Header,
                form: &FakeReleaseEditForm,
                window: &mut Window,
                cx: &mut Context<Header>| {
        let offers = bae_gpui_bae_kit_services::ReleaseEditForm::pressing_offers(form);
        let values = bae_gpui_bae_kit_services::ReleaseEditForm::edit(form);
        header.set_values(values, offers, None, window, cx)
    };
    EditorHost::open(opening(), change_identity, build, show).await
}

/// Asserts that the controls a screen reader reads first are `expected`, each by its role and
/// name, in order. The window's accessibility tree is active.
pub(super) fn assert_named_in_order<View: Render>(
    window: &mut ComponentWindow<View>,
    expected: &[(&str, &str)],
) {
    let nodes = window.input.read_aria().into_iter();
    let named: Vec<_> = nodes
        // A text's node has its words as its value and no name.
        .filter(|aria| {
            aria["role"] != "Group" && !(aria["role"] == "Label" && aria["label"].is_null())
        })
        .map(|aria| role_and_name(&aria))
        .take(expected.len())
        .collect();
    assert_eq!(named, owned(expected));
}

/// The role and name of each node a screen reader reads that has both, in order.
pub(super) fn named<View: Render>(window: &mut ComponentWindow<View>) -> Vec<(String, String)> {
    let nodes = window.input.read_aria().into_iter();
    nodes
        .filter_map(|aria| {
            Some((aria["role"].as_str()?.to_owned(), aria["label"].as_str()?.to_owned()))
        })
        .collect()
}

pub(super) fn owned(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected.iter().map(|(role, name)| ((*role).into(), (*name).into())).collect()
}

/// Asserts that moving the focus on from nothing, as Tab does, reaches `expected` in order.
pub(super) fn assert_focus_order<View: Render>(
    window: &mut ComponentWindow<View>,
    expected: &[(&str, &str)],
) {
    for (role, name) in expected {
        window.input.visual.update(|window, cx| window.focus_next(cx));
        window.app.settle().unwrap();
        let focused = role_and_name(&window.input.focused_aria());
        assert_eq!(focused, ((*role).to_owned(), (*name).to_owned()));
    }
}

fn role_and_name(aria: &serde_json::Value) -> (String, String) {
    let said = |key: &str| aria[key].as_str().expect("a control has a role and a name").to_owned();
    (said("role"), said("label"))
}
