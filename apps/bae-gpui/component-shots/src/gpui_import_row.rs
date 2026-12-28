//! `GpuiImportRow`, one shot for each row of its preview.

use std::{io, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeSize},
    BridgeAlbumLine, BridgeBadgeTone, BridgeCoverImageSource, BridgeCreditLine, BridgeCreditedName,
    BridgeIdentifyingStep, BridgeImageRef, BridgeImportPhase, BridgeImportStep,
    BridgeLibraryImageType, BridgePendingBadge, BridgePictureFit, BridgeReleaseUploadTransfer,
    BridgeRowBadge, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeTriageListLiveState, BridgeTriagePlacement, BridgeTriageReading, BridgeTriageRow,
    BridgeTriageRowStatus, BridgeTriageStateLine, BridgeUploadBar, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_store::{LatestFeed, LatestStream, OutboxStore};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{FakeImages, FakeOutbox, FakeStream, OwedAnswers};
use bae_gpui_import_window::{
    CandidateActionMenu, GpuiImportRow, ImportListEntryActions, ImportListRowEnvironment,
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyView, AnyWindowHandle, App, AppContext, Global, HeadlessAppContext,
    IntoElement, ParentElement, StyleRefinement, Styled, Window,
};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

const ALBUM: &str = "Low Tide Hours";
const KEY: &[u8] = b"low tide hours";
const RELEASE: &str = "release-low-tide-hours";

/// What one row of the preview shows.
#[derive(Clone, Copy)]
struct Shown {
    /// The row names this folder and has no cover, where a draft would name its release.
    folder: Option<&'static str>,
    record: bool,
    state: State,
    badge: bool,
    grouped: bool,
    selected: bool,
}

#[derive(Clone, Copy)]
enum State {
    Still,
    Importing,
    Identifying,
    /// Identifying while MusicBrainz turns everyone away.
    IdentifyingBusy,
    ImportQueued,
    Uploading,
}

