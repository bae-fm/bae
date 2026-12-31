//! Each Discogs request bae makes about people, asked with bae's client.

use crate::common::{MusicBrainzData, Objects, Test};
use bae_catalogs::artist_lists::{AlbumSection, ArtistList, ListNext, ListedItem};
use bae_catalogs::discogs::client::Discogs;
use bae_catalogs::musicbrainz::MusicBrainz;
use bae_catalogs::providers::{CatalogSession, Providers};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::wikidata::Wikidata;
use bae_types::credit_role::{CreditRole, CreditRoleKind};
use std::fmt::Write as _;
use std::sync::Arc;
use tokio::sync::OnceCell;

/// The artist that the parts below are of.
const ARTISTS: &str = r#"<artist><id>1</id><name>Artist</name></artist>
<artist><id>2</id><name>Artist Alpha (2)</name><realname>Private Name</realname><profile>Plays [a=Artist].</profile><urls><url>https://example.com/alpha</url></urls><namevariations><name>Alfa</name><name>アルファ</name></namevariations><members><name id="3">Member Beta</name></members><groups><name id="4">Group Gamma (3)</name></groups></artist>
<artist><id>3</id><name>Member Beta</name></artist>
<artist><id>5</id><name>Lone Epsilon</name></artist>
<artist><id>9</id><name>Artist Alpha</name></artist>
<artist><id>10</id><name>Prolific Delta</name></artist>"#;

const MASTERS: &str = r#"<master id="20"><main_release>100</main_release><artists><artist><id>3</id><name>Member Beta</name></artist></artists><year>1990</year><title>Later Part</title></master>
<master id="21"><main_release>102</main_release><artists><artist><id>3</id><name>Member Beta</name></artist></artists><year>1991</year><title>Main Part</title></master>
<master id="22"><main_release>104</main_release><artists><artist><id>3</id><name>Member Beta</name></artist></artists><year>1992</year><title>Earliest Part</title></master>"#;

/// A release `id` of `artist` in `year` with `rest` inside it.
fn release(id: u32, artist: u32, year: u32, title: &str, rest: &str) -> String {
    format!(
        "<release id=\"{id}\"><artists><artist><id>{artist}</id><name>Someone ({artist})</name></artist></artists><title>{title}</title><released>{year}</released>{rest}</release>\n"
    )
}

/// The credit of artist 2 with `role`.
fn credit(role: &str) -> String {
    format!("<artist><id>2</id><name>Artist Alpha (2)</name><role>{role}</role></artist>")
}

fn releases() -> String {
    let credited = |role: &str| format!("<extraartists>{}</extraartists>", credit(role));
    let mut releases = String::new();
    // The job's look-up of artist 1 needs one of their releases.
    releases += &release(5, 1, 1970, "Looked Up Title", "");
    // The artist's own release, and an unofficial one.
    releases += &release(1, 2, 1980, "Own Title", "");
    let unofficial = "<formats><format name=\"CD\" qty=\"1\"><descriptions><description>Unofficial Release</description></descriptions></format></formats>";
    releases += &release(2, 2, 1981, "Unofficial Title", unofficial);
    // Credited on the release and on a track, one role twice.
    let both = format!(
        "{}<tracklist><track><position>1</position><title>A</title><extraartists>{}</extraartists></track></tracklist>",
        credited("Producer [Executive, Assistant]"),
        credit("Mixed By, Producer [Executive, Assistant]"),
    );
    releases += &release(3, 3, 1982, "Credited Title", &both);
    releases += &release(
        4,
        3,
        1983,
        "Track Title",
        "<tracklist><track><position>1</position><title>A</title><artists><artist><id>2</id><name>Artist Alpha (2)</name></artist></artists></track></tracklist>",
    );
    // A master whose main release the artist has no part in, and a later one
    // where they do.
    releases += &release(100, 3, 1990, "Later Part", "<master_id>20</master_id>");
    let later = format!("<master_id>20</master_id>{}", credited("Engineer"));
    releases += &release(101, 3, 1995, "Later Part", &later);
    // A master whose main release they have a part in, and an earlier one.
    let main = format!("<master_id>21</master_id>{}", credited("Mastered By"));
    releases += &release(102, 3, 1991, "Main Part", &main);
    let earlier = format!("<master_id>21</master_id>{}", credited("Engineer"));
    releases += &release(103, 3, 1985, "Main Part", &earlier);
    // A master whose main release they have no part in, and two others.
    releases += &release(104, 3, 1992, "Earliest Part", "<master_id>22</master_id>");
    let second = format!("<master_id>22</master_id>{}", credited("Remix"));
    releases += &release(105, 3, 1999, "Earliest Part", &second);
    let first = format!("<master_id>22</master_id>{}", credited("Lacquer Cut By"));
    releases += &release(106, 3, 1993, "Earliest Part", &first);
    // Two releases of one master that the dump of masters lacks.
    releases += &release(7, 5, 1976, "Lost Master Title", "<master_id>99</master_id>");
    releases += &release(8, 5, 1977, "Lost Master Title", "<master_id>99</master_id>");
    // A release of an artist that the dump of artists lacks.
    releases += &release(6, 194, 1975, "Gathered Title", "");
    // More releases of one artist than a page has.
    for id in 1000..1105 {
        write!(releases, "{}", release(id, 10, 2000, &format!("Prolific {id}"), "")).unwrap();
    }
    releases
}

