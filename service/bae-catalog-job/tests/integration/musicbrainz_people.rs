//! Each MusicBrainz request bae makes about people, asked with bae's client.

use crate::common::{mbid, Kind, MusicBrainzData, Objects, Test};
use bae_catalogs::artist_lists::{
    AlbumPage, AlbumSection, ArtistList, ListNext, ListRead, ListedItem, RoleTargetKind,
};
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::musicbrainz::{MbArtist, MbArtistKind, MusicBrainz};
use bae_catalogs::providers::{CatalogSession, Providers};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::wikidata::Wikidata;
use bae_types::credit_role::{CreditRole, CreditRoleKind};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::OnceCell;

/// The band, whom the job looks up.
const BAND: u32 = 1;
const DRUMMER: u32 = 2;
const SINGER: u32 = 3;
/// An artist of one of the band's names with fewer releases.
const NAMESAKE: u32 = 4;
const VARIOUS: u32 = 5;
/// An artist whose name has the band's in it.
const TRIBUTE: u32 = 6;
/// An artist who plays on more recordings than one part of an answer holds.
const SESSION: u32 = 7;
/// The session player's recordings, from this number.
const SESSIONS: u32 = 1000;
const SESSION_RECORDINGS: u32 = 2000;

/// The band's albums are numbered from 1: more than a page of them.
const ALBUMS: u32 = 105;
const BOOTLEG: u32 = 200;
const NO_RELEASE: u32 = 201;
const COMPILATION: u32 = 300;
/// An id that no release or group has, which redirects to one.
const OLD: u32 = 9000;

/// The recording on the compilation and on the band's first album.
const RECORDING: u32 = 500;

fn artist(data: &mut MusicBrainzData, id: u32, name: &str, sort: &str, extra: &[(usize, &str)]) {
    let number = id.to_string();
    let gid = mbid(Kind::Artist, id);
    let mut cells = vec![(0, number.as_str()), (1, gid.as_str()), (2, name), (3, sort), (16, "f")];
    cells.extend_from_slice(extra);
    if !cells.iter().any(|(column, _)| *column == 13) {
        cells.push((13, ""));
    }
    data.row("artist", &cells);
    data.row("artist_credit_name", &[(0, &number), (1, "0"), (2, &number), (3, name), (4, "")]);
}

/// A release group of `artist` with one release of `status`, if any.
fn group(data: &mut MusicBrainzData, id: u32, title: &str, artist: u32, status: Option<&str>) {
    let number = id.to_string();
    let artist = artist.to_string();
    let gid = mbid(Kind::Group, id);
    data.row("release_group", &[(0, &number), (1, &gid), (2, title), (3, &artist), (4, "1")]);
    if let Some(status) = status {
        release(data, id, id, title, &artist, status);
    }
}

fn release(
    data: &mut MusicBrainzData,
    id: u32,
    group: u32,
    title: &str,
    credit: &str,
    status: &str,
) {
    let number = id.to_string();
    let group = group.to_string();
    let gid = mbid(Kind::Release, id);
    data.row(
        "release",
        &[
            (0, &number),
            (1, &gid),
            (2, title),
            (3, credit),
            (4, &group),
            (5, status),
            (9, ""),
            (10, ""),
        ],
    );
}

/// The recording on the release `release`, the only track of its only medium.
fn track(data: &mut MusicBrainzData, release: u32, recording: u32, credit: u32) {
    let medium = release.to_string();
    let recording = recording.to_string();
    let credit = credit.to_string();
    data.row("medium", &[(0, &medium), (1, &medium), (2, "1"), (3, "1")]);
    data.row(
        "track",
        &[
            (2, &recording),
            (3, &medium),
            (4, "1"),
            (5, "1"),
            (6, "Song Title"),
            (7, &credit),
            (8, "1000"),
            (11, "f"),
        ],
    );
}

fn date(data: &mut MusicBrainzData, release: u32, year: &str) {
    data.row(
        "release_unknown_country",
        &[(0, &release.to_string()), (1, year), (2, "1"), (3, "1")],
    );
}