const DEFAULT: Shown = Shown {
    folder: None,
    record: false,
    state: State::Still,
    badge: false,
    grouped: false,
    selected: false,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 12] = [
    component("gpui.component.import-row.default", |window, cx| draw(DEFAULT, window, cx)),
    component("gpui.component.import-row.unidentified", |window, cx| {
        let folder = "Archive/Unsorted recordings/Second transfer/Side sessions/Low Tide Hours";
        draw(Shown { folder: Some(folder), ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.from-a-record", |window, cx| {
        draw(Shown { record: true, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.not-from-a-record", |window, cx| {
        draw(DEFAULT, window, cx)
    }),
    component("gpui.component.import-row.importing", |window, cx| {
        draw(Shown { state: State::Importing, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.badge-tone-danger", |window, cx| {
        draw(Shown { badge: true, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.grouped", |window, cx| {
        draw(Shown { grouped: true, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.selected", |window, cx| {
        draw(Shown { selected: true, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.identifying", |window, cx| {
        draw(Shown { state: State::Identifying, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.musicbrainz-busy", |window, cx| {
        draw(Shown { state: State::IdentifyingBusy, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.import-queued", |window, cx| {
        draw(Shown { state: State::ImportQueued, ..DEFAULT }, window, cx)
    }),
    component("gpui.component.import-row.uploading", |window, cx| {
        draw(Shown { state: State::Uploading, ..DEFAULT }, window, cx)
    }),
];

/// The stores the row follows, and the line their answers come on.
#[derive(Clone)]
struct Preview {
    line: OwedAnswers,
    environment: ImportListRowEnvironment<FakeImages>,
    images: ImageStore<FakeImages>,
    _feeds: Rc<(LatestFeed<u32>, LatestFeed<BridgeReleaseUploadTransfer>)>,
}

impl Global for Preview {}

fn cover() -> BridgeCoverImageSource {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: "cover".into(),
            version: "1".into(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
}

/// An import 60 percent done and an upload 30 percent sent, with the row's cover.
fn stores(window: &mut Window, cx: &mut App) -> Preview {
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let pixels =
        ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), window.scale_factor());
    images.answer_image(
        &ImageContent::from(cover()),
        pixels,
        BridgePictureFit::Cover,
        Ok(Some(board_picture_bytes(ALBUM))),
    );
    let percents = FakeStream::<(Vec<u8>, Option<u32>)>::new(&line, "feed_import_percents");
    percents.owe(Ok(vec![(KEY.to_vec(), Some(60))]));
    let (import_percents, percent_feed) =
        LatestStream::feed(percents, std::convert::identity, |error, _| panic!("{error}"), cx);
    let uploads = FakeOutbox::new(&line);
    let bar = BridgeUploadBar { bytes_done: 270_000_000, bytes_total: 902_000_000, fraction: 0.3 };
    let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 6_400_000 };
    uploads.releases.owe(Ok(vec![BridgeTransfersFastValueChange {
        key: RELEASE.as_bytes().to_vec(),
        value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
    }]));
    let outbox = cx.new(|_| OutboxStore::new(false));
    let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
    let (upload_feed, _) = outbox.read(cx).feed_transfers(
        uploads.releases,
        uploads.total,
        reporter,
        |error, _: &mut App| panic!("{error}"),
        cx,
    );
    let look = BaeShotLook::COMPONENT;
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let root = cx.focus_handle();
    let menus =
        cx.new(|cx| Presentations::new(root, theme.clone(), strings.clone(), true, window, cx));
    let images = ImageStore::new(images, cx.background_executor().clone());
    let environment = ImportListRowEnvironment::new(
        theme,
        strings,
        images.clone(),
        import_percents,
        outbox,
        menus,
    );
    Preview { line, environment, images, _feeds: Rc::new((percent_feed, upload_feed)) }
}

/// Answer the row's cover and streams, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let preview = cx.update(|cx| cx.global::<Preview>().clone());
    let settling = cx.update(|cx| Settling::install(cx, preview.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| preview.images.unanswered_images())
        .map_err(io::Error::other)?;
    component_settle(cx, window)
}

/// Handlers that do nothing: a shot presses nothing.
pub(super) fn idle_actions() -> ImportListEntryActions {
    ImportListEntryActions {
        set_group_expanded: Rc::new(|_, _, _, _| ()),
        combine_folder: Rc::new(|_, _, _| ()),
        separate: Rc::new(|_, _, _| ()),
        show_in_library: Rc::new(|_, _, _| ()),
        show_folder: Rc::new(|_, _, _| ()),
        perform: Rc::new(|_, _, _| ()),
        menu_offers: Rc::new(|_, _| CandidateActionMenu {
            offers: Vec::new(),
            is_selection: false,
        }),
    }
}

fn row(shown: Shown) -> BridgeTriageRow {
    let artist = BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None };
    let album = BridgeAlbumLine::TitleAndPeople {
        title: ALBUM.into(),
        artist_line: BridgeCreditLine { names: vec![artist] },
    };
    let reading = match (shown.folder, shown.record) {
        (Some(_), _) => BridgeTriageReading::Unidentified,
        (None, true) => BridgeTriageReading::Identified { album, records: Vec::new() },
        (None, false) => BridgeTriageReading::Prefilled { album },
    };
    let status = match shown.state {
        State::Still | State::Identifying => None,
        State::IdentifyingBusy => {
            Some(BridgeTriageRowStatus::Line { line: BridgeTriageStateLine::MusicBrainzBusy })
        }
        State::Importing => Some(BridgeTriageRowStatus::Line {
            line: BridgeTriageStateLine::Importing {
                step: BridgeImportStep::Running { phase: BridgeImportPhase::MeasuringLoudness },
            },
        }),
        State::ImportQueued => Some(BridgeTriageRowStatus::QueuedToImport),
        State::Uploading => Some(BridgeTriageRowStatus::Line {
            line: BridgeTriageStateLine::Uploading { release_id: RELEASE.into() },
        }),
    };
    BridgeTriageRow {
        candidate_key: KEY.to_vec(),
        folder_name: shown.folder.unwrap_or(ALBUM).into(),
        watched_folder_path: b"/watch".to_vec(),
        actionable: true,
        placement: BridgeTriagePlacement::Pending,
        live: BridgeTriageListLiveState {
            identifying: matches!(shown.state, State::Identifying | State::IdentifyingBusy)
                .then_some(BridgeIdentifyingStep::Running),
            offers: Vec::new(),
            badge: shown.badge.then_some(BridgeRowBadge {
                says: BridgePendingBadge::ImportError,
                tone: BridgeBadgeTone::Failure,
            }),
            status,
        },
        cover: shown.folder.is_none().then(cover),
        import_status: None,
        metadata_provenance: None,
        reading,
    }
}

fn draw(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let preview_state = window.use_keyed_state("import-row-preview", cx, |window, cx| {
        let stores = stores(window, cx);
        cx.set_global(stores.clone());
        stores
    });
    let environment = preview_state.read(cx).environment.clone();
    let view = window.use_keyed_state("import-row", cx, |_, cx| {
        let (grouped, selected) = (shown.grouped, shown.selected);
        let focus = cx.focus_handle();
        GpuiImportRow::new(environment, idle_actions(), row(shown), grouped, selected, focus, cx)
    });
    let size = StyleRefinement::default().w_full().h(view.read(cx).height());
    let drawn = AnyView::from(view).cached(size);
    preview(div().w(px(420.)).child(drawn.into_any_element()))
}
