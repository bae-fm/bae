//! Each Discogs request bae makes, asked with bae's client.

mod common;

use bae_catalogs::discogs::client::{DiscogsError, DiscogsSearchParams};
use bae_catalogs::rate_limiter::CallClass;
use common::Test;

const MASTERS: &str = r#"<master id="10"><main_release>1</main_release><artists><artist><id>1</id><name>Various</name></artist></artists><year>1999</year><title>Compilation Title</title></master>
<master id="11"><main_release>9</main_release><artists><artist><id>2</id><name>Artist Alpha</name></artist></artists><year>0</year><title>Unreleased Title</title></master>"#;

const RELEASES: &str = r#"<release id="1" status="Accepted"><artists><artist><id>1</id><name>Various</name></artist></artists><title>Compilation &amp; Friends</title><labels><label name="Label Records (2)" catno="LR 001" id="5"/></labels><formats><format name="CD" qty="1" text=""><descriptions><description>Compilation</description></descriptions></format></formats><country>Europe</country><released>1999-05-00</released><notes>Matrix &quot;A1&quot; &#38; more.
Second line.</notes><master_id is_main_release="true">10</master_id><tracklist><track><position>1</position><title>First Song</title><duration>3:00</duration><artists><artist><id>3</id><name>Track Artist Delta</name></artist></artists></track><track><position></position><title>Part Two</title></track><track><position>2</position><title>Second Song</title></track></tracklist><identifiers><identifier type="Barcode" value="0 12345 67890 5"/><identifier type="Matrix / Runout" value="XYZ"/></identifiers><companies><company><id>7</id><name>Pressing Plant</name></company></companies></release>
<release id="2" status="Accepted"><artists><artist><id>2</id><name>Artist Alpha (3)</name><anv>A. Alpha</anv><join>&amp;</join></artist><artist><id>4</id><name>Artist Beta</name></artist></artists><title>Single Title</title><labels><label name="Other" catno="none" id="6"/></labels><released>?</released><tracklist><track><position>A</position><title>Side</title></track></tracklist></release>"#;

async fn published() -> Test {
    let test = Test::start().await;
    test.publish_discogs(MASTERS, RELEASES).await;
    test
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

#[tokio::test]
async fn a_search_finds_a_compilation_by_an_artist_on_one_of_its_tracks() {
    let test = published().await;
    let params = DiscogsSearchParams {
        text: Some("track artist delta".to_string()),
        ..DiscogsSearchParams::default()
    };
    assert_eq!(found(&test, params).await, [1]);
}

#[tokio::test]
async fn a_search_finds_by_each_field_bae_asks() {
    let test = published().await;
    let text = |value: &str| Some(value.to_string());
    for params in [
        DiscogsSearchParams { release_title: text("friends"), ..Default::default() },
        DiscogsSearchParams { label: text("pressing plant"), ..Default::default() },
        DiscogsSearchParams { label: text("Label Records"), ..Default::default() },
        DiscogsSearchParams { catno: text("LR001"), ..Default::default() },
        DiscogsSearchParams { barcode: text("012345678905"), ..Default::default() },
    ] {
        assert_eq!(found(&test, params.clone()).await, [1], "{params:?}");
    }
    let by_name = DiscogsSearchParams { text: text("a alpha"), ..Default::default() };
    assert_eq!(found(&test, by_name).await, [2]);
}

#[tokio::test]
async fn a_result_states_what_the_dump_says_of_the_release() {
    let test = published().await;
    let params =
        DiscogsSearchParams { release_title: Some("single".to_string()), ..Default::default() };
    let results = test.discogs().search_with_params(&params, CallClass::REQUESTED).await.unwrap();
    assert_eq!(results[0].title, "A. Alpha & Artist Beta - Single Title");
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
