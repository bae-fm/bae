//! What a check asks the catalogs: what the pictures add, and nothing that the
//! run of the first answer asked.

use super::*;
use bae_catalogs::servers::CatalogServer;
use bae_catalogs::test_releases::discogs_search_json;

/// The barcode the cue sheet states.
const CUE_CODE: &str = "0075678164521";

/// A search's answer that finds nothing, of either catalog.
const NOTHING: &str = r#"{"releases":[],"results":[],"recordings":[],"count":0}"#;

/// The part of a MusicBrainz request that searches for the barcode `code`.
fn musicbrainz_barcode(code: &str) -> String {
    format!("query=barcode%3A{code}")
}

/// The part of a Discogs request that searches for the barcode `code`.
fn discogs_barcode(code: &str) -> String {
    format!("barcode={code}")
}

/// The requests of the catalogs, without those for pictures.
fn catalog_requests(fixture: &Fixture) -> Vec<String> {
    let paths = ["/ws/2/", "/database/", "/releases/", "/masters/"];
    let requests = fixture.provider.requests().into_iter();
    requests.filter(|target| paths.iter().any(|path| target.contains(path))).collect()
}

/// How many of `requests` contain `needle`.
fn containing(requests: &[String], needle: &str) -> usize {
    requests.iter().filter(|target| target.contains(needle)).count()
}

/// The title searches among `requests`, of MusicBrainz and of Discogs.
fn title_searches(requests: &[String]) -> (usize, usize) {
    let of = |search: &str| {
        requests
            .iter()
            .filter(|target| target.contains(search) && !target.contains("barcode"))
            .count()
    };
    (of("/ws/2/release?query="), of("/database/search"))
}

/// Read the pictures, which print `barcodes` and `lines`, wait for the check
/// they are owed, and return the catalog requests it sent.
async fn run_check(fixture: &Fixture, barcodes: &[&str], lines: &[&str]) -> Vec<String> {
    let before = catalog_requests(fixture).len();
    let (gate, _entered) = hold_pictures(&fixture.import, barcodes, lines);
    gate.open();
    finish(fixture).await;
    catalog_requests(fixture).split_off(before)
}

/// A MusicBrainz release of the folder's two tracks, with `fields` in place of
/// its own.
fn release_with(fixture: &Fixture, dir: &Path, id: &str, fields: serde_json::Value) -> String {
    let probed = fixture.probed_total_ms(dir);
    let mut release: serde_json::Value =
        serde_json::from_str(&mb_release_json(id, "rg-title", &[probed, 0])).unwrap();
    let release_fields = release.as_object_mut().expect("a release is an object");
    release_fields.extend(fields.as_object().expect("the fields are an object").clone());
    release.to_string()
}

/// A MusicBrainz search that finds `releases`, each with its id and `fields`.
fn search_finding(releases: &[(&str, serde_json::Value)]) -> String {
    let releases: Vec<serde_json::Value> = releases
        .iter()
        .map(|(id, fields)| {
            let mut release = serde_json::json!({
                "id": id,
                "title": "Album",
                "artist-credit": [{ "name": "Artist" }],
                "release-group": { "id": "rg-title" },
                "label-info": [],
            });
            let release_fields = release.as_object_mut().expect("a release is an object");
            release_fields.extend(fields.as_object().expect("the fields are an object").clone());
            release
        })
        .collect();
    serde_json::json!({ "releases": releases }).to_string()
}

/// Tag the two tracks of `dir` with an ISRC each.
fn tag_isrcs(fixture: &Fixture, dir: &Path) {
    for (name, isrc) in FLAC_FIXTURES.iter().zip(["USXXX2500001", "USXXX2500002"]) {
        let mut tag = lofty::ogg::tag::VorbisComments::default();
        tag.push("ISRC".to_string(), isrc.to_string());
        crate::test_fixtures::save_tag(&fixture.temp, dir.join(name), &tag);
    }
}

