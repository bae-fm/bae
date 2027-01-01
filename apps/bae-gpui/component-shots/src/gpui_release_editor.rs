//! The release editor in each of its board's states.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, text, theme::GpuiWindowTheme, BridgeAlbumLine, BridgeBarcodeRow,
    BridgeCatalog, BridgeCatalogApplyStep, BridgeCoverImageSource, BridgeCreditLine,
    BridgeCreditedName, BridgeDraftAlbum, BridgeDurationClock, BridgeFileAudition,
    BridgeFileVersion, BridgeFolderCheck, BridgeImageRef, BridgeImportDestination, BridgeLabelRow,
    BridgeLeftOutAudio, BridgeLibraryImageType, BridgeListPlace, BridgeListRows, BridgeMappingFile,
    BridgeMappingFileRow, BridgeMappingImage, BridgeMappingRole, BridgeMediaCount, BridgeMedium,
    BridgePictureFit, BridgePressingFacts, BridgePressingOffers, BridgePreviewTarget,
    BridgeRawLabelEdit, BridgeRawPressingEdit, BridgeRawReleaseEdit, BridgeRawTrackEdit,
    BridgeReleaseArea, BridgeReleaseRecord, BridgeReleaseStatus, BridgeSourceAudioDescriptor,
    BridgeSourceAudioLayout, BridgeSourceAudioSummary, BridgeTrackArtistDisplay,
    BridgeTrackAudition, BridgeTrackSide, BridgeTrackSource, BridgeTrackTableRow,
    BridgeTrackTableRun, BridgeTrackTableSide, LibraryHome, RecordingBugReporter, ShareChange,
};
use bae_gpui_bae_kit_services::{album_search_rows, ImageContent, ImageStore};
use bae_gpui_bae_kit_store::{LatestSource, LatestStream, PulledValues, UnansweredCount};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_fixtures::{album::editor::sheet, cd_flac};
use bae_gpui_release_editing::{
    AlbumSearchServices, AuditionActions, CoverWellCommands, GpuiReleaseEditor,
    ImportCommitControls, ImportDestinationChoice, ImportImageList, LinkedRecords,
    ReleaseEditorActionRow, ReleaseEditorCatalogs, ReleaseEditorCommands, ReleaseEditorContent,
    ReleaseEditorSetup, ReleaseFieldWriter, ReleaseFieldsSetup, ReleaseFormCommand, ReleaseSave,
    ReleaseSaveRow, ReleaseTrackTableActions, SaveMeasuring, SheetCaptionActions, SheetLineSource,
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Task, Window,
};

use crate::{
    gpui_album_picker::press_open,
    gpui_find_online::release_search,
    gpui_people_picker::services,
    gpui_presentations::{stack, strings},
    gpui_transfer_queue_rate::Answered,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};
use bae_gpui_fixtures::people_picker::{field, standing_credit};

const COVER: &str = "Northbound";
const WIDTH: gpui::Pixels = px(720.);

/// One row of the board.
#[derive(Clone, Copy)]
struct Row {
    saves: bool,
    /// The draft has nothing to import.
    blank: bool,
    /// No file of the folder has been read.
    unread: bool,
    two_labels: bool,
    cloud: bool,
    check: bool,
    left_out: bool,
    retry: bool,
    searching: bool,
    /// The release has a Discogs record too, and shows data from it.
    from_discogs: bool,
    changed: bool,
    reading: bool,
    /// A picked release is being read while MusicBrainz is busy.
    applying: bool,
}

const IMPORT: Row = Row {
    from_discogs: false,
    saves: false,
    blank: false,
    unread: false,
    two_labels: false,
    cloud: false,
    check: false,
    left_out: false,
    retry: false,
    searching: false,
    changed: false,
    reading: false,
    applying: false,
};

const SAVE: Row = Row { saves: true, ..IMPORT };

