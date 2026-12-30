use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCatalog, BridgeCatalogApplyStep, BridgeIdentifierKind,
    BridgeIdentifyState, BridgeInternalFailure, BridgeLookupCatalog, BridgeLookupRef,
    BridgeSearchHead, BridgeSignals, BridgeTextSignal, BridgeYearStatement,
};
use bae_gpui_fake_core::fake_config;
use bae_gpui_release_editing::FindOnlineDiscogsBar;
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::pressing_answer;
use gpui::{px, Bounds, Pixels, TestAppContext};

use super::{
    browser_stage::{found, BrowserStage},
    import_search_form_view_tests::{FormTests, FormWindow},
    *,
};

/// What core was asked to pick for a row.
fn asked(link: &BridgePressingLink) -> String {
    format!("{:?}, {link:?}", KEY.to_vec())
}

fn bounds(stage: &mut Stage, id: &'static str) -> Bounds<Pixels> {
    let bounds = stage.window.input.visual.debug_bounds(id);
    bounds.unwrap_or_else(|| panic!("The window has no {id}"))
}

/// The words the row `id` paints, with where each starts across the row and how wide it is.
fn row_words(stage: &mut Stage, id: &'static str) -> Vec<(String, Pixels, Pixels)> {
    let row = bounds(stage, id);
    let painted = stage.window.input.painted_texts().into_iter();
    painted
        .filter(|(_, words)| row.contains(&words.center()))
        .map(|(text, words)| (text, words.origin.x, words.size.width))
        .collect()
}

#[gpui::test]
async fn the_row_being_read_cannot_be_picked_again(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(two_pressings()).await;
    stage.window.app.host.line.hold(SELECT);
    stage.window.input("Press a row", |input| input.click(FIRST));
    assert_eq!(stage.picks().len(), 1);

    stage.window.input("Press the row being read", |input| input.click(FIRST));

    assert_eq!(stage.picks().len(), 1);
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    stage.window.finish();
}

#[gpui::test]
async fn a_row_sends_the_core_pick(_cx: &mut TestAppContext) {
    let mut row = pressings::pressing(pressings::cd());
    row.pick.partners.push(BridgeLookupRef {
        catalog: BridgeLookupCatalog::Discogs,
        key: row.releases[1].release_id.clone(),
    });
    let mut stage = Stage::open(vec![row.clone()]).await;

    stage.press_and_answer("Press a row", FIRST);

    let picks = stage.picks();
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].arguments, asked(&row.pick));
    stage.window.finish();
}

#[gpui::test]
async fn an_unpaired_row_carries_no_partner(_cx: &mut TestAppContext) {
    let mut row = pressings::pressing(pressings::cd());
    row.releases.truncate(1);
    let mut stage = Stage::open(vec![row.clone()]).await;

    stage.press_and_answer("Press a row", FIRST);

    assert!(row.pick.partners.is_empty());
    assert_eq!(stage.picks()[0].arguments, asked(&row.pick));
    stage.window.finish();
}

/// A pressing whose records state its year differently takes a wide year column, and its
/// columns are wider together than the pane. The table still takes the pane's width.
#[gpui::test]
async fn a_wide_table_takes_the_panes_width(_cx: &mut TestAppContext) {
    let mut row = pressings::pressing(pressings::cd());
    row.years = vec![
        BridgeYearStatement { year: 1992, catalogs: vec![BridgeLookupCatalog::MusicBrainz] },
        BridgeYearStatement { year: 1993, catalogs: vec![BridgeLookupCatalog::Discogs] },
    ];
    let kinds = vec![
        BridgeIdentifierKind::DiscId,
        BridgeIdentifierKind::Barcode,
        BridgeIdentifierKind::Catalog,
    ];

    let mut stage = Stage::sized(vec![row], kinds, px(480.)).await;

    assert_eq!(bounds(&mut stage, "pressing-table").size.width, px(480.));
    stage.window.finish();
}

#[gpui::test]
async fn a_busy_musicbrainz_shows_while_it_keeps_the_run_waiting(_cx: &mut TestAppContext) {
    let line = "MusicBrainz is busy. Waiting…";
    let cards = BridgeCandidateCards { groups: Vec::new() };
    let state = BridgeIdentifyState::Triangulating { run: bare_run(), narrowed_out_count: 0 };
    let mut stage = BrowserStage::open(state.clone(), cards).await;

    stage.answer_busy("MusicBrainz starts to keep the run waiting", state.clone(), true);

    assert_eq!(stage.times_painted(line), 1);
    stage.answer_busy("MusicBrainz answers the run", state, false);
    assert_eq!(stage.times_painted(line), 0);
    stage.finish();
}

