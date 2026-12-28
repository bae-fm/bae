use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeDurationClock, BridgeFileAudition, BridgePreviewTarget,
    BridgeRawTrackEdit, BridgeTrackArtistDisplay, BridgeTrackAudition, BridgeTrackSide,
    BridgeTrackSource, BridgeTrackTableRow, BridgeTrackTableRun, BridgeTrackTableSide,
    RecordingBugReporter,
};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{FakeImages, FakePeople};
use bae_gpui_release_editing::{
    AuditionActions, GpuiImportTable, ReleaseFieldWriter, ReleaseTrackTableActions,
    SheetCaptionActions, SheetLineSource, TrackTableSetup,
};
use bae_gpui_shots_harness::Scene;
use gpui::{div, px, AnyElement, App, Context, ParentElement, Styled, Task, Window};

use crate::{
    gpui_people_picker::services,
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};
use bae_gpui_fixtures::people_picker::{field, standing_credit};

/// What one row of the preview shows. Each row draws in a table of its own, under the
/// columns' headings.
#[derive(Clone, Copy)]
struct Row {
    /// Where its sheet's track starts, in minutes and seconds; `None` for a file of its own.
    start: Option<(u32, u32)>,
    position: &'static str,
    title: &'static str,
    artist: Artist,
    listed: Option<(u32, u32)>,
    playing: bool,
    added: bool,
}

#[derive(Clone, Copy)]
enum Artist {
    Album,
    Own,
    Nobody,
}

const TRACK: Row = Row {
    start: None,
    position: "3",
    title: "Salt Road",
    artist: Artist::Album,
    listed: None,
    playing: false,
    added: false,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 10] = [
    component("gpui.component.import-track-row.track", |w, cx| draw(TRACK, w, cx)),
    component("gpui.component.import-track-row.playing", |w, cx| {
        draw(Row { playing: true, ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.own-artist-from-the-library", |w, cx| {
        draw(Row { artist: Artist::Own, ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.no-artist", |w, cx| {
        draw(Row { artist: Artist::Nobody, ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.untitled", |w, cx| {
        draw(Row { title: "", ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.added-by-the-save", |w, cx| {
        draw(Row { added: true, ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.length-differs", |w, cx| {
        draw(Row { listed: Some((5, 27)), ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.cue-track", |w, cx| {
        draw(Row { start: Some((8, 49)), ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.cue-track-entry-1", |w, cx| {
        draw(Row { start: Some((0, 0)), position: "1", ..TRACK }, w, cx)
    }),
    component("gpui.component.import-track-row.cue-track-entry-42", |w, cx| {
        draw(Row { start: Some((0, 41)), position: "42", ..TRACK }, w, cx)
    }),
];

fn clock((minutes, seconds): (u32, u32)) -> BridgeDurationClock {
    BridgeDurationClock { negative: false, hours: None, minutes, seconds }
}

fn table_row(row: Row) -> BridgeTrackTableRow {
    let file = "03 Salt Road.flac";
    let target = BridgePreviewTarget {
        path: file.as_bytes().to_vec(),
        name: file.into(),
        start_sample: 0,
        end_sample: None,
    };
    let audition = if row.added {
        BridgeTrackAudition::Unsaved
    } else {
        BridgeTrackAudition::Preview {
            audition: BridgeFileAudition { target, previewing: row.playing },
        }
    };
    let artist = match row.artist {
        Artist::Album => BridgeTrackArtistDisplay::AlbumArtist,
        Artist::Own => BridgeTrackArtistDisplay::Own {
            field: field(vec![standing_credit("Odile Fen", false, None)]),
        },
        Artist::Nobody => BridgeTrackArtistDisplay::Empty,
    };
    BridgeTrackTableRow {
        track: BridgeRawTrackEdit { id: "track".into(), title: row.title.into(), file: None },
        source: match row.start {
            Some(start) => BridgeTrackSource::SheetSlice { start: clock(start) },
            None => BridgeTrackSource::File { name: file.into() },
        },
        audition,
        artist_editable: !row.added,
        position: row.position.into(),
        length: clock((5, 20)),
        listed_length: row.listed.map(clock),
        artist,
    }
}

/// What a preview's track table reads and writes through.
pub(super) fn table_setup<T: 'static>(
    window: &mut Window,
    cx: &mut Context<T>,
) -> TrackTableSetup<FakePeople, FakeImages> {
    let stack = stack(window, cx);
    let actions = ReleaseTrackTableActions {
        sheet_caption: SheetCaptionActions {
            open: Rc::new(|_, _, _, _| {}),
            place: Rc::new(|_, _, _, _| {}),
            bind: Rc::new(|_, _, _, _, _| {}),
            choices: SheetLineSource::Listed(BugReports::new(Arc::new(
                RecordingBugReporter::default(),
            ))),
        },
        audition: AuditionActions { preview: Rc::new(|_, _| {}), stop_preview: Rc::new(|_| {}) },
        play_track: None,
    };
    TrackTableSetup::new(
        ReleaseFieldWriter::new(|_, _, _| Task::ready(Ok(()))),
        EditingCommitCommands::new(cx),
        Rc::new(actions),
        services(None, &[], window, cx),
        stack,
    )
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("import-track-row", cx, |window, cx| {
        let setup = table_setup(window, cx);
        let sides = vec![BridgeTrackTableSide {
            side: BridgeTrackSide::Flat,
            runs: vec![BridgeTrackTableRun::Track { row: table_row(row) }],
        }];
        GpuiImportTable::new(setup, sides, window, cx)
    });
    preview(div().w(px(820.)).child(table.clone()))
}