pub(super) const SCENES: [Scene<ComponentDraw>; 15] = [
    component("gpui.component.release-editor.import", |w, cx| draw(IMPORT, w, cx)),
    component("gpui.component.release-editor.two-labels", |w, cx| {
        draw(Row { two_labels: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.import-to-the-cloud", |w, cx| {
        draw(Row { cloud: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.import-with-a-folder-check", |w, cx| {
        draw(Row { check: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.import-audio-left-out", |w, cx| {
        draw(Row { left_out: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.retry-import", |w, cx| {
        draw(Row { retry: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.nothing-to-import", |w, cx| {
        draw(Row { blank: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.import-nothing-read", |w, cx| {
        draw(Row { blank: true, unread: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.identifying", |w, cx| {
        draw(Row { searching: true, ..IMPORT }, w, cx)
    }),
    component("gpui.component.release-editor.save", |w, cx| draw(SAVE, w, cx)),
    component("gpui.component.release-editor.save-changed", |w, cx| {
        draw(Row { changed: true, ..SAVE }, w, cx)
    }),
    component("gpui.component.release-editor.save-reading-a-file", |w, cx| {
        draw(Row { changed: true, reading: true, ..SAVE }, w, cx)
    }),
    component("gpui.component.release-editor.save-musicbrainz-busy", |w, cx| {
        draw(Row { applying: true, ..SAVE }, w, cx)
    }),
    component("gpui.component.release-editor.save-album-picker-open", |w, cx| draw(SAVE, w, cx)),
    component("gpui.component.release-editor.save-data-from-discogs", |w, cx| {
        draw(Row { from_discogs: true, ..SAVE }, w, cx)
    }),
];

/// Press the album's pop-up, which opens its choices over it.
pub(super) fn settle_album_picker(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    settle(cx, window)?;
    press_open(cx, window, point(px(290.), px(158.)))
}

/// The pictures the editor asks for.
#[derive(Clone)]
struct Pictures {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Pictures {}

/// Answers and decodes the editor's pictures, then settles as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let pictures = cx.update(|cx| cx.global::<Pictures>().clone());
    let settling = cx.update(|cx| Settling::install(cx, pictures.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| pictures.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

fn cover_image() -> BridgeImageRef {
    BridgeImageRef {
        id: "cover".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

fn cover_file() -> BridgeFileVersion {
    BridgeFileVersion { path: b"cover.jpg".to_vec(), size: 1, modified_at_ns: 0 }
}

fn pictures(window: &mut Window, cx: &mut App) -> ImageStore<FakeImages> {
    let pictures = window.use_keyed_state("release-editor-pictures", cx, |window, cx| {
        let line = OwedAnswers::default();
        let fake = Arc::new(FakeImages::new(line.clone()));
        let asked = [
            (BridgeCoverImageSource::Library { image: cover_image() }, 132.),
            (BridgeCoverImageSource::Local { file: cover_file() }, 128.),
        ];
        for (source, side) in asked {
            let pixels = ImageStore::<FakeImages>::pixel_width(side, window.scale_factor());
            fake.answer_image(
                &ImageContent::from(source),
                pixels,
                BridgePictureFit::Cover,
                Ok(Some(board_picture_bytes(COVER))),
            );
        }
        let pictures =
            Pictures { line, images: ImageStore::new(fake, cx.background_executor().clone()) };
        cx.set_global(pictures.clone());
        pictures
    });
    pictures.read(cx).images.clone()
}

fn label(name: &str, catalog_number: &str, adds_row: bool) -> BridgeLabelRow {
    BridgeLabelRow {
        label: BridgeRawLabelEdit {
            id: format!("label-{name}"),
            name: name.into(),
            catalog_number: catalog_number.into(),
        },
        place: BridgeListPlace { labelled: !adds_row, adds_row },
        removal_name: name.into(),
    }
}

fn values(row: Row) -> BridgeRawReleaseEdit {
    let text = |value: &str| if row.blank { String::new() } else { value.into() };
    let mut labels = Vec::new();
    if !row.blank {
        labels.push(label("Harbor Records", "HR-0412", false));
        if row.two_labels {
            labels.push(label("Tidewater Music", "TW-88", false));
        }
    }
    if let Some(first) = labels.first_mut() {
        first.place.labelled = true;
    }
    if let Some(last) = labels.last_mut() {
        last.place.adds_row = true;
    }
    BridgeRawReleaseEdit {
        album_title: text(COVER),
        album_year: text("1974"),
        pressing: BridgeRawPressingEdit {
            year: text("1974"),
            labels,
            barcodes: Vec::<BridgeBarcodeRow>::new(),
            facts: BridgePressingFacts {
                area: (!row.blank).then(|| BridgeReleaseArea::Country { code: "US".into() }),
                media: if row.blank {
                    Vec::new()
                } else {
                    vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }]
                },
                status: (!row.blank).then_some(BridgeReleaseStatus::Official),
                packaging: None,
                discogs_details: Vec::new(),
            },
            media_is_empty: row.blank,
            discogs_details_are_empty: true,
        },
    }
}

fn album() -> BridgeDraftAlbum {
    let name = BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None };
    BridgeDraftAlbum::Named {
        album_id: "album".into(),
        line: BridgeAlbumLine::TitleAndPeople {
            title: COVER.into(),
            artist_line: BridgeCreditLine { names: vec![name] },
        },
    }
}

fn clock(minutes: u32, seconds: u32) -> BridgeDurationClock {
    BridgeDurationClock { negative: false, hours: None, minutes, seconds }
}

fn tracks(row: Row) -> Vec<BridgeTrackTableSide> {
    let listed = (!row.check && !row.blank).then(|| clock(5, 27));
    let rows = [
        ((0, 0), "1", "Northbound", (4, 51), None),
        ((4, 51), "2", "Margins", (3, 58), None),
        ((8, 49), "3", "Salt Road", (5, 20), listed),
        ((14, 9), "4", "Winter Light", (4, 7), None),
    ]
    .map(|(start, position, title, length, listed)| {
        let target = BridgePreviewTarget {
            path: title.as_bytes().to_vec(),
            name: title.into(),
            start_sample: 0,
            end_sample: None,
        };
        BridgeTrackTableRow {
            track: BridgeRawTrackEdit {
                id: position.into(),
                title: if row.blank { String::new() } else { title.into() },
                file: None,
            },
            source: BridgeTrackSource::SheetSlice { start: clock(start.0, start.1) },
            audition: BridgeTrackAudition::Preview {
                audition: BridgeFileAudition { target, previewing: false },
            },
            position: position.into(),
            length: clock(length.0, length.1),
            listed_length: listed,
            artist: if row.blank {
                BridgeTrackArtistDisplay::Empty
            } else {
                BridgeTrackArtistDisplay::AlbumArtist
            },
            artist_editable: true,
        }
    });
    let sheet = sheet(1, "Northbound.cue", Some("Northbound (2019 rip).flac"));
    vec![BridgeTrackTableSide {
        side: BridgeTrackSide::Flat,
        runs: vec![BridgeTrackTableRun::Sheet { sheet, rows: rows.into() }],
    }]
}

fn files() -> Rc<[BridgeMappingFileRow]> {
    let file = |name: &str, size, role| BridgeMappingFileRow::File {
        file: BridgeMappingFile {
            file_id: name.into(),
            name: name.into(),
            size,
            audition: None,
            role,
        },
    };
    [
        file("Northbound.flac", 121_000_000, BridgeMappingRole::Other),
        file("Northbound.log", 4_000, BridgeMappingRole::Document),
    ]
    .into()
}

fn actions(row: Row, measured: Option<LatestSource<f64>>) -> ReleaseEditorActionRow {
    if row.saves {
        let measuring = measured.map(|share| {
            let strings = BaeShotLook::strings();
            let names = "Northbound (2019 rip).flac";
            let line = text!(strings, Core, "ui.release_edit.reading_files", names);
            SaveMeasuring { share, reading: Some(line.into_owned().into()) }
        });
        return ReleaseEditorActionRow::Saving(ReleaseSaveRow {
            save: ReleaseSave {
                changed: row.changed,
                cancel: Rc::new(|_, _| {}),
                save: Rc::new(|_, _| {}),
            },
            command: match measuring {
                None if row.applying => {
                    ReleaseFormCommand::Applying(BridgeCatalogApplyStep::MusicBrainzBusy)
                }
                None => ReleaseFormCommand::Idle,
                measuring => ReleaseFormCommand::Running { measuring },
            },
            notice: None,
        });
    }
    ReleaseEditorActionRow::Importing((!row.blank).then(|| ImportCommitControls {
        untitled_tracks: 0,
        folder_check: row.check.then_some(BridgeFolderCheck::SourceTracksUnknown),
        left_out_audio: row.left_out.then(|| BridgeLeftOutAudio {
            file_count: 2,
            files: vec!["05 Northbound (demo).flac".into(), "06 Margins (live).flac".into()],
        }),
        import_status: row.retry.then(|| bae_gpui_bae_kit::BridgeCandidateImportStatus::Error {
            error: bae_gpui_bae_kit::BridgeError::internal("The import failed".to_string()),
        }),
        destination: row.cloud.then(|| ImportDestinationChoice {
            home: LibraryHome::Cloud,
            destination: BridgeImportDestination::Cloud,
            select: Rc::new(|_, _, _| {}),
        }),
        import: Rc::new(|_, _| {}),
    }))
}

/// The share of a save that has measured 40% of the release's audio.
fn measured_share(window: &mut Window, cx: &mut App) -> LatestSource<f64> {
    let shown = window.use_keyed_state("release-save-share", cx, |_, cx| {
        let change = ShareChange { key: b"release".to_vec(), value: Some(0.4) };
        let (stream, feed) = LatestStream::feed(
            Answered::new(vec![change]),
            |change| (change.key, change.value),
            |error, _| panic!("{error}"),
            cx,
        );
        (stream, Rc::new(feed))
    });
    shown.read(cx).0.source(b"release".to_vec())
}

fn content(row: Row, measured: Option<LatestSource<f64>>) -> ReleaseEditorContent {
    let album_artists =
        (!row.blank).then(|| field(vec![standing_credit("Mara Quill", false, None)]));
    let source_audio = (!row.unread).then(|| BridgeSourceAudioSummary::Uniform {
        descriptor: BridgeSourceAudioDescriptor {
            layout: BridgeSourceAudioLayout::File,
            format: cd_flac(),
        },
    });
    let images = (!row.unread).then(|| {
        let images = [BridgeMappingImage {
            file_id: "cover.jpg".into(),
            name: "cover.jpg".into(),
            file: cover_file(),
        }];
        ImportImageList::Folder {
            key: b"folder".to_vec(),
            images: images.into(),
            open: Rc::new(|_, _, _| {}),
        }
    });
    ReleaseEditorContent {
        values: values(row),
        offers: BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() },
        album_artists,
        cover: (!row.unread).then(|| BridgeCoverImageSource::Library { image: cover_image() }),
        cover_commands: (!row.unread).then(|| CoverWellCommands {
            open: Rc::new(|_: &mut Window, _: &mut App| {}),
            drop_picture: None,
        }),
        can_identify: true,
        source_audio,
        catalogs: catalogs(row),
        album: (!row.blank).then(album),
        images,
        tracks: (!row.unread).then(|| tracks(row)),
        files: (!row.unread).then(files),
        actions: actions(row, measured),
    }
}

fn catalogs(row: Row) -> ReleaseEditorCatalogs {
    let record = |catalog, address| BridgeReleaseRecord {
        catalog,
        url: url::Url::parse(address).expect("a valid address"),
    };
    let discogs = row
        .from_discogs
        .then(|| record(BridgeCatalog::Discogs, "https://example.com/discogs-release"));
    let records = (!row.blank).then(|| {
        let musicbrainz = record(BridgeCatalog::MusicBrainz, "https://example.com/release");
        LinkedRecords {
            records: std::iter::once(musicbrainz).chain(discogs.clone()).collect(),
            pressing_unknown: false,
        }
    });
    ReleaseEditorCatalogs { records, discogs_page: discogs.map(|record| record.url) }
}

fn commands() -> ReleaseEditorCommands {
    let sheet_caption = SheetCaptionActions {
        open: Rc::new(|_, _, _, _| {}),
        place: Rc::new(|_, _, _, _| {}),
        bind: Rc::new(|_, _, _, _, _| {}),
        choices: SheetLineSource::Listed(BugReports::new(
            Arc::new(RecordingBugReporter::default()),
        )),
    };
    ReleaseEditorCommands {
        identify_automatically: Rc::new(|_, _| {}),
        search: Rc::new(|_, _| {}),
        metadata: Rc::new(|_, _, _| {}),
        unlink: Rc::new(|_, _| {}),
        pick_album: Rc::new(|_, _, _| {}),
        open_web_page: Rc::new(|_, _, _| {}),
        tracks: Rc::new(ReleaseTrackTableActions {
            sheet_caption,
            audition: AuditionActions {
                preview: Rc::new(|_, _| {}),
                stop_preview: Rc::new(|_| {}),
            },
            play_track: None,
        }),
    }
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let shown_stack = stack.clone();
    let strings = strings(window, cx);
    let images = pictures(window, cx);
    let people = services(None, &[], window, cx);
    let search = row.searching.then(|| release_search(window, cx));
    let measured = row.reading.then(|| measured_share(window, cx));
    let editor = window.use_keyed_state("release-editor", cx, |window, cx| {
        let fields = ReleaseFieldsSetup {
            writer: ReleaseFieldWriter::new(|_, _, _| Task::ready(Ok(()))),
            commands: EditingCommitCommands::new(cx),
            stack: stack.clone(),
            strings: strings.clone(),
            theme: GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        };
        let albums = AlbumSearchServices::new(
            Rc::new(|_| {
                let rows = || async { Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }) };
                let page = PulledValues::new(rows, || async { Ok(()) });
                album_search_rows(page, BugReports::new(Arc::new(RecordingBugReporter::default())))
            }),
            GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
            strings,
            UnansweredCount::default(),
            Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        );
        let setup = ReleaseEditorSetup::new(fields, people, albums, images);
        let content = content(row, measured);
        let mut editor = GpuiReleaseEditor::new(setup, commands(), content, window, cx);
        editor.set_search(search, cx);
        if row.reading || row.applying {
            editor.set_editable(false, window, cx);
        }
        editor
    });
    preview(
        div().size_full().relative().child(div().w(WIDTH).child(editor.clone())).child(shown_stack),
    )
    .into_any_element()
}
