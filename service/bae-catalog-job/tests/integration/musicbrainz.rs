//! Each MusicBrainz request bae makes, asked with bae's client.

use crate::common::{mbid, Kind, MusicBrainzData, Objects, Test};
use bae_catalogs::musicbrainz::{DiscogsPage, ReleaseSearchParams};
use bae_catalogs::rate_limiter::CallClass;
use tokio::sync::OnceCell;

const DISC_ID: &str = "abcdefghijklmnopqrstuvwxy12-";

/// One release with everything an answer states, and one whose artist is
/// written in simplified Chinese characters.
fn data() -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.kinds();
    data.artist(1, "Artist Alpha");
    data.artist(2, "Performer Beta");
    data.artist(3, "Composer Gamma");
    data.artist(4, "测试乐队");
    data.label(1, "Label Records");
    data.release(1, "Album Title", 1, 1, "0123456789012");
    data.release(2, "Another Album", 4, 1, "999");
    data.disc(1, 1, 1, DISC_ID);
    data.row("release_country", &[(0, "1"), (1, "1"), (2, "1999"), (3, "3"), (4, "\\N")]);
    data.row("iso_3166_1", &[(0, "1"), (1, "XX")]);
    data.row("area", &[(0, "1"), (2, "Some Country"), (3, "1")]);
    data.row("isrc", &[(1, "1"), (2, "XXAAA9900001")]);
    // The performer plays on the recording, which performs the composer's
    // work, and the release and its group link their Discogs pages.
    for (id, name) in [(1, "instrument"), (2, "performance"), (3, "composer"), (4, "discogs")] {
        let id = id.to_string();
        data.row("link_type", &[(0, &id), (6, name)]);
        data.row("link", &[(0, &id), (1, &id), (10, "f")]);
    }
    data.row("link_attribute_type", &[(0, "1"), (4, &mbid(Kind::Work, 99)), (5, "guitar")]);
    data.row("link_attribute", &[(0, "1"), (1, "1")]);
    data.row("l_artist_recording", &[(1, "1"), (2, "2"), (3, "1"), (6, "0"), (7, "")]);
    data.row("work", &[(0, "1"), (1, &mbid(Kind::Work, 1)), (2, "Work Title"), (4, "")]);
    data.row("l_recording_work", &[(1, "2"), (2, "1"), (3, "1"), (6, "0")]);
    data.row("l_artist_work", &[(1, "3"), (2, "3"), (3, "1"), (6, "0"), (7, "")]);
    data.row("url", &[(0, "1"), (2, "https://www.discogs.com/release/500")]);
    data.row("url", &[(0, "2"), (2, "https://www.discogs.com/master/600")]);
    data.row("l_release_url", &[(1, "4"), (2, "1"), (3, "1")]);
    data.row("l_release_group_url", &[(1, "4"), (2, "1"), (3, "2")]);
    // A release and a group that were merged into the first ones.
    let merged_release = mbid(Kind::Release, 90);
    data.row("release_gid_redirect", &[(0, &merged_release), (1, "1")]);
    let merged_group = mbid(Kind::Group, 90);
    data.row("release_group_gid_redirect", &[(0, &merged_group), (1, "1")]);
    data.listed_artist(1);
    data
}

/// The data, published once for this file's tests.
static PUBLISHED: OnceCell<Objects> = OnceCell::const_new();

async fn published() -> Test {
    let objects = PUBLISHED.get_or_init(|| async {
        let test = Test::start().await;
        test.publish_musicbrainz(&data()).await;
        test.objects()
    });
    Test::over(objects.await).await
}