fn data() -> MusicBrainzData {
    let mut data = MusicBrainzData::default();
    data.kinds();
    data.row("release_status", &[(0, "3"), (1, "Bootleg")]);
    data.row("artist_type", &[(0, "1"), (1, "Person")]);
    data.row("artist_type", &[(0, "2"), (1, "Group")]);
    data.row("area", &[(0, "1"), (2, "Some Country"), (3, "1")]);
    data.row("iso_3166_1", &[(0, "1"), (1, "XX")]);
    // A town in a region of that country, which another country contains.
    data.row("area", &[(0, "2"), (2, "Some Region"), (3, "2")]);
    data.row("area", &[(0, "3"), (2, "Some Town"), (3, "3")]);
    data.row("area", &[(0, "4"), (2, "Larger Country"), (3, "1")]);
    data.row("iso_3166_1", &[(0, "4"), (1, "AA")]);
    data.link(50, "part of");
    data.row("l_area_area", &[(1, "50"), (2, "1"), (3, "2")]);
    data.row("l_area_area", &[(1, "50"), (2, "2"), (3, "3")]);
    data.row("l_area_area", &[(1, "50"), (2, "4"), (3, "1")]);
    artist(
        &mut data,
        BAND,
        "Band Alpha",
        "Alpha, Band",
        &[(4, "1970"), (7, "1990"), (8, "5"), (10, "2"), (11, "1"), (13, "the first")],
    );
    artist(&mut data, DRUMMER, "Drummer Beta", "Beta, Drummer", &[(10, "1"), (11, "3")]);
    artist(&mut data, SINGER, "Singer Gamma", "Gamma, Singer", &[]);
    artist(&mut data, NAMESAKE, "Band Alpha", "Band Alpha", &[]);
    artist(&mut data, VARIOUS, "Various Artists", "Various Artists", &[]);
    artist(&mut data, TRIBUTE, "Band Alpha Tribute", "Band Alpha Tribute", &[]);
    data.row("artist_alias_type", &[(0, "1"), (1, "Artist name")]);
    data.row("artist_alias_type", &[(0, "3"), (1, "Search hint")]);
    data.row("artist_alias", &[(1, "1"), (2, "Банд Альфа"), (6, "1")]);
    data.row("artist_alias", &[(1, "1"), (2, "Bnad Alpha"), (6, "3")]);
    data.row("artist_gid_redirect", &[(0, &mbid(Kind::Artist, 90)), (1, "1")]);

    // Two members and what they play, and a link.
    data.link(1, "member of band");
    data.link(2, "member of band");
    data.link(3, "wikidata");
    data.link(4, "instrument");
    data.link(5, "producer");
    data.row("link_attribute_type", &[(0, "1"), (4, &mbid(Kind::Work, 91)), (5, "drums")]);
    data.row("link_attribute_type", &[(0, "2"), (4, &mbid(Kind::Work, 92)), (5, "original")]);
    data.row("link_attribute_type", &[(0, "3"), (4, &mbid(Kind::Work, 93)), (5, "lead vocals")]);
    data.row("link_attribute", &[(0, "1"), (1, "1")]);
    data.row("link_attribute", &[(0, "1"), (1, "2")]);
    data.row("link_attribute_credit", &[(0, "1"), (1, "1"), (2, "tubs")]);
    data.row("link_attribute", &[(0, "2"), (1, "3")]);
    data.row("link_attribute", &[(0, "4"), (1, "1")]);
    data.row("l_artist_artist", &[(1, "1"), (2, "2"), (3, "1"), (6, "0")]);
    data.row("l_artist_artist", &[(1, "2"), (2, "3"), (3, "1"), (6, "0")]);
    let item = "https://www.wikidata.org/wiki/Q1";
    data.row("url", &[(0, "1"), (2, item)]);
    data.row("l_artist_url", &[(1, "3"), (2, "1"), (3, "1")]);

    // The band's albums, one of bootlegs alone, one of no release, and a
    // compilation.
    data.label(1, "Label Records");
    for id in 1..=ALBUMS {
        group(&mut data, id, &format!("Album {id:03}"), BAND, Some("1"));
        date(&mut data, id, "1980");
    }
    group(&mut data, BOOTLEG, "Bootleg Title", BAND, Some("3"));
    group(&mut data, NO_RELEASE, "Unreleased Title", BAND, None);
    group(&mut data, COMPILATION, "Compilation Title", VARIOUS, Some("1"));
    // The compilation came out before the album that has the recording.
    date(&mut data, COMPILATION, "1975");
    data.row("release_group_secondary_type", &[(0, "1"), (1, "Compilation"), (3, "1")]);
    data.row("release_group_secondary_type_join", &[(0, "300"), (1, "1")]);
    let song = mbid(Kind::Recording, RECORDING);
    data.row("recording", &[(0, "500"), (1, &song), (2, "Song Title"), (3, "1")]);
    track(&mut data, 1, RECORDING, BAND);
    track(&mut data, COMPILATION, RECORDING, BAND);
    data.row("recording_gid_redirect", &[(0, &mbid(Kind::Recording, 90)), (1, "500")]);
    data.row("release_gid_redirect", &[(0, &mbid(Kind::Release, OLD)), (1, "2")]);
    data.row("release_group_gid_redirect", &[(0, &mbid(Kind::Group, OLD)), (1, "1")]);

    // The drummer plays on the recording and produces a release and a group.
    data.row("l_artist_recording", &[(1, "4"), (2, "2"), (3, "500"), (6, "0"), (7, "")]);
    data.row("l_artist_release", &[(1, "5"), (2, "2"), (3, "2"), (6, "0"), (7, "")]);
    data.listed_artist(3);
    data.row("l_artist_release_group", &[(1, "5"), (2, "2"), (3, "3"), (6, "0")]);

    artist(&mut data, SESSION, "Session Delta", "Delta, Session", &[]);
    sessions(&mut data);

    // The singer composes a work, which the band's recording also performs.
    data.link(6, "performance");
    let work = mbid(Kind::Work, 1);
    data.row("work", &[(0, "1"), (1, &work), (2, "Work Title"), (4, "")]);
    data.row("l_artist_work", &[(1, "901"), (2, "3"), (3, "1"), (6, "0"), (7, "")]);
    data.row("l_recording_work", &[(1, "6"), (2, "500"), (3, "1"), (6, "0")]);
    data.row("work_gid_redirect", &[(0, &mbid(Kind::Work, 90)), (1, "1")]);
    data
}

