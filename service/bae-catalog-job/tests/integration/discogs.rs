//! Each Discogs request bae makes, asked with bae's client.

use crate::common::{Objects, Test};
use bae_catalogs::discogs::client::{DiscogsError, DiscogsSearchParams};
use bae_catalogs::rate_limiter::CallClass;
use tokio::sync::OnceCell;

const MASTERS: &str = r#"<master id="10"><main_release>1</main_release><artists><artist><id>1</id><name>Various</name></artist></artists><year>1999</year><title>Compilation Title</title></master>
<master id="11"><main_release>9</main_release><artists><artist><id>2</id><name>Artist Alpha</name></artist></artists><year>0</year><title>Unreleased Title</title></master>"#;

const RELEASES: &str = r#"<release id="1" status="Accepted"><artists><artist><id>1</id><name>Various</name></artist></artists><title>Compilation &amp; Friends</title><labels><label name="Label Records (2)" catno="LR 001" id="5"/></labels><formats><format name="CD" qty="1" text=""><descriptions><description>Compilation</description></descriptions></format></formats><country>Europe</country><released>1999-05-00</released><notes>Matrix &quot;A1&quot; &#38; more.
Second line.</notes><master_id is_main_release="true">10</master_id><tracklist><track><position>1</position><title>First Song</title><duration>3:00</duration><artists><artist><id>3</id><name>Track Artist Delta</name></artist></artists></track><track><position></position><title>Part Two</title></track><track><position>2</position><title>Second Song</title></track></tracklist><identifiers><identifier type="Barcode" value="0 12345 67890 5"/><identifier type="Matrix / Runout" value="XYZ"/></identifiers><companies><company><id>7</id><name>Pressing Plant</name></company></companies></release>
<release id="2" status="Accepted"><artists><artist><id>2</id><name>Artist Alpha (3)</name><anv>A. Alfa</anv><join>&amp;</join></artist><artist><id>4</id><name>Artist Beta</name></artist></artists><title>Single Title</title><labels><label name="Other" catno="none" id="6"/></labels><released>?</released><tracklist><track><position>A</position><title>Side</title></track></tracklist></release>
<release id="3" status="Accepted"><artists><artist><id>5</id><name>Artist Gamma</name></artist></artists><title>Orphan Title</title><master_id is_main_release="false">12</master_id><labels><label name="Nameless Records" catno="NR 1"/></labels><extraartists><artist><name>Unlinked Engineer</name><role>Mastered By</role></artist></extraartists><tracklist><track><position></position><title>Only</title></track><track><position></position><title>Suite</title><sub_tracks><track><position></position><title>Movement</title></track></sub_tracks></track></tracklist></release>
<release id="4" status="Accepted"><artists><artist><id>6</id><name>Artist Epsilon</name><join>,</join></artist><artist><id>7</id><name>Artist Zeta</name></artist></artists><title>Joint Title</title></release>
<release id="5" status="Accepted"><artists><artist><id>8</id><name>Of The</name></artist></artists><title>Short Title</title></release>"#;

/// The data, published once for this file's tests.
static PUBLISHED: OnceCell<Objects> = OnceCell::const_new();

async fn published() -> Test {
    let objects = PUBLISHED.get_or_init(|| async {
        let test = Test::start().await;
        test.publish_discogs(MASTERS, RELEASES).await;
        test.objects()
    });
    Test::over(objects.await).await
}

#[tokio::test]
async fn a_release_answers_what_the_dump_says() {
    let test = published().await;
    let (release, raw) = test.discogs().get_release("1", CallClass::REQUESTED).await.unwrap();

    assert_eq!(release.title, "Compilation & Friends");
    assert_eq!(release.year, Some(1999));
    assert_eq!(release.country.as_deref(), Some("Europe"));
    assert_eq!(release.master_id.as_deref(), Some("10"));
    assert_eq!(release.labels[0].name(), Some("Label Records"));
    assert_eq!(release.labels[0].catalog_number(), Some("LR 001"));
    assert_eq!(release.formats[0].descriptions, ["Compilation"]);
    assert_eq!(release.barcodes, ["0 12345 67890 5"]);
    assert_eq!(release.identifiers, ["XYZ"]);
    assert_eq!(release.companies, ["Pressing Plant"]);
    assert_eq!(release.notes.as_deref(), Some("Matrix \"A1\" & more.\nSecond line."));
    let kinds: Vec<&str> = release.tracklist.iter().map(|track| track.type_.as_str()).collect();
    assert_eq!(kinds, ["track", "heading", "track"]);
    assert_eq!(release.tracklist[0].artists[0].name, "Track Artist Delta");
    assert!(release.covers.is_empty());
    assert!(!raw.contains("images"));
}

#[tokio::test]
async fn a_master_answers_also_with_no_release_in_the_dump() {
    let test = published().await;
    let discogs = test.discogs();
    let (master, _) = discogs.get_master("10", CallClass::REQUESTED).await.unwrap();
    assert_eq!(master.title.as_deref(), Some("Compilation Title"));
    assert_eq!(master.main_release.as_deref(), Some("1"));
    let (master, _) = discogs.get_master("11", CallClass::REQUESTED).await.unwrap();
    assert_eq!(master.title.as_deref(), Some("Unreleased Title"));
    assert_eq!(master.year, None);
}

async fn found(test: &Test, params: DiscogsSearchParams) -> Vec<u64> {
    test.discogs()
        .search_with_params(&params, CallClass::REQUESTED)
        .await
        .unwrap()
        .into_iter()
        .map(|result| result.id)
        .collect()
}