#[tokio::test]
async fn a_release_lookup_answers_what_bae_reads() {
    let test = published().await;
    let (release, raw) = test
        .musicbrainz()
        .lookup_release_by_id(&mbid(Kind::Release, 1), CallClass::REQUESTED)
        .await
        .unwrap();

    assert_eq!(release.title, "Album Title");
    assert_eq!(release.date.as_deref(), Some("1999-03"));
    assert_eq!(release.country.as_deref(), Some("XX"));
    assert_eq!(release.barcode.as_deref(), Some("0123456789012"));
    assert_eq!(release.label_info[0].catalog_number.as_deref(), Some("CAT-1"));
    let medium = &release.media[0];
    assert_eq!(medium.format.as_deref(), Some("CD"));
    assert_eq!(medium.discs[0].id, DISC_ID);
    let track = &medium.tracks[0];
    assert_eq!(track.title.as_deref(), Some("Track 1"));
    assert_eq!(track.length, Some(180_000));
    let relations = &track.recording.as_ref().unwrap().relations;
    assert_eq!(relations[0].attributes, vec!["guitar".to_string()]);
    assert_eq!(relations[0].direction.as_deref(), Some("backward"));
    let work = relations[1].work.as_ref().unwrap();
    assert_eq!(work.title, "Work Title");
    assert_eq!(work.relations[0].relation_type.as_deref(), Some("composer"));
    assert!(!raw.contains("annotation") && !raw.contains("cover-art-archive"));
    assert!(release.cover_art_archive.is_none());
}

#[tokio::test]
async fn a_release_group_lookup_answers_its_links() {
    let test = published().await;
    let json = test
        .musicbrainz()
        .fetch_release_group_json(&mbid(Kind::Group, 1), CallClass::REQUESTED)
        .await
        .unwrap();
    let group = bae_catalogs::musicbrainz::parse_release_group(&json).unwrap();
    assert_eq!(group.title.as_deref(), Some("Album Title"));
    assert_eq!(group.first_release_date.as_deref(), Some("1999-03"));
    assert_eq!(
        bae_catalogs::musicbrainz::relation_urls(&group.relations).collect::<Vec<_>>(),
        ["https://www.discogs.com/master/600"]
    );
}

#[tokio::test]
async fn a_merged_releases_old_id_answers_the_release_it_became() {
    let test = published().await;
    let (release, _) = test
        .musicbrainz()
        .lookup_release_by_id(&mbid(Kind::Release, 90), CallClass::REQUESTED)
        .await
        .unwrap();
    assert_eq!(release.id, mbid(Kind::Release, 1));
}

#[tokio::test]
async fn a_merged_groups_old_id_answers_the_group_it_became() {
    let test = published().await;
    let json = test
        .musicbrainz()
        .fetch_release_group_json(&mbid(Kind::Group, 90), CallClass::REQUESTED)
        .await
        .unwrap();
    let group = bae_catalogs::musicbrainz::parse_release_group(&json).unwrap();
    assert_eq!(group.id, mbid(Kind::Group, 1));
}

#[tokio::test]
async fn a_disc_id_lookup_answers_each_release_of_the_disc() {
    let test = published().await;
    let releases =
        test.musicbrainz().lookup_by_discid(DISC_ID, CallClass::REQUESTED).await.unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].0.id, mbid(Kind::Release, 1));
}

#[tokio::test]
async fn discogs_pages_find_what_links_them() {
    let test = published().await;
    let release = DiscogsPage::Release("500".to_string());
    let master = DiscogsPage::Master("600".to_string());
    let unknown = DiscogsPage::Release("501".to_string());
    let musicbrainz = test.musicbrainz();

    let several = musicbrainz
        .lookup_discogs_pages(&[release.clone(), master.clone(), unknown], CallClass::REQUESTED)
        .await
        .unwrap();
    assert_eq!(several[&release], vec![mbid(Kind::Release, 1)]);
    assert_eq!(several[&master], vec![mbid(Kind::Group, 1)]);
    assert_eq!(several.len(), 2);

    let one = musicbrainz
        .lookup_discogs_pages(std::slice::from_ref(&release), CallClass::REQUESTED)
        .await
        .unwrap();
    assert_eq!(one[&release], vec![mbid(Kind::Release, 1)]);
}

