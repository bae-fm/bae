//! What the tests of the release editor's views build them over: the form a test opens on, and
//! what the pickers and a saved release's editor read with.

use std::{rc::Rc, sync::Arc};

use crate::credit_fixtures::field_of;

use bae_gpui_bae_kit::{
    bridge_credits_after, diagnostics::BugReports, strings::Strings, theme::GpuiWindowTheme,
    BridgeBarcodeRow, BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeDiscogsDetail,
    BridgeError, BridgeIdentifyState, BridgeLabelRow, BridgeListPlace, BridgeListRows,
    BridgeMediaCount, BridgeMedium, BridgePressingFacts, BridgePressingOffers,
    BridgeRawBarcodeEdit, BridgeRawLabelEdit, BridgeRawPressingEdit, BridgeRawReleaseEdit,
    BridgeReleaseArea, BridgeReleaseEditHead, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
    BridgeSearchCards, BridgeSearchHead, BridgeSearchQuery, BridgeSearchSources,
    BridgeSearchStatus, BridgeShownIdentifyState, BridgeTrackTableSide, BridgeTypedSearchHead,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    album_search_rows, ImageStore, ImportAnswer, PersonReads, ReleaseFormChange,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::{EditingCommitCommands, OpenWebPage};
use bae_gpui_fake_core::{
    fake_config, FakeCandidateSearch, FakeDetailAnswers, FakeImages, FakeImporter, FakePeople,
    FakePeopleFixtures, FakePictureText, FakeReleaseEditSnapshot, FakeReleaseEditing, OwedAnswers,
    PullQueue,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_release_editing::{
    AlbumSearchServices, CatalogSearchParts, FindOnlineWindow, PeoplePickerServices,
    ReleaseCoverWrites, ReleaseEditServices, SavedReleaseEditorParts,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, settings_navigation::SettingsNavigation, ui_store::UiStore,
};
use gpui::{App, AppContext, Entity};

/// The form a test opens on: a CD of two labels and one barcode, pressed in the US, whose status
/// and packaging nobody stated.
pub fn opening() -> FakeReleaseEditSnapshot {
    let label = |name: &str, catalog_number: &str, labelled, adds_row| BridgeLabelRow {
        label: BridgeRawLabelEdit {
            id: format!("label-{name}"),
            name: name.into(),
            catalog_number: catalog_number.into(),
        },
        place: BridgeListPlace { labelled, adds_row },
        removal_name: name.into(),
    };
    let values = BridgeRawReleaseEdit {
        album_title: "Northern Sound".into(),
        album_year: "1991".into(),
        pressing: BridgeRawPressingEdit {
            year: "1997".into(),
            labels: vec![
                label("Label A", "AB 100", true, false),
                label("Label B", "CL 719", false, true),
            ],
            barcodes: vec![BridgeBarcodeRow {
                barcode: BridgeRawBarcodeEdit {
                    id: "barcode-1".into(),
                    code: "000000000000".into(),
                },
                place: BridgeListPlace { labelled: true, adds_row: true },
            }],
            facts: BridgePressingFacts {
                area: Some(BridgeReleaseArea::Country { code: "US".into() }),
                media: vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }],
                status: None,
                packaging: None,
                discogs_details: Vec::new(),
            },
            media_is_empty: false,
            discogs_details_are_empty: true,
        },
    };
    let offers = BridgePressingOffers {
        media: vec![BridgeMedium::Vinyl, BridgeMedium::Cassette],
        discogs_details: vec![BridgeDiscogsDetail::Lp, BridgeDiscogsDetail::Remastered],
    };
    FakeReleaseEditSnapshot::new(values, offers)
}

/// A saved release's opening form over `sides`.
pub fn saved(sides: Vec<BridgeTrackTableSide>) -> FakeReleaseEditSnapshot {
    let mut form = opening();
    form.head = Some(BridgeReleaseEditHead {
        cover: None,
        source_audio: None,
        records: None,
        discogs_page: None,
    });
    form.tracks = Some(sides);
    form
}