#[gpui::test]
async fn a_step_arriving_changes_its_rows_cells_alone(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(two_pressings()).await;
    stage.window.app.host.line.hold(SELECT);
    stage.window.input("Press a row", |input| input.click(FIRST));
    let first = row_words(&mut stage, FIRST);
    let second = row_words(&mut stage, SECOND);
    let below = bounds(&mut stage, SECOND).origin.y;
    let step = BridgeCatalogApplyStep::ReadingRelease { catalog: BridgeCatalog::Discogs };

    let importer = stage.importer.clone();
    stage
        .window
        .app
        .counted(pressing_answer("A step of the read arrives"), |_| importer.owe_step(Some(step)));

    let line = "Reading the release from Discogs…";
    assert_eq!(stage.times_painted(line), 1);
    let lowered = bounds(&mut stage, SECOND).origin.y;
    assert!(lowered > below, "the step is under the first row");
    assert_eq!(row_words(&mut stage, FIRST), first);
    assert_eq!(row_words(&mut stage, SECOND), second);
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    stage.window.finish();
}

#[gpui::test]
async fn a_pick_says_musicbrainz_is_busy(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(two_pressings()).await;
    stage.window.app.host.line.hold(SELECT);
    stage.window.input("Press a row", |input| input.click(FIRST));
    let importer = stage.importer.clone();
    stage.window.app.counted(pressing_answer("The read finds MusicBrainz busy"), |_| {
        importer.owe_step(Some(BridgeCatalogApplyStep::MusicBrainzBusy))
    });

    let busy = "MusicBrainz is busy. Waiting…";
    assert_eq!(stage.times_painted(busy), 1);

    let step = BridgeCatalogApplyStep::ReadingRelease { catalog: BridgeCatalog::MusicBrainz };
    stage
        .window
        .app
        .counted(pressing_answer("A step of the read arrives"), |_| importer.owe_step(Some(step)));
    assert_eq!(stage.times_painted(busy), 0);
    assert_eq!(stage.times_painted("Reading the release from MusicBrainz…"), 1);
    stage.window.app.host.line.release(SELECT);
    stage.window.app.settle().unwrap();
    stage.window.finish();
}

/// Move the focus one tab stop on, press it with Space and hand on the answer of its read.
fn tab_and_press(stage: &mut Stage) {
    stage.window.input("Tab to the next row", |input| input.shortcut("tab"));
    let line = stage.window.app.host.line.clone();
    line.hold(SELECT);
    stage.window.input("Press the row with Space", |input| input.press_space());
    stage.window.app.counted(pressing_answer("The read ends"), |_| line.release(SELECT));
}

/// The keyboard reaches the rows in the order they show and picks the one that has it, and a
/// screen reader hears each row as a button named by what its cells show.
#[gpui::test]
async fn rows_are_read_and_picked_in_order(_cx: &mut TestAppContext) {
    let mut rows = two_pressings();
    rows[1].agreements = Some(pressings::agreements());
    rows[1].in_library = true;
    let picked = [asked(&rows[0].pick), asked(&rows[1].pick)];
    let kinds = vec![BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode];
    let mut stage = Stage::sized(rows, kinds, px(760.)).await;

    tab_and_press(&mut stage);
    tab_and_press(&mut stage);

    let asked_for: Vec<String> = stage.picks().into_iter().map(|call| call.arguments).collect();
    assert_eq!(asked_for, picked);
    stage.window.input.activate_accessibility();
    stage.window.app.cx.run_until_parked();
    let read = stage.window.input.read_in_order();
    let buttons: Vec<&str> = read
        .iter()
        .map(|node| &node["aria"])
        .filter(|node| node["role"] == "Button")
        .map(|node| node["label"].as_str().expect("a row is named"))
        .collect();
    assert_eq!(
        buttons,
        [
            "1992, Harbor Records, HR-1042, US, CD",
            "1992, Harbor Records, HR-1043, US, CD, Disc ID, Barcode, In library",
        ]
    );
    stage.window.finish();
}