async fn found(test: &Test, params: ReleaseSearchParams) -> Vec<String> {
    test.musicbrainz()
        .search_releases_with_params(&params, CallClass::REQUESTED)
        .await
        .unwrap()
        .into_iter()
        .map(|release| release.title)
        .collect()
}

/// A test that a search by one field finds the releases titled `$titles`.
macro_rules! finds {
    ($test:ident, $field:ident: $value:expr, $titles:expr) => {
        #[tokio::test]
        async fn $test() {
            let params = ReleaseSearchParams {
                $field: Some($value.to_string()),
                ..ReleaseSearchParams::default()
            };
            let mut titles = found(&published().await, params).await;
            titles.sort();
            let expected: &[&str] = &$titles;
            assert_eq!(titles, expected);
        }
    };
}

finds!(a_search_finds_by_artist, artist: "alpha Artist", ["Album Title"]);
finds!(a_search_finds_by_title, album: "album TITLE", ["Album Title"]);
finds!(a_search_finds_by_label, label: "Label Records", ["Album Title", "Another Album"]);
finds!(a_search_finds_by_catalog_number, catalog_number: "cat 1", ["Album Title"]);
finds!(a_search_finds_by_barcode, barcode: "123456789012", ["Album Title"]);
finds!(a_search_finds_nothing_by_a_barcode_no_release_has, barcode: "5", []);
finds!(a_search_finds_by_a_barcode_typed_with_a_space, barcode: "123456 789012", ["Album Title"]);
finds!(a_search_finds_nothing_by_a_barcode_that_is_no_code, barcode: "a:b", []);

/// `release:(+"Album") AND label:"" AND catno:" " AND barcode:`, a title beside
/// three fields with no value.
#[tokio::test]
async fn a_search_field_with_no_value_counts_as_not_given() {
    let test = published().await;
    let query = "release%3A%28%2B%22Another%22%29%20AND%20label%3A%22%22\
                 %20AND%20catno%3A%22%20%22%20AND%20barcode%3A";

    let (status, _, body) = test.ask(&format!("/ws/2/release?fmt=json&query={query}")).await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["releases"][0]["title"], "Another Album");
}

#[tokio::test]
async fn a_search_in_traditional_characters_finds_simplified_ones() {
    let test = published().await;
    let params = ReleaseSearchParams {
        artist: Some("測試樂隊".to_string()),
        ..ReleaseSearchParams::default()
    };
    assert_eq!(found(&test, params).await, ["Another Album"]);
}

#[tokio::test]
async fn a_search_with_a_label_finds_a_release_past_the_first_hundred() {
    let mut data = MusicBrainzData::default();
    data.artist(1, "Artist Alpha");
    data.label(1, "Common Records");
    data.label(2, "Rare Sounds");
    for id in 1..=150 {
        let label = if id == 130 { 2 } else { 1 };
        data.release(id, "Same Title", 1, label, "");
    }
    data.listed_artist(1);
    let test = Test::start().await;
    test.publish_musicbrainz(&data).await;

    let search = |label: Option<&str>, album: Option<&str>| ReleaseSearchParams {
        label: label.map(str::to_string),
        album: album.map(str::to_string),
        ..ReleaseSearchParams::default()
    };
    let releases = test
        .musicbrainz()
        .search_releases_with_params(
            &search(Some("Rare Sounds"), Some("Same Title")),
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].id, mbid(Kind::Release, 130));
    assert_eq!(found(&test, search(Some("Rare Sounds"), None)).await, ["Same Title"]);
}

#[tokio::test]
async fn an_isrc_search_answers_the_recordings_with_their_releases() {
    let test = published().await;
    let recordings = test
        .musicbrainz()
        .search_recordings_by_isrcs(
            &["XXAAA9900001".to_string(), "XXAAA9900002".to_string()],
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    assert_eq!(recordings.len(), 1);
    assert_eq!(recordings[0].isrcs, ["XXAAA9900001"]);
    assert_eq!(recordings[0].releases[0].title, "Album Title");
}