/// MusicBrainz's data, which bae asks which release group links each entry of
/// a Discogs list.
fn musicbrainz() -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.kinds();
    data.artist(1, "Artist");
    data.label(1, "Label Records");
    data.release(1, "Release Title", 1, 1, "");
    data.listed_artist(1);
    data
}

/// The data, published once for this file's tests.
static PUBLISHED: OnceCell<Objects> = OnceCell::const_new();

async fn published() -> Test {
    let objects = PUBLISHED.get_or_init(|| async {
        let test = Test::start().await;
        test.publish_musicbrainz(&musicbrainz()).await;
        test.publish_discogs_artists(ARTISTS, MASTERS, &releases()).await;
        test.objects()
    });
    Test::over(objects.await).await
}

fn session(test: &Test) -> CatalogSession {
    let (http, _) = test.http();
    let providers = Providers::for_test(
        http.clone(),
        Arc::new(MusicBrainz::for_test(http.clone())),
        Arc::new(Discogs::for_test(http.clone())),
        Arc::new(Wikidata::for_test(http)),
    );
    CatalogSession::new(Some(Arc::new(test.discogs())), Vec::new(), providers)
}

#[tokio::test]
async fn an_artist_answers_what_the_dump_says_without_a_picture() {
    let test = published().await;

    let artist = test.discogs().get_artist("2", CallClass::REQUESTED).await.unwrap();

    assert_eq!(artist.name, "Artist Alpha");
    assert_eq!(artist.profile.as_deref(), Some("Plays Artist."));
    assert_eq!(artist.links, ["https://example.com/alpha"]);
    assert_eq!(artist.name_variations, ["Alfa", "アルファ"]);
    assert!(artist.pictures.is_empty());
    let named = |members: &[bae_catalogs::person_sources::CatalogMembership]| {
        members.iter().map(|m| (m.id.clone(), m.name.clone())).collect::<Vec<_>>()
    };
    assert_eq!(named(&artist.members), [("3".to_string(), "Member Beta".to_string())]);
    assert_eq!(named(&artist.bands), [("4".to_string(), "Group Gamma".to_string())]);
    let (_, _, raw) = test.ask("/artists/2").await;
    assert_eq!(raw.get("realname"), None);
}

async fn searched(test: &Test, name: &str) -> Vec<String> {
    let found = test.discogs().search_artists(name, CallClass::REQUESTED).await.unwrap();
    found.into_iter().map(|found| found.id).collect()
}

#[tokio::test]
async fn a_search_finds_an_artist_by_each_name_the_most_released_first() {
    let test = published().await;

    // Both are of the name, and the one with releases comes first.
    assert_eq!(searched(&test, "artist alpha").await, ["2", "9"]);
    assert_eq!(searched(&test, "alfa").await, ["2"]);
    assert_eq!(searched(&test, "アルファ").await, ["2"]);
    assert_eq!(searched(&test, "delta").await, ["10"]);
    assert_eq!(searched(&test, "private").await, Vec::<String>::new());
}