#[gpui::test]
fn it_stands_until_put_away(cx: &mut TestAppContext) {
    let no_key = fake_config("library");
    let mut key = fake_config("library");
    key.discogs_key_needed = false;
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));

    cx.read(|cx| {
        assert!(FindOnlineDiscogsBar::shows(&no_key, ui.read(cx)));
        assert!(!FindOnlineDiscogsBar::shows(&key, ui.read(cx)));
    });
    ui.update(cx, |ui, cx| ui.dismiss_discogs_notice(cx));
    cx.read(|cx| assert!(!FindOnlineDiscogsBar::shows(&no_key, ui.read(cx))));
}

#[gpui::test]
async fn each_request_moves_the_cursor(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.search_manually("Search manually");
    fixture.type_keys("Type into a field", "x");
    fixture.blur();
    assert_eq!(fixture.kept().artist, "x");

    fixture.update("Draw the form again", |_, _, cx| cx.notify());
    fixture.type_keys("Type into a field", "y");
    assert_eq!(fixture.kept().artist, "x");

    fixture.search_manually("Search manually again");
    fixture.type_keys("Type into a field", "z");
    fixture.blur();
    assert_eq!(fixture.kept().artist, "z");
    fixture.finish();
}

/// The 1992 CD with three pressings that agreement set aside.
fn set_aside() -> (BridgeIdentifyState, BridgeCandidateCards) {
    let (mut state, mut cards) = found(vec![pressings::pressing(pressings::cd())]);
    let excluded = ["hr-2000", "hr-2001", "hr-2002"]
        .map(|id| pressings::pressing(pressings::Listed { id, catalog: id, ..pressings::cd() }));
    cards.groups[0].sections[0].narrowed_out = excluded.to_vec();
    if let BridgeIdentifyState::Found { narrowed_out_count, .. } = &mut state {
        *narrowed_out_count = 3;
    }
    (state, cards)
}

#[gpui::test]
async fn collapsed_preview_counts_its_excluded_pressings(_cx: &mut TestAppContext) {
    let (state, cards) = set_aside();
    let mut stage = BrowserStage::open(state, cards).await;

    assert_eq!(stage.times_painted("3 more releases"), 1);
    stage.finish();
}

/// A folder nobody has looked up offers Search manually and the collapsed search alone.
#[gpui::test]
async fn a_pane_with_nothing_to_offer_has_no_results_scroller(_cx: &mut TestAppContext) {
    let cards = BridgeCandidateCards { groups: Vec::new() };
    let mut stage = BrowserStage::open(BridgeIdentifyState::Idle, cards).await;

    assert!(stage.has("search-manually"));
    assert!(!stage.has("find-online-automatic-scroll"));
    assert!(!stage.has("find-online-search-results"));
    stage.finish();
}

#[gpui::test]
async fn landed_matches_list_under_the_band(_cx: &mut TestAppContext) {
    let (_, cards) = found(two_pressings());
    let state = BridgeIdentifyState::Triangulating { run: bare_run(), narrowed_out_count: 0 };
    let mut stage = BrowserStage::open(state, cards).await;

    assert!(stage.has("find-online-automatic-scroll"));
    assert!(stage.has(FIRST));
    stage.finish();
}

/// Find online on a folder whose text read failed, which ends its run as bae's own error.
async fn after_a_failed_text_read() -> BrowserStage {
    let failure =
        BridgeInternalFailure { detail: "reading the folder: the disk did not answer".into() };
    let cards = BridgeCandidateCards { groups: Vec::new() };
    let stage = BrowserStage::open(BridgeIdentifyState::Error { failure }, cards).await;
    let signals = BridgeSignals { text: BridgeTextSignal::Failed };
    stage.identify.owe_search_head(BridgeSearchHead {
        typed: None,
        signals: Some(signals),
        artwork_image: None,
    });
    stage.window.app.settle().unwrap();
    stage
}

/// Whether any painted words say what failed, which stays behind the notice's Details.
fn paints_the_failures_words(stage: &mut BrowserStage) -> bool {
    stage.window.input.painted_words().iter().any(|words| words.contains("disk"))
}

mod a_failed_text_read_shows_no_error_words {
    use super::*;

    #[gpui::test]
    async fn on_automatic(_cx: &mut TestAppContext) {
        let mut stage = after_a_failed_text_read().await;

        assert_eq!(stage.times_painted("Could not identify this folder."), 1);
        assert!(!paints_the_failures_words(&mut stage));
        stage.finish();
    }

    #[gpui::test]
    async fn on_search(_cx: &mut TestAppContext) {
        let mut stage = after_a_failed_text_read().await;

        stage.press("Open Search", "find-online-search");

        assert!(stage.has("search-artist"));
        assert!(!paints_the_failures_words(&mut stage));
        stage.finish();
    }
}