/// The change that the album's people pickers send, which the form makes as core does.
pub fn change_album_people(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    let ReleaseFormChange::AlbumPeople(edit) = change else {
        panic!("the picker sends an edit of the album's people, not {change:?}");
    };
    let fields = form.album_artists.iter().flat_map(|field| &field.credits);
    let people = fields.map(|credit| credit.credited.clone()).collect();
    form.album_artists = field_of(&bridge_credits_after(people, edit.clone()));
}

/// What a people picker reads with, over `fixtures`. A test that opens a web page from the
/// picker takes [`people_services_over`], which records it.
pub fn people_services(
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    fixtures: FakePeopleFixtures,
    cx: &mut App,
) -> PeoplePickerServices<FakePeople, FakeImages> {
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let open: OpenWebPage = Rc::new(|page, _, _| panic!("no test opens {page}"));
    people_services_over(people, images, theme, strings, unanswered, open, cx)
}

/// What a people picker reads with, over the fake core's `people`, which a test changes.
pub fn people_services_over(
    people: Arc<FakePeople>,
    images: ImageStore<FakeImages>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    open_web_page: OpenWebPage,
    cx: &mut App,
) -> PeoplePickerServices<FakePeople, FakeImages> {
    let alert = cx.new(AppErrorAlert::new);
    let pictures = PictureServices::new(
        people.clone(),
        images.clone(),
        cx.new(|cx| UiStore::new(alert, cx)),
        strings,
        theme,
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        Rc::new(|error| panic!("A read did not cancel: {error}")),
        unanswered.clone(),
    );
    let artist_search = Rc::new(move |text| {
        people
            .clone()
            .artist_search(text, BugReports::new(Arc::new(RecordingBugReporter::default())))
    });
    PeoplePickerServices::new(pictures, images, unanswered, artist_search, open_web_page)
}

/// What an album picker reads with: a library that finds no album.
pub fn album_services(
    line: OwedAnswers,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
) -> AlbumSearchServices {
    let search = Rc::new(move |_| {
        let pages = PullQueue::new(&line, "subscribe_list_page");
        pages.owe(Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }));
        let pages = PulledValues::map(pages, std::convert::identity);
        album_search_rows(pages, BugReports::new(Arc::new(RecordingBugReporter::default())))
    });
    let cancel = Rc::new(|error| panic!("A read did not cancel: {error}"));
    AlbumSearchServices::new(search, theme, strings, unanswered, cancel)
}

/// The galleries' reads of a saved release's cover sheet.
pub type Galleries = Rc<FakeDetailAnswers<BridgeReleaseGalleryRequest, BridgeReleaseGallery>>;