/// A test that a search by one field finds the release `$id`.
macro_rules! finds {
    ($test:ident, $field:ident: $value:expr, $id:expr) => {
        #[tokio::test]
        async fn $test() {
            let params = DiscogsSearchParams {
                $field: Some($value.to_string()),
                ..DiscogsSearchParams::default()
            };
            assert_eq!(found(&published().await, params).await, [$id]);
        }
    };
}

finds!(a_search_finds_a_compilation_by_an_artist_on_one_of_its_tracks, text: "track artist delta", 1);
finds!(a_search_finds_by_a_printed_artist_name, text: "a alfa", 2);
finds!(a_search_finds_by_title, release_title: "friends", 1);
finds!(a_search_finds_by_company_name, label: "pressing plant", 1);
finds!(a_search_finds_by_label, label: "Label Records", 1);
finds!(a_search_finds_by_catalog_number, catno: "LR001", 1);
finds!(a_search_finds_by_barcode, barcode: "012345678905", 1);

#[tokio::test]
async fn a_result_states_what_the_dump_says_of_the_release() {
    let test = published().await;
    let params =
        DiscogsSearchParams { release_title: Some("single".to_string()), ..Default::default() };
    let results = test.discogs().search_with_params(&params, CallClass::REQUESTED).await.unwrap();
    assert_eq!(results[0].title, "A. Alfa & Artist Beta - Single Title");
    assert_eq!(results[0].year, None);
    assert_eq!(results[0].catno.as_deref(), Some("none"));
    assert_eq!(results[0].label, Some(vec!["Other".to_string()]));
    assert_eq!(results[0].master_id, None);
}

#[tokio::test]
async fn what_the_dump_lacks_is_not_found() {
    let test = published().await;
    let missing = test.discogs().get_release("999", CallClass::REQUESTED).await;
    assert!(matches!(missing, Err(DiscogsError::NotFound)), "{missing:?}");
}

#[tokio::test]
async fn a_master_the_dump_of_masters_lacks_is_not_found() {
    let test = published().await;
    let discogs = test.discogs();
    let (release, _) = discogs.get_release("3", CallClass::REQUESTED).await.unwrap();
    assert_eq!(release.master_id.as_deref(), Some("12"));
    let missing = discogs.get_master("12", CallClass::REQUESTED).await;
    assert!(matches!(missing, Err(DiscogsError::NotFound)), "{missing:?}");
}

/// The dump states no track's kind. Where no track has a position none is a
/// heading, and a track with tracks in it is an index.
#[tokio::test]
async fn a_tracklist_without_positions_has_tracks_and_indexes() {
    let test = published().await;
    let (release, _) = test.discogs().get_release("3", CallClass::REQUESTED).await.unwrap();
    let kinds: Vec<&str> = release.tracklist.iter().map(|track| track.type_.as_str()).collect();
    assert_eq!(kinds, ["track", "index"]);
}

#[tokio::test]
async fn a_search_by_an_artist_alone_leaves_its_empty_title_out() {
    let params = DiscogsSearchParams {
        text: Some("a alfa".to_string()),
        release_title: Some(String::new()),
        ..DiscogsSearchParams::default()
    };
    assert_eq!(found(&published().await, params).await, [2]);
}

/// A test that a search by one field finds nothing.
macro_rules! finds_nothing {
    ($test:ident, $field:ident: $value:expr) => {
        #[tokio::test]
        async fn $test() {
            let params = DiscogsSearchParams {
                $field: Some($value.to_string()),
                ..DiscogsSearchParams::default()
            };
            assert_eq!(found(&published().await, params).await, Vec::<u64>::new());
        }
    };
}

finds!(a_search_leaves_out_an_article_before_an_artist, text: "The Artist Gamma", 3);
finds!(a_search_finds_two_artists_written_with_and, text: "Artist Alpha and Artist Beta", 2);
finds!(a_search_finds_two_artists_written_with_an_ampersand, text: "Artist Alpha & Artist Beta", 2);
finds!(a_search_finds_two_artists_written_with_with, text: "Artist Alpha with Artist Beta", 2);
finds!(a_search_finds_two_artists_of_another_join_by_and, text: "Artist Epsilon and Artist Zeta", 4);
finds!(
    a_search_finds_two_artists_of_another_join_by_an_ampersand,
    text: "Artist Epsilon & Artist Zeta",
    4
);
finds!(a_search_finds_two_artists_of_another_join_by_with, text: "Artist Epsilon with Artist Zeta", 4);
finds!(a_search_leaves_out_a_common_word_of_a_title, release_title: "The Orphan Title", 3);
finds!(a_search_by_stop_words_alone_asks_for_them, text: "Of The", 5);
finds_nothing!(a_search_still_needs_each_other_word, text: "The Nobody");

/// The dump states no id for a credit with no artist page or for a label with
/// no label page. bae reads each as no id.
#[tokio::test]
async fn a_credit_and_a_label_without_ids_are_read() {
    let test = published().await;
    let (release, _) = test.discogs().get_release("3", CallClass::REQUESTED).await.unwrap();
    let credits = release.extraartists.unwrap();
    assert_eq!(credits[0].name, "Unlinked Engineer");
    assert_eq!(credits[0].id, None);
    assert_eq!(release.labels[0].name(), Some("Nameless Records"));
    assert_eq!(release.labels[0].discogs_label_id(), None);
}