/// The tests of Discogs' data notice under an album's rows.
mod discogs {
    use bae_gpui_bae_kit::{BridgeAlbumHeading, BridgePressingSection, BridgeReleaseGroup};

    use super::*;

    const WORDS: &str = "Data provided by Discogs.";
    const LIVE_PAGE: &str = "https://www.discogs.com/master/6";
    const REMASTERED_PAGE: &str = "https://www.discogs.com/release/7";
    const LIVE_NOTICE: &str = "discogs-data-notice:Low Tide Hours:1";

    fn row(id: &'static str) -> BridgePressing {
        pressings::pressing(pressings::Listed { id, catalog: id, ..pressings::cd() })
    }

    /// A card that splits its rows by album, where Discogs has a page for the data of the
    /// second album and of the third.
    fn three_albums() -> BridgeReleaseGroup {
        let mut group = pressings::low_tide_hours(&["Low Tide Hours"], Vec::new());
        let source = group.sources[0].clone();
        let album = |title: &str, id: &'static str, page: Option<&str>| {
            let page = page.map(|page| page.parse().expect("a catalog's page is a web address"));
            BridgePressingSection {
                album: Some(BridgeAlbumHeading { title: title.into(), source: source.clone() }),
                pressings: vec![row(id)],
                narrowed_out: Vec::new(),
                offers_rows: true,
                discogs_page: page.clone(),
                discogs_page_with_narrowed_out: page,
            }
        };
        group.sections = vec![
            album("Low Tide Hours", "hr-1", None),
            album("Low Tide Hours (Live)", "hr-2", Some(LIVE_PAGE)),
            album("Low Tide Hours (Remastered)", "hr-3", Some(REMASTERED_PAGE)),
        ];
        group
    }

    #[gpui::test]
    async fn each_albums_notice_opens_its_page(_cx: &mut TestAppContext) {
        let (state, mut cards) = found(Vec::new());
        cards.groups = vec![three_albums()];
        let mut stage = BrowserStage::open(state, cards).await;

        assert_eq!(stage.times_painted(WORDS), 2);
        stage.press("Open the Discogs page", LIVE_NOTICE);

        assert_eq!(stage.opened_pages(), [LIVE_PAGE]);
        assert!(stage.picks_asked().is_empty(), "the notice picks no release");
        stage.finish();
    }

    #[gpui::test]
    async fn a_set_aside_discogs_release_brings_the_notice(_cx: &mut TestAppContext) {
        let (state, mut cards) = set_aside();
        cards.groups[0].sections[0].discogs_page_with_narrowed_out =
            Some(LIVE_PAGE.parse().expect("a catalog's page is a web address"));
        let mut stage = BrowserStage::open(state, cards).await;
        assert_eq!(stage.times_painted(WORDS), 0);

        stage.press("Show the releases set aside", "find-online-narrowed-out");

        assert_eq!(stage.times_painted(WORDS), 1);
        stage.finish();
    }

    /// Two MusicBrainz albums whose releases one Discogs master files.
    #[gpui::test]
    async fn albums_of_one_discogs_page_each_keep_their_notice_in_the_tab_order(
        _cx: &mut TestAppContext,
    ) {
        let (state, mut cards) = found(Vec::new());
        let mut group = three_albums();
        group.sections.remove(0);
        for (section, page) in group.sections.iter_mut().zip(["one", "two"]) {
            let album = section.album.as_mut().expect("each section has a heading");
            album.source.group_url = Some(
                format!("https://musicbrainz.org/release-group/{page}")
                    .parse()
                    .expect("a catalog's page is a web address"),
            );
            section.discogs_page = Some(LIVE_PAGE.parse().expect("a web address"));
            section.discogs_page_with_narrowed_out = section.discogs_page.clone();
        }
        cards.groups = vec![group];
        let mut stage = BrowserStage::open(state, cards).await;
        stage.press(
            "Open the first album's page",
            "album-link:Low Tide Hours:https://musicbrainz.org/release-group/one",
        );
        stage.window.input.activate_accessibility();

        let mut reached = Vec::new();
        for _ in 0..5 {
            stage.window.input("Tab to the next control", |input| input.shortcut("tab"));
            let focused = stage.window.input.focused_aria();
            reached.push(focused["label"].as_str().expect("a control has a name").to_owned());
        }

        assert_eq!([&reached[1], &reached[2], &reached[4]], [WORDS, "MusicBrainz", WORDS]);
        stage.finish();
    }
}