/// What a saved release's editor reads and calls, over `editing` and the fake core's other
/// reads.
pub fn saved_release_parts(
    line: OwedAnswers,
    editing: Rc<FakeReleaseEditing>,
    search: Rc<FakeCandidateSearch>,
    galleries: Galleries,
    images: ImageStore<FakeImages>,
    people_fixtures: FakePeopleFixtures,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    open_web_page: OpenWebPage,
    cx: &mut App,
) -> SavedReleaseEditorParts<FakeReleaseEditing, FakeImporter, FakePeople, FakeImages> {
    let unanswered = UnansweredCount::default();
    let cancel_failed: Rc<dyn Fn(BridgeError)> =
        Rc::new(|error| panic!("A read did not cancel: {error}"));
    let services = ReleaseEditServices::new(
        EditingCommitCommands::new(cx),
        strings.clone(),
        ui.clone(),
        unanswered.clone(),
        cancel_failed.clone(),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
    );
    let people = Arc::new(FakePeople::new(line.clone(), Arc::new(people_fixtures)));
    let pictures = PictureServices::new(
        people.clone(),
        images.clone(),
        ui.clone(),
        strings.clone(),
        theme.clone(),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        cancel_failed.clone(),
        unanswered.clone(),
    );
    let artist_search = Rc::new(move |text| {
        people
            .clone()
            .artist_search(text, BugReports::new(Arc::new(RecordingBugReporter::default())))
    });
    let people = PeoplePickerServices::new(
        pictures,
        images.clone(),
        unanswered.clone(),
        artist_search,
        Rc::new(|page, _, _| panic!("no test opens {page}")),
    );
    let pages_line = line.clone();
    let album_search = Rc::new(move |_| {
        let pages = PullQueue::new(&pages_line, "subscribe_list_page");
        pages.owe(Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }));
        let pages = PulledValues::map(pages, std::convert::identity);
        album_search_rows(pages, BugReports::new(Arc::new(RecordingBugReporter::default())))
    });
    let albums = AlbumSearchServices::new(
        album_search,
        theme.clone(),
        strings.clone(),
        unanswered.clone(),
        cancel_failed.clone(),
    );
    let navigation = cx.new(|_| SettingsNavigation::default());
    let mut config = fake_config("library");
    config.discogs_key_needed = false;
    let catalog = CatalogSearchParts::new(
        FakeImporter::new(line.clone()),
        search,
        cx.new(|_| config),
        FindOnlineWindow::new(
            images.clone(),
            strings.clone(),
            theme.clone(),
            stack.clone(),
            navigation,
            ui.clone(),
        ),
        Rc::new(|_, _| panic!("Settings does not open")),
        Rc::new(|url, _, _| panic!("nothing opens {url}")),
    );
    let covers = CoverServices::new(
        images.clone(),
        ui.clone(),
        strings.clone(),
        theme.clone(),
        unanswered,
        cancel_failed,
        Arc::new(FakePictureText::default()),
        Rc::new(|bug| panic!("The lightbox found a bug: {bug}")),
        Rc::new(|url, _, _| panic!("nothing opens {url}")),
    );
    let gallery = {
        let line = line.clone();
        Rc::new(move |request| galleries.open(&line, "subscribe_release_gallery", request))
    };
    let cover_writes = {
        let line = line.clone();
        ReleaseCoverWrites::new(
            move |release, selection| {
                held(&line, "change_cover", format!("{release}, {selection:?}"))
            },
            cx,
        )
    };
    let read_document = {
        let line = line.clone();
        Rc::new(move |release: String, file: String| {
            let line = line.clone();
            let arguments = format!("{release}, {file}");
            let read: ImportAnswer<String> = Box::pin(async move {
                line.call("read_document", &arguments, || Ok("The log".into())).await
            });
            read
        })
    };
    SavedReleaseEditorParts::new(
        editing,
        services,
        catalog,
        stack.clone(),
        theme,
        people,
        albums,
        images,
        covers,
        gallery,
        cover_writes,
        read_document,
        open_web_page,
        Rc::new(|_, _, _| panic!("nothing plays")),
    )
}

fn held(line: &OwedAnswers, name: &'static str, arguments: String) -> ImportAnswer<()> {
    let line = line.clone();
    Box::pin(async move { line.call(name, &arguments, || Ok(())).await })
}

/// Give the reads of the search their answers, which the app takes as it settles.
pub fn owe_search_reads(search: &FakeCandidateSearch) {
    search.owe_runtime(BridgeCandidateRuntimeSnapshot {
        identify_state: BridgeShownIdentifyState::State { state: BridgeIdentifyState::Idle },
        has_groups: false,
        musicbrainz_busy: false,
    });
    search.owe_cards(BridgeCandidateCards { groups: Vec::new() });
    let typed = BridgeTypedSearchHead {
        query: BridgeSearchQuery::General {
            artist: "Artist Name".into(),
            album: "Album Title".into(),
        },
        unusable_barcode: None,
        status: BridgeSearchStatus::Found,
    };
    search.owe_search_head(BridgeSearchHead {
        typed: Some(typed),
        signals: None,
        artwork_image: None,
    });
    search.owe_search_sources(BridgeSearchSources { sources: Vec::new() });
    let rows = vec![pressings::pressing(pressings::cd())];
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    search.owe_search_cards(BridgeSearchCards { groups });
}