#[tokio::test]
async fn each_entry_of_a_list_has_the_role_the_rules_give() {
    let test = published().await;

    let (status, _, body) =
        test.ask("/artists/2/releases?sort=year&sort_order=asc&page=1&per_page=100").await;

    assert_eq!(status, 200, "{body}");
    let entries: Vec<(&str, u64, &str)> = body["releases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let text = |name: &str| entry[name].as_str().unwrap();
            (text("type"), entry["id"].as_u64().unwrap(), text("role"))
        })
        .collect();
    assert_eq!(
        entries,
        [
            ("release", 1, "Main"),
            ("release", 2, "UnofficialRelease"),
            ("release", 3, "Producer [Executive, Assistant], Mixed By"),
            ("release", 4, "TrackAppearance"),
            ("master", 20, "Engineer"),
            ("master", 21, "Mastered By"),
            ("master", 22, "Lacquer Cut By"),
        ]
    );
    assert_eq!(body["releases"][0]["artist"], "Someone");
    assert_eq!(body["releases"][4]["year"], 1990);
    assert_eq!(body["releases"][4]["title"], "Later Part");
    assert_eq!(body["pagination"]["items"], 7);
}

/// Such a master has no page to open, so each of its releases is listed by
/// itself.
#[tokio::test]
async fn the_releases_of_a_master_the_dump_lacks_are_listed_as_releases() {
    let test = published().await;

    let (status, _, body) = test.ask(&format!("/artists/5/{FIRST_PAGE}")).await;

    assert_eq!(status, 200, "{body}");
    let entries: Vec<(&str, u64)> = body["releases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry["type"].as_str().unwrap(), entry["id"].as_u64().unwrap()))
        .collect();
    assert_eq!(entries, [("release", 7), ("release", 8)]);
    assert_eq!(body["pagination"]["items"], 2);
}

#[tokio::test]
async fn bae_reads_a_list_in_pages_and_takes_the_sections_of_its_roles() {
    let test = published().await;
    let session = session(&test);
    let read = |artist: &'static str, from| {
        session.read_artist_list(ArtistList::Discogs, artist, from, CallClass::REQUESTED)
    };

    let first = read("10", 0).await.unwrap();
    assert_eq!(first.entries.total, 105);
    assert_eq!(first.items.len(), 100);
    assert_eq!(first.next, ListNext::From(2));
    let second = read("10", 2).await.unwrap();
    assert_eq!(second.items.len(), 5);
    assert_eq!(second.next, ListNext::Done);
    let mut keys: Vec<String> = first
        .items
        .iter()
        .chain(&second.items)
        .map(|item| match item {
            ListedItem::Album(album) => album.page.key(),
            ListedItem::Work(work) => work.id.clone(),
        })
        .collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 105);

    let parts = read("2", 0).await.unwrap();
    let sections: Vec<(String, Vec<AlbumSection>)> = parts
        .items
        .iter()
        .filter_map(|item| match item {
            ListedItem::Album(album) => Some((album.title.clone(), album.sections.clone())),
            ListedItem::Work(_) => None,
        })
        .collect();
    let own = sections.iter().find(|(title, _)| title == "Own Title").unwrap();
    assert_eq!(own.1, [AlbumSection::Albums]);
    let later = sections.iter().find(|(title, _)| title == "Later Part").unwrap();
    assert_eq!(later.1, [AlbumSection::Role(CreditRole::Kind(CreditRoleKind::Engineer))]);
}

/// Discogs' dump of artists has no Various, whom releases name.
#[tokio::test]
async fn an_artist_that_releases_name_and_the_dump_lacks_answers_with_their_name() {
    let test = published().await;

    let artist = test.discogs().get_artist("194", CallClass::REQUESTED).await.unwrap();

    assert_eq!(artist.name, "Someone");
    assert_eq!(searched(&test, "someone").await, ["194"]);
    let read = session(&test)
        .read_artist_list(ArtistList::Discogs, "194", 0, CallClass::REQUESTED)
        .await
        .unwrap();
    assert_eq!(read.entries.total, 1);
}

const FIRST_PAGE: &str = "releases?sort=year&sort_order=asc&page=1&per_page=100";

#[tokio::test]
async fn an_artist_of_no_release_has_an_empty_list() {
    let test = published().await;

    let (status, _, body) = test.ask(&format!("/artists/9/{FIRST_PAGE}")).await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body["releases"], serde_json::json!([]));
}

/// Ask `path`, which names an artist the data lacks.
async fn assert_not_found(path: String) {
    let test = published().await;

    let (status, _, body) = test.ask(&path).await;

    assert_eq!(status, 404, "{path}: {body}");
}

#[tokio::test]
async fn an_artist_the_data_lacks_is_not_found() {
    assert_not_found("/artists/11".to_string()).await;
}

#[tokio::test]
async fn the_releases_of_an_artist_the_data_lacks_are_not_found() {
    assert_not_found(format!("/artists/11/{FIRST_PAGE}")).await;
}