/// The session player plays on each of many recordings, the compilation's
/// later tracks.
fn sessions(data: &mut MusicBrainzData) {
    let medium = COMPILATION.to_string();
    let credit = VARIOUS.to_string();
    let player = SESSION.to_string();
    for (position, id) in (SESSIONS..SESSIONS + SESSION_RECORDINGS).enumerate() {
        let number = id.to_string();
        let position = (position + 2).to_string();
        let gid = mbid(Kind::Recording, id);
        data.row("recording", &[(0, &number), (1, &gid), (2, "Session Title"), (3, &credit)]);
        data.row(
            "track",
            &[
                (2, &number),
                (3, &medium),
                (4, &position),
                (5, &position),
                (6, "Session Title"),
                (7, &credit),
                (8, "1000"),
                (11, "f"),
            ],
        );
        data.row("l_artist_recording", &[(1, "4"), (2, &player), (3, &number), (6, "0"), (7, "")]);
    }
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

fn session(test: &Test) -> CatalogSession {
    let (http, _) = test.http();
    let providers = Providers::for_test(
        http.clone(),
        Arc::new(MusicBrainz::for_test(http.clone())),
        Arc::new(bae_catalogs::discogs::client::Discogs::for_test(http.clone())),
        Arc::new(Wikidata::for_test(http)),
    );
    CatalogSession::new(None, Vec::new(), providers)
}

async fn artist_of(test: &Test, id: u32) -> MbArtist {
    test.musicbrainz().lookup_artist(&mbid(Kind::Artist, id), CallClass::REQUESTED).await.unwrap()
}

async fn list(test: &Test, list: ArtistList, artist: u32, from: u32) -> ListRead {
    let artist = mbid(Kind::Artist, artist);
    session(test).read_artist_list(list, &artist, from, CallClass::REQUESTED).await.unwrap()
}

#[tokio::test]
async fn an_artist_answers_its_fields_members_and_links() {
    let test = published().await;

    let band = artist_of(&test, BAND).await;

    assert_eq!(band.name, "Band Alpha");
    // The search hint is a misspelling.
    assert_eq!(band.aliases, ["Банд Альфа"]);
    assert_eq!(band.links, ["https://www.wikidata.org/wiki/Q1"]);
    assert_eq!(band.says.disambiguation.as_deref(), Some("the first"));
    assert_eq!(band.says.kind, Some(MbArtistKind::Group));
    assert_eq!(band.says.country.as_deref(), Some("XX"));
    assert_eq!(band.says.begin.as_deref(), Some("1970"));
    assert_eq!(band.says.end.as_deref(), Some("1990-05"));
    let members: Vec<(&str, &[String])> = band
        .members
        .iter()
        .map(|member| (member.name.as_str(), member.instruments.as_slice()))
        .collect();
    let tubs = ["tubs".to_string()];
    let vocals = ["lead vocals".to_string()];
    assert_eq!(members, [("Drummer Beta", &tubs[..]), ("Singer Gamma", &vocals[..])]);
    assert!(band.bands.is_empty());
    let drummer = artist_of(&test, DRUMMER).await;
    assert_eq!(drummer.bands.iter().map(|band| &band.name).collect::<Vec<_>>(), ["Band Alpha"]);
    // The country that contains the town.
    assert_eq!(drummer.says.country.as_deref(), Some("XX"));
    assert_eq!(artist_of(&test, 90).await, band);
}

async fn searched(test: &Test, name: &str) -> Vec<String> {
    let found = test.musicbrainz().search_artists(name, CallClass::REQUESTED).await.unwrap();
    found.into_iter().map(|found| found.id).collect()
}

#[tokio::test]
async fn a_search_puts_those_of_the_name_first_and_of_them_the_most_released() {
    let test = published().await;
    let band = [BAND, NAMESAKE, TRIBUTE].map(|id| mbid(Kind::Artist, id));

    assert_eq!(searched(&test, "BAND ALPHA").await, band);
    // By a sort name, by an alias in another script, and by a search hint.
    assert_eq!(searched(&test, "Alpha, Band").await[0], band[0]);
    assert_eq!(searched(&test, "банд альфа").await, band[..1]);
    assert_eq!(searched(&test, "Bnad").await, band[..1]);
    assert_eq!(searched(&test, "Nobody").await, Vec::<String>::new());
}

#[tokio::test]
async fn the_release_groups_are_listed_in_pages_without_the_bootlegs() {
    let test = published().await;

    let first = list(&test, ArtistList::MusicBrainzAlbums, BAND, 0).await;

    // The albums and the group of no release.
    assert_eq!(first.entries.total, ALBUMS + 1);
    assert_eq!(first.next, ListNext::From(100));
    let second = list(&test, ArtistList::MusicBrainzAlbums, BAND, 100).await;
    assert_eq!(second.next, ListNext::Done);
    let mut titles: Vec<String> = first
        .items
        .iter()
        .chain(&second.items)
        .map(|item| match item {
            ListedItem::Album(album) => album.title.clone(),
            ListedItem::Work(work) => work.title.clone(),
        })
        .collect();
    titles.sort_unstable();
    let mut expected: Vec<String> = (1..=ALBUMS).map(|id| format!("Album {id:03}")).collect();
    expected.push("Unreleased Title".to_string());
    assert_eq!(titles, expected);
}

/// The works that the artist's list has.
async fn works_of(test: &Test, artist: u32) -> (u32, Vec<String>) {
    let read = list(test, ArtistList::MusicBrainzWorks, artist, 0).await;
    let titles = read
        .items
        .into_iter()
        .map(|item| match item {
            ListedItem::Work(work) => work.title,
            ListedItem::Album(album) => album.title,
        })
        .collect();
    (read.entries.total, titles)
}

#[tokio::test]
async fn the_works_are_those_of_the_artists_relationships_and_recordings() {
    let test = published().await;

    assert_eq!(works_of(&test, SINGER).await, (1, vec!["Work Title".to_string()]));
    // The band's recording performs the work, which the band didn't write.
    assert_eq!(works_of(&test, BAND).await, (2, vec!["Listed Work".to_string()]));
}

/// Ask for the work by `id`, which is the singer's work.
async fn assert_the_singers_work(id: u32) {
    let test = published().await;

    let work =
        session(&test).read_listed_work(&mbid(Kind::Work, id), CallClass::REQUESTED).await.unwrap();

    assert_eq!(work.musicbrainz_work_id, mbid(Kind::Work, 1));
    assert_eq!(work.title, "Work Title");
    assert_eq!(work.events.len(), 1);
}

#[tokio::test]
async fn a_work_answers_its_writers() {
    assert_the_singers_work(1).await;
}

#[tokio::test]
async fn a_work_answers_by_its_old_id() {
    assert_the_singers_work(90).await;
}

#[tokio::test]
async fn the_relationships_list_an_album_and_what_is_left_to_resolve() {
    let test = published().await;

    let read = list(&test, ArtistList::MusicBrainzRoles, DRUMMER, 0).await;

    let [ListedItem::Album(album)] = &read.items[..] else { panic!("{:?}", read.items) };
    assert_eq!(album.page, AlbumPage::ReleaseGroup(mbid(Kind::Group, 3)));
    assert_eq!(album.title, "Album 003");
    let targets: Vec<(RoleTargetKind, &str)> =
        read.unresolved.iter().map(|role| (role.kind, role.id.as_str())).collect();
    let release = mbid(Kind::Release, 2);
    let recording = mbid(Kind::Recording, RECORDING);
    assert_eq!(
        targets,
        [
            (RoleTargetKind::Release, release.as_str()),
            (RoleTargetKind::Recording, recording.as_str()),
        ]
    );
}

/// The title and year of the album that a role on `id` is resolved to.
async fn resolved(kind: RoleTargetKind, id: String) -> (String, Option<i32>) {
    let test = published().await;
    let role = CreditRole::Kind(CreditRoleKind::Producer);
    let targets = BTreeMap::from([(id, vec![role.clone()])]);
    let items = session(&test).resolve_roles(kind, &targets, CallClass::REQUESTED).await.unwrap();
    let [ListedItem::Album(album)] = &items[..] else { panic!("{items:?}") };
    assert_eq!(album.sections, [AlbumSection::Role(role)]);
    (album.title.clone(), album.year)
}

/// The recording's album is its own, not the compilation that came out before.
async fn assert_the_recordings_album(id: u32) {
    let album = resolved(RoleTargetKind::Recording, mbid(Kind::Recording, id)).await;

    assert_eq!(album, ("Album 001".to_string(), Some(1980)));
}

async fn assert_the_releases_album(id: u32) {
    let album = resolved(RoleTargetKind::Release, mbid(Kind::Release, id)).await;

    assert_eq!(album, ("Album 002".to_string(), Some(1980)));
}

#[tokio::test]
async fn a_recording_resolves_to_its_album() {
    assert_the_recordings_album(RECORDING).await;
}

#[tokio::test]
async fn a_recording_resolves_by_its_old_id() {
    assert_the_recordings_album(90).await;
}

#[tokio::test]
async fn a_release_resolves_to_its_album() {
    assert_the_releases_album(2).await;
}

#[tokio::test]
async fn a_release_resolves_by_its_old_id() {
    assert_the_releases_album(OLD).await;
}

/// A listed album of the group `group` is read from the first album's release.
async fn assert_the_first_albums_release(group: u32) {
    let test = published().await;
    let key = ListedAlbumKey::ReleaseGroup(mbid(Kind::Group, group));

    let read = session(&test).read_listed_album(&key, CallClass::REQUESTED).await.unwrap();

    assert_eq!(read.release.key(), mbid(Kind::Release, 1));
}

#[tokio::test]
async fn a_listed_album_is_read_from_the_release_of_its_group() {
    assert_the_first_albums_release(1).await;
}

#[tokio::test]
async fn a_listed_album_is_read_by_the_old_id_of_its_group() {
    assert_the_first_albums_release(OLD).await;
}

/// bae looks a release or a recording up by itself when a search leaves it
/// out.
#[tokio::test]
async fn a_search_by_ids_and_a_look_up_answer_what_bae_ranks_releases_by() {
    let test = published().await;
    let song = mbid(Kind::Recording, RECORDING);

    let (status, _, searched) =
        test.ask(&format!("/ws/2/recording?query=rid%3A%28{song}%29&limit=100&fmt=json")).await;
    assert_eq!(status, 200, "{searched}");
    let (status, _, looked_up) = test
        .ask(&format!("/ws/2/recording/{song}?inc=releases+release-groups+artist-credits&fmt=json"))
        .await;
    assert_eq!(status, 200, "{looked_up}");

    assert_eq!(searched["recordings"][0], looked_up);
    let releases = looked_up["releases"].as_array().unwrap();
    assert_eq!(releases.len(), 2);
    assert_eq!(releases[0]["release-group"]["secondary-types"][0], "Compilation");
    assert_eq!(releases[0]["date"], "1975-01-01");
    assert_eq!(releases[0]["status"], "Official");
    // The compilation's credit isn't the recording's.
    assert_eq!(releases[0]["artist-credit"][0]["name"], "Various Artists");
    assert_eq!(releases[1].get("artist-credit"), None);
    let release = mbid(Kind::Release, OLD);
    let (status, _, listed) = test
        .ask(&format!("/ws/2/release/{release}?inc=release-groups+artist-credits&fmt=json"))
        .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(listed["release-group"]["title"], "Album 002");
}

#[tokio::test]
async fn an_answer_longer_than_a_part_is_whole() {
    let test = published().await;

    let read = list(&test, ArtistList::MusicBrainzRoles, SESSION, 0).await;

    assert_eq!(read.unresolved.len(), SESSION_RECORDINGS as usize);
}

/// Ask `path` of a service that has read nothing yet, so that its reads count
/// the pointer, the manifest and the indexes too: the answer has `count`
/// entries in `entries`, and takes few reads.
async fn assert_few_reads(path: &str, entries: &str, count: usize) {
    let test = published().await;

    let (status, _, body) = test.ask(path).await;

    assert_eq!(status, 200, "{body}");
    assert_eq!(body[entries].as_array().unwrap().len(), count);
    let reads = test.cloud.read_from.lock().unwrap().len();
    assert!(reads <= 20, "{reads} reads");
}

#[tokio::test]
async fn the_relationships_of_the_busiest_artist_read_few_objects() {
    let session = mbid(Kind::Artist, SESSION);
    let relationships = "release-group-rels+release-rels+recording-rels+artist-credits";
    let path = format!("/ws/2/artist/{session}?inc={relationships}");

    assert_few_reads(&path, "relations", SESSION_RECORDINGS as usize).await;
}

#[tokio::test]
async fn a_search_of_the_most_recordings_reads_few_objects() {
    let ids: Vec<String> = (0..100).map(|n| mbid(Kind::Recording, SESSIONS + n * 20)).collect();
    let ids = ids.join("%20OR%20");

    assert_few_reads(
        &format!("/ws/2/recording?query=rid%3A%28{ids}%29&limit=100"),
        "recordings",
        100,
    )
    .await;
}

#[tokio::test]
async fn a_whole_page_of_release_groups_reads_few_objects() {
    let band = mbid(Kind::Artist, BAND);
    let path = format!(
        "/ws/2/release-group?artist={band}&inc=artist-credits\
         &release-group-status=website-default&limit=100&offset=0"
    );

    assert_few_reads(&path, "release-groups", 100).await;
}

/// Ask `path`, which names what the data lacks.
async fn assert_not_found(path: String) {
    let test = published().await;

    let (status, _, body) = test.ask(&path).await;

    assert_eq!(status, 404, "{path}: {body}");
}

#[tokio::test]
async fn an_artist_the_data_lacks_is_not_found() {
    let artist = mbid(Kind::Artist, 9);

    assert_not_found(format!("/ws/2/artist/{artist}?inc=url-rels+artist-rels+aliases")).await;
}

#[tokio::test]
async fn the_works_of_an_artist_the_data_lacks_are_not_found() {
    let artist = mbid(Kind::Artist, 9);

    assert_not_found(format!("/ws/2/work?artist={artist}&inc=artist-rels+work-rels")).await;
}

#[tokio::test]
async fn the_releases_of_a_group_the_data_lacks_are_not_found() {
    assert_not_found(format!("/ws/2/release?release-group={}", mbid(Kind::Group, 999))).await;
}

#[tokio::test]
async fn a_work_the_data_lacks_is_not_found() {
    let work = mbid(Kind::Work, 999);

    assert_not_found(format!("/ws/2/work/{work}?inc=artist-rels+work-rels")).await;
}