/// A Disc ID, ISRCs and a cue sheet's barcode are asked once: the check asks
/// the catalogs for the picture's barcode alone.
async fn the_first_answer_s_lookups_are_not_sent_again(reopened: bool) {
    let mut fixture = Fixture::new("check-asks-new").await;
    fixture.use_discogs().await;
    let dir = fixture.disc_id_candidate("Held Album");
    fixture.temp.write(dir.join("cover.jpg"), crate::test_fixtures::image_named("Held Album"));
    tag_isrcs(&fixture, &dir);
    let sheet: String = FLAC_FIXTURES
        .iter()
        .zip(1..)
        .map(|(name, number)| {
            format!("FILE \"{name}\" WAVE\n  TRACK {number:02} AUDIO\n    INDEX 01 00:00:00\n")
        })
        .collect();
    fixture.temp.write(dir.join("Disc.cue"), format!("CATALOG {CUE_CODE}\n{sheet}"));
    fixture.route_disc_id_match(&dir, "mb-disc", "rg-disc", 2);
    fixture.provider.route("/ws/2/recording", 200, NOTHING);
    fixture.provider.route("/release?", 200, NOTHING);
    fixture.provider.route("/database/search", 200, NOTHING);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-disc"));
    let first = catalog_requests(&fixture);
    for asked in [
        "/discid/".to_string(),
        "/ws/2/recording".to_string(),
        musicbrainz_barcode(CUE_CODE),
        discogs_barcode(CUE_CODE),
    ] {
        assert!(containing(&first, &asked) > 0, "{asked} in {first:?}");
    }

    if reopened {
        fixture.reopen().await;
    }
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(containing(&sent, &musicbrainz_barcode(CODE)), 1, "{sent:?}");
    assert_eq!(containing(&sent, &discogs_barcode(CODE)), 1, "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-disc"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_sends_only_the_picture_s_barcode() {
    the_first_answer_s_lookups_are_not_sent_again(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_a_reopened_library_sends_only_the_picture_s_barcode() {
    the_first_answer_s_lookups_are_not_sent_again(true).await;
}

/// The title search's release states the barcode that the picture shows, so
/// Discogs was searched by it, and answered `status`: the check asks
/// MusicBrainz for the barcode, and Discogs for nothing.
async fn a_barcode_searched_for_a_row_is_not_sent_again(reopened: bool, status: u16) {
    let mut fixture = Fixture::new("check-row-barcode").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    let found = mb_barcode_search_json_placed(&[("mb-title", "rg-title", CODE, "")]);
    fixture.provider.route(&musicbrainz_barcode(CODE), 200, found.clone());
    fixture.provider.route(&discogs_barcode(CODE), status, NOTHING);
    fixture.provider.route("/database/search", 200, NOTHING);
    fixture.provider.route("/release?", 200, found);
    let release = release_with(&fixture, &dir, "mb-title", serde_json::json!({}));
    fixture.provider.route("/release/mb-title?", 200, release);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let first = picked(&fixture, &dir).await;
    assert!(containing(&catalog_requests(&fixture), &discogs_barcode(CODE)) > 0);

    if reopened {
        fixture.reopen().await;
    }
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(containing(&sent, &musicbrainz_barcode(CODE)), 1, "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await, first);
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_that_a_row_was_searched_by_is_not_sent_again() {
    a_barcode_searched_for_a_row_is_not_sent_again(false, 200).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reopened_library_does_not_send_a_row_s_barcode_again() {
    a_barcode_searched_for_a_row_is_not_sent_again(true, 200).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_row_s_barcode_search_that_failed_is_not_sent_again() {
    a_barcode_searched_for_a_row_is_not_sent_again(false, 500).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_reopened_library_does_not_send_a_failed_barcode_search_again() {
    a_barcode_searched_for_a_row_is_not_sent_again(true, 500).await;
}

/// A picture's barcode that finds nothing leaves the answer as it was, and the
/// check makes no title search.
async fn a_barcode_that_finds_nothing(reopened: bool) {
    let mut fixture = Fixture::new("check-keeps-title").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Tagged");
    fixture.provider.route("/database/search", 200, NOTHING);
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let (first, revision) = stored_draft(&fixture, &dir).await;
    assert_eq!(first.draft.album_title, "Album");

    if reopened {
        fixture.reopen().await;
    }
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(containing(&sent, &musicbrainz_barcode(CODE)), 1, "{sent:?}");
    assert_eq!(containing(&sent, &discogs_barcode(CODE)), 1, "{sent:?}");
    assert_eq!(title_searches(&catalog_requests(&fixture)), (1, 1));
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
    assert_eq!(stored_draft(&fixture, &dir).await, (first, revision));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_that_finds_nothing_leaves_the_match_and_searches_no_title() {
    a_barcode_that_finds_nothing(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_that_finds_nothing_in_a_reopened_library_searches_no_title() {
    a_barcode_that_finds_nothing(true).await;
}

/// Each catalog fails every request but the search for the picture's barcode,
/// which finds the release the folder is matched to: the match stays.
#[tokio::test(flavor = "multi_thread")]
async fn a_catalog_that_fails_since_the_first_answer_takes_no_match_away() {
    let mut fixture = Fixture::new("check-catalogs-fail").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    let musicbrainz = mb_barcode_search_json_placed(&[("mb-title", "rg-title", CODE, "")]);
    let discogs = discogs_search_json("70000101", PAIRED_BARCODE_AS_DISCOGS_PRINTS_IT);
    fixture.provider.route("/release?", 200, musicbrainz.clone());
    let release = release_with(&fixture, &dir, "mb-title", serde_json::json!({}));
    fixture.provider.route("/release/mb-title?", 200, release);
    fixture.provider.route("/database/search", 200, discogs.clone());
    fixture.provider.route("/releases/70000101", 200, two_track_discogs_release("70000101"));
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let link = fixture.stored_for(&dir).await.unwrap().release_link;
    assert!(link.is_some());

    fixture.reopen().await;
    fixture.provider.set_routes(vec![
        (&musicbrainz_barcode(CODE), 200, musicbrainz),
        (&discogs_barcode(CODE), 200, discogs),
        ("", 500, String::new()),
    ]);
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(fixture.stored_for(&dir).await.unwrap().release_link, link);
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
}

/// Discogs failed the first answer's title search: the picture's barcode finds
/// a release, which the folder is matched to, and the search's failure goes
/// with its results.
#[tokio::test(flavor = "multi_thread")]
async fn a_barcode_that_finds_the_release_drops_a_failed_title_search() {
    let fixture = Fixture::new("check-failed-title").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    fixture.provider.route(&discogs_barcode(CODE), 200, NOTHING);
    fixture.provider.route("/database/search", 500, "");
    route_catalogs(&fixture, &dir, &[("mb-barcode", "DE")]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;

    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(title_searches(&sent), (0, 0), "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-barcode"));
}

/// The title search's release failed to read in the first answer. The
/// picture's barcode finds the same release, and the title search's failure
/// goes with its results: the check reads the release again and picks it.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_that_failed_for_the_title_search_is_asked_for_a_barcode_s_release() {
    let fixture = Fixture::new("check-failed-read").await;
    let dir = fixture.pictured_candidate("Held Album");
    fixture.provider.route("/release/mb-title?", 500, "");
    let found = mb_barcode_search_json_placed(&[("mb-title", "rg-title", CODE, "")]);
    fixture.provider.route(&musicbrainz_barcode(CODE), 200, found);
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await, None);

    let release = release_with(&fixture, &dir, "mb-title", serde_json::json!({}));
    fixture.provider.reroute("/release/mb-title?", 200, release);
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(containing(&sent, "/release/mb-title?"), 1, "{sent:?}");
    assert_eq!(title_searches(&sent), (0, 0), "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
}

/// The ISRCs find a MusicBrainz release, and the title search the Discogs
/// release that shares its row, which fails to read. Only the title search led
/// to the Discogs release, so the check that the picture's barcode finds both
/// in reads it again.
#[tokio::test(flavor = "multi_thread")]
async fn a_title_search_s_failed_read_goes_also_in_the_row_of_an_isrc_release() {
    let fixture = Fixture::new("check-isrc-row").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    tag_isrcs(&fixture, &dir);
    let recordings = serde_json::json!({ "count": 1, "recordings": [{
        "isrcs": ["USXXX2500001"],
        "artist-credit": [{ "name": "Artist" }],
        "releases": [{ "id": "mb-isrc", "title": "Album", "date": "1996", "barcode": CODE,
            "release-group": { "id": "rg-title" } }],
    }] });
    fixture.provider.route("/ws/2/recording", 200, recordings.to_string());
    let found = mb_barcode_search_json_placed(&[("mb-isrc", "rg-title", CODE, "")]);
    fixture.provider.route(&musicbrainz_barcode(CODE), 200, found);
    fixture.provider.route("/release?", 200, NOTHING);
    let fields = serde_json::json!({ "date": "1996", "barcode": CODE });
    let release = release_with(&fixture, &dir, "mb-isrc", fields);
    fixture.provider.route("/release/mb-isrc?", 200, release);
    fixture.provider.route("/release-group/rg-title?", 200, r#"{"id":"rg-title"}"#);
    fixture.provider.route("/database/search", 200, discogs_search_json("70000101", CODE));
    fixture.provider.route("/releases/70000101", 500, "");
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await, None);

    let mut discogs: serde_json::Value =
        serde_json::from_str(&two_track_discogs_release("70000101")).unwrap();
    discogs["identifiers"] = serde_json::json!([{ "type": "Barcode", "value": CODE }]);
    fixture.provider.reroute("/releases/70000101", 200, discogs.to_string());
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(containing(&sent, "/releases/70000101"), 1, "{sent:?}");
    assert!(fixture.stored_for(&dir).await.unwrap().release_link.is_some(), "{sent:?}");
}

/// The title search finds a MusicBrainz release and the Discogs release it
/// links, whose master page fails. The picture's barcode finds the MusicBrainz
/// release alone, so its row is looked up at Discogs by the link: the check
/// reads the Discogs release from storage.
#[tokio::test(flavor = "multi_thread")]
async fn a_linked_release_that_the_first_answer_read_is_not_asked_for_again() {
    let mut fixture = Fixture::new("check-linked-read").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    let found = mb_barcode_search_json_placed(&[("mb-linking", "rg-title", CODE, "")]);
    fixture.provider.route(&musicbrainz_barcode(CODE), 200, found);
    fixture.provider.route(&discogs_barcode(CODE), 200, NOTHING);
    let dated = serde_json::json!({ "date": "1996" });
    fixture.provider.route("/release?", 200, search_finding(&[("mb-linking", dated)]));
    let links = serde_json::json!({ "date": "1996", "relations": [
        { "url": { "resource": "https://www.discogs.com/release/70000401" } }
    ] });
    let release = release_with(&fixture, &dir, "mb-linking", links);
    fixture.provider.route("/release/mb-linking?", 200, release);
    fixture.provider.route("/release-group/rg-title?", 200, r#"{"id":"rg-title"}"#);
    let hit = serde_json::json!({ "results": [
        { "id": 70000401, "type": "release", "title": "Artist - Album", "year": "1996" }
    ] });
    fixture.provider.route("/database/search", 200, hit.to_string());
    let mut linked: serde_json::Value =
        serde_json::from_str(&two_track_discogs_release("70000401")).unwrap();
    linked["master_id"] = serde_json::json!(909);
    fixture.provider.route("/releases/70000401", 200, linked.to_string());
    fixture.provider.route("/masters/909", 500, "");
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    let first = catalog_requests(&fixture);
    assert!(containing(&first, "/release/mb-linking?") > 0, "{first:?}");
    assert!(containing(&first, "/releases/70000401") > 0, "{first:?}");
    assert!(containing(&first, "/masters/909") > 0, "{first:?}");
    let link = fixture.stored_for(&dir).await.unwrap().release_link;
    assert!(link.is_some());

    fixture.reopen().await;
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_eq!(containing(&sent, "/releases/70000401"), 0, "{sent:?}");
    assert_eq!(containing(&sent, "/masters/909"), 0, "{sent:?}");
    assert_eq!(fixture.stored_for(&dir).await.unwrap().release_link, link);
}

/// Pictures that add no barcode and no catalog number cause no request.
#[tokio::test(flavor = "multi_thread")]
async fn pictures_that_add_nothing_send_no_request() {
    let mut fixture = Fixture::new("check-adds-nothing").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album");
    fixture.provider.route("/database/search", 200, NOTHING);
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;

    fixture.reopen().await;
    let sent = run_check(&fixture, &[], &["printed on the sleeve"]).await;

    assert_eq!(sent, Vec::<String>::new());
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-title"));
    assert!(!owed(&fixture, &fixture.content_hash(&dir)).await);
}

/// The first answer sets a release aside unread, for stating no year. The
/// pictures name its country, so the check reads it and picks it.
#[tokio::test(flavor = "multi_thread")]
async fn a_picture_s_text_raises_a_release_set_aside_unread() {
    let fixture = Fixture::new("check-raises-unread").await;
    let dir = fixture.pictured_candidate("Held Album");
    let dated = serde_json::json!({ "date": "1996", "country": "US" });
    let undated = serde_json::json!({ "country": "DE" });
    let found = search_finding(&[("mb-dated", dated.clone()), ("mb-german", undated.clone())]);
    fixture.provider.route("/release?", 200, found);
    for (id, fields) in [("mb-dated", dated), ("mb-german", undated)] {
        let release = release_with(&fixture, &dir, id, fields);
        fixture.provider.route(&format!("/release/{id}?"), 200, release);
    }
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-dated"));
    assert_eq!(fixture.count_release_lookups("mb-german"), 0);

    let sent = run_check(&fixture, &[], &["Made in Germany"]).await;

    assert_eq!(containing(&sent, "/release/mb-german?"), 1, "{sent:?}");
    assert_eq!(containing(&sent, "/release/mb-dated?"), 0, "{sent:?}");
    assert_eq!(title_searches(&sent), (0, 0), "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-german"));
}

/// The first answer reads two releases and offers the one whose notes the
/// folder's name states. The pictures name the other's country: the check
/// searches Discogs for it, and reads it from storage.
#[tokio::test(flavor = "multi_thread")]
async fn a_picture_s_text_raises_a_release_that_was_read_and_set_aside() {
    let mut fixture = Fixture::new("check-raises-read").await;
    fixture.use_discogs().await;
    let dir = fixture.pictured_candidate("Held Album Remastered");
    let noted = serde_json::json!({ "country": "US", "barcode": "0012345678905" });
    let german = serde_json::json!({ "country": "DE", "barcode": "4006381333931" });
    let found = search_finding(&[("mb-noted", noted.clone()), ("mb-german", german.clone())]);
    fixture.provider.route("/release?", 200, found);
    fixture.provider.route("/database/search", 200, NOTHING);
    let mut remastered = noted;
    remastered["disambiguation"] = serde_json::json!("Remastered");
    for (id, fields) in [("mb-noted", remastered), ("mb-german", german)] {
        let release = release_with(&fixture, &dir, id, fields);
        fixture.provider.route(&format!("/release/{id}?"), 200, release);
    }
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-noted"));
    assert_eq!(fixture.count_release_lookups("mb-german"), 1);
    let first = catalog_requests(&fixture);
    assert_eq!(containing(&first, &discogs_barcode("4006381333931")), 0, "{first:?}");

    fixture.reopen().await;
    let sent = run_check(&fixture, &[], &["Made in Germany"]).await;

    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(containing(&sent, &discogs_barcode("4006381333931")), 1, "{sent:?}");
    assert_eq!(picked(&fixture, &dir).await.as_deref(), Some("mb-german"));
}

/// With another server picked since the first answer, the check asks it
/// everything.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_after_another_server_was_picked_runs_from_the_start() {
    let mirror = bae_util::test_host::FakeHost::start().await;
    let fixture = Fixture::mirrored(&mirror).await;
    let dir = fixture.pictured_candidate("Held Album");
    for host in [&mirror, &fixture.provider] {
        host.route(&musicbrainz_barcode(CODE), 200, NOTHING);
        host.route("/release?", 200, mb_search_json("mb-title", "rg-title"));
        let release = release_with(&fixture, &dir, "mb-title", serde_json::json!({}));
        host.route("/release/mb-title?", 200, release);
    }
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    assert_eq!(catalog_requests(&fixture), Vec::<String>::new(), "the mirror answers");

    fixture.pick_musicbrainz_server(CatalogServer::Official).await;
    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(title_searches(&sent), (1, 0), "{sent:?}");
    assert_eq!(containing(&sent, &musicbrainz_barcode(CODE)), 1, "{sent:?}");
}

/// With other lookup choices than the first answer's run, which a cancelled
/// run leaves, the check searches by them.
#[tokio::test(flavor = "multi_thread")]
async fn a_check_after_a_lookup_choice_changed_runs_from_the_start() {
    let mut fixture = Fixture::new("check-choice-changed").await;
    let dir = fixture.pictured_candidate("Held Album");
    route_catalogs(&fixture, &dir, &[]);
    fixture.scan(1).await;
    first_answer(&fixture, &dir).await;
    fixture.provider.hold("/release?");
    let words = LookupChoiceEdit::SearchBy { album: "Other".to_string(), artist: String::new() };
    change_lookups(&fixture, &dir, words).await;
    fixture.provider.wait_for_request("/release?", 2).await;
    fixture.identification().cancel(vec![crate::CandidateKey::folder(&dir)]).await.unwrap();
    fixture.provider.release();
    fixture.reopen().await;
    assert!(owed(&fixture, &fixture.content_hash(&dir)).await);

    let sent = run_check(&fixture, &[CODE], &[]).await;

    assert_eq!(containing(&sent, "Other"), 1, "{sent:?}");
    assert_eq!(containing(&sent, &musicbrainz_barcode(CODE)), 1, "{sent:?}");
}
