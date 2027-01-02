//! The library the reads run on: one of each thing a read names, among as many
//! others as a series asks for, written through each domain's own writes.

use crate::extras::{self, Minted, OTHER_NAME};
use crate::folders::{folders, Folders};
use crate::lacked_sources;
use crate::playing;
use crate::shared::Shares;
use bae_catalogs::artist_lists::{
    AlbumPage, AlbumSection, ArtistList, ListNext, ListRead, ListedAlbum, ListedItem, ListedWork,
    RoleTargetKind, UnresolvedRole,
};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::musicbrainz::DiscogsPage;
use bae_catalogs::person_fill::{FetchedPerson, FilledMemberships, PersonFill, PersonRecords};
use bae_catalogs::person_sources::CatalogMembership;
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_members::collections::Stars;
use bae_members::profiles::Sharing;
use bae_playback::tables::{ContextFill, ManualPlace, PlaybackQueueTables, TracksStart};
use bae_records::test_fixtures::audio::store_audio;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::write_person_image;
use bae_records::test_fixtures::{bulk_library, labels, long_release, test_records, write_cover};
use bae_store::Store;
use bae_transfers::DownloadStep;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};
use bae_util::test_files::TestFolder;
use bae_util::test_ids::test_uuid;

/// How many of each thing a library holds beside what the reads name.
#[derive(Clone, Copy)]
pub(crate) struct Holds {
    /// Albums of other people, each played, listed in the named playlist,
    /// queued and rated, and as many folders to import: a multiple of ten.
    pub(crate) albums: usize,
    /// Tracks of the named release, of the named folder to import and of the album that the
    /// library lacks, and parts of the work that it lacks.
    pub(crate) tracks: usize,
    /// Albums and works that credit the named person.
    pub(crate) credits: usize,
    /// Albums that the catalogs list for the named person: ten or more.
    pub(crate) listed: usize,
}

impl Holds {
    /// How many of each the smallest library of each series has.
    pub(crate) const EACH: usize = 10;

    pub(crate) const FEW: Self =
        Self { albums: Self::EACH, tracks: Self::EACH, credits: Self::EACH, listed: Self::EACH };

    /// The albums that MusicBrainz lists for the named person, of the
    /// [`Holds::listed`] that the two catalogs list: all but the last three
    /// tenths.
    pub(crate) fn musicbrainz_listed(self) -> std::ops::Range<usize> {
        0..self.listed - self.listed * 3 / 10
    }

    /// The albums that Discogs lists: all but the first three tenths, so that
    /// both catalogs list four tenths.
    pub(crate) fn discogs_listed(self) -> std::ops::Range<usize> {
        self.listed * 3 / 10..self.listed
    }
}

/// A library with the rows a series asks for, open.
pub(crate) struct GrownLibrary {
    pub(crate) store: Store,
    pub(crate) holds: Holds,
    pub(crate) playlist: String,
    /// The entries of the named playlist, in its order.
    pub(crate) entries: Vec<uuid::Uuid>,
    pub(crate) member: String,
    pub(crate) folders: Folders,
    /// The tracks of the named release, in its order.
    pub(crate) release_tracks: Vec<String>,
    /// The audio file of the first of them.
    pub(crate) release_file: String,
    pub(crate) minted: Minted,
    /// What the library has if two people share it.
    pub(crate) shares: Option<Shares>,
    _files: TestFolder,
}

/// The person [`Holds::credits`] counts the albums of.
pub(crate) fn person() -> String {
    test_uuid("person")
}

/// Album `number` of the named person.
pub(crate) fn credited_album(number: usize) -> String {
    test_uuid(&format!("credited album {number}"))
}

/// The track of [`credited_album`] `number`, which performs [`credited_work`]
/// `number`.
pub(crate) fn credited_track(number: usize) -> String {
    test_uuid(&format!("credited track {number}"))
}

/// The other track of [`credited_album`] `number`, which performs no work and
/// names the person as its arranger.
pub(crate) fn arranged_track(number: usize) -> String {
    test_uuid(&format!("arranged track {number}"))
}

/// The release of [`credited_album`] `number`, which [`label`] `number`
/// published.
pub(crate) fn credited_release(number: usize) -> String {
    test_uuid(&format!("credited release {number}"))
}

/// The catalogs' id of label `number`, which published [`credited_release`]
/// `number`.
pub(crate) fn label(number: usize) -> String {
    (number + 1).to_string()
}

/// The name of [`label`] `number`.
pub(crate) fn label_name(number: usize) -> String {
    format!("Label {number}")
}

/// The MusicBrainz id of the named person.
pub(crate) const MUSICBRAINZ_PERSON: &str = "mb-person";

/// How many of the named person's albums have an audio file, so that SQLite
/// finds the files of a library to be of many releases, as a person's are.
const ALBUMS_WITH_FILES: usize = 10;

/// Work `number` of the named person. Works 1 to [`PARTS`] are the parts of
/// work 0.
pub(crate) fn credited_work(number: usize) -> String {
    test_uuid(&format!("credited work {number}"))
}

/// How many parts the first of the named person's works has.
pub(crate) const PARTS: usize = 5;

/// The other artist that a read of two names, a member of the named person's
/// band.
pub(crate) fn band_member() -> String {
    test_uuid("band member")
}

/// The folder to import that the reads name.
pub(crate) const FOLDER: &str = "Artist 000/Named Album";

/// The name of audio file `number` of that folder.
pub(crate) fn folder_file(number: usize) -> String {
    format!("{number:04}.flac")
}

impl GrownLibrary {
    /// A library of one person on one device, with what `holds` says.
    pub(crate) async fn holding(holds: Holds) -> Self {
        let (store, files) = bae_store::test_fixtures::temp_db_unsynced(bae_app_base::SCHEMA).await;
        let directory = files.path().to_path_buf();
        let library = Self::filled(store, files, holds).await;
        downloads_failed(&library.store).await;
        bae_import_tables::ImportTables::leave_credits_due_for_test(&directory).await;
        library
    }

    /// The library in `store`, which is new, filled with what `holds` says.
    /// Its files' originals go in `files`.
    pub(crate) async fn filled(store: Store, files: TestFolder, holds: Holds) -> Self {
        let records = test_records(&store);
        let albums = u64::try_from(holds.albums).unwrap();
        store.write(move |sql| bulk_library::insert_on(&sql, 0, albums)).await.unwrap();
        long_release::write_long_release(&store, &files, u32::try_from(holds.tracks).unwrap())
            .await;
        credited(holds.credits).write(&records).await;
        for number in 0..holds.credits.min(ALBUMS_WITH_FILES) {
            let release = credited_release(number);
            store_audio(&records, &files, &release, &credited_track(number), false).await;
        }
        band(&records).await;
        catalogued(&records, holds).await;
        lacked_pages(&records, holds).await;
        let mut others: Vec<String> = (0..albums).map(bulk_library::artist_id).collect();
        let long_release_people =
            records.get_people_for_album(long_release::MANY_CREDITS_ALBUM).await.unwrap();
        others.extend(long_release_people.into_iter().map(|credit| credit.artist.id));
        records.queue_people_for_test(&others).await;
        // One of them waits to be asked about again, as a source that did not
        // answer leaves a person.
        let unanswered = FetchedPerson { unanswered: true, ..FetchedPerson::default() };
        records
            .store_download_for_test(
                &bulk_library::artist_id(0),
                PersonRecords::default(),
                unanswered,
            )
            .await;

        let tracks: Vec<String> = (0..albums).map(bulk_library::track_id).collect();
        let profiles = bae_members::Profiles::new(store.clone(), coven::FileBudget::for_test());
        let playlist = uuid::Uuid::parse_str(&test_uuid("playlist")).unwrap();
        let entries = ids("entry", tracks.len());
        profiles
            .create_playlist(
                playlist,
                "Playlist Name",
                Sharing::Household,
                entries.clone(),
                tracks.clone().into(),
            )
            .await
            .unwrap();
        // One write for each track, as each write of a play waits to be sent on
        // its own.
        for (number, track) in tracks.iter().enumerate() {
            let started = bulk_library::created_at(number as u64);
            let mut play = profiles
                .begin_play(
                    ids(&format!("play {number}"), 1)[0],
                    track,
                    None,
                    started,
                    started.date(),
                )
                .await
                .unwrap()
                .expect("a new member's plays are kept");
            play.set_played(std::time::Duration::from_secs(300));
            profiles.record_rated_play_for_test(&play, Stars::Four).await.unwrap();
        }
        let member = profiles.history().await.unwrap()[0].member.to_string();

        let queue = PlaybackQueueTables::new(store.clone());
        queue
            .fill(ContextFill::Tracks {
                tracks: tracks.clone().into(),
                start: TracksStart::Index(tracks.len() / 2),
            })
            .await
            .unwrap();
        queue.add_manual(tracks, ManualPlace::End).await.unwrap();

        pictures_and_queues(&store, &records, holds).await;
        let folders = folders(&store, holds).await;
        let release_tracks =
            records.get_track_ids_for_release(long_release::MANY_CREDITS_RELEASE).await.unwrap();
        let minted = extras::write(&store, &records, &files, holds, &release_tracks).await;
        playing::play(&store, &bulk_library::track_id(albums / 2)).await;
        let release_file = test_uuid(&format!("{}-0.flac", release_tracks[0]));
        Self {
            store,
            holds,
            playlist: playlist.to_string(),
            entries,
            member,
            folders,
            release_tracks,
            release_file,
            minted,
            shares: None,
            _files: files,
        }
    }
}

impl GrownLibrary {
    /// Play the library's tracks from the one at `start`, with Up Next empty.
    pub(crate) async fn play_alone(&self, start: usize) {
        let queue = PlaybackQueueTables::new(self.store.clone());
        let tracks = self.tracks().into();
        queue.clear_manual().await.unwrap();
        queue.fill(ContextFill::Tracks { tracks, start: TracksStart::Index(start) }).await.unwrap();
    }

    /// The track of each of the library's other people's albums, in their order.
    pub(crate) fn tracks(&self) -> Vec<String> {
        (0..self.holds.albums as u64).map(bulk_library::track_id).collect()
    }
}

/// `count` ids, the same in each run.
pub(crate) fn ids(kind: &str, count: usize) -> Vec<uuid::Uuid> {
    (0..count)
        .map(|number| uuid::Uuid::parse_str(&test_uuid(&format!("{kind} {number}"))).unwrap())
        .collect()
}

/// The named person, credited on `count` albums, as the arranger of a track of
/// each one, and as the composer of as many works, each performed on the
/// album's other track.
fn credited(count: usize) -> RecordsFixture {
    let arranger = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Arranger));
    let mut fixture = RecordsFixture::new()
        .artist(&person(), "Person Name")
        .artist(&band_member(), "Member Name");
    for number in 0..count {
        let (album, work) = (credited_album(number), credited_work(number));
        let release = credited_release(number);
        let (track, arranged) = (credited_track(number), arranged_track(number));
        let role = test_uuid(&format!("credited role {number}"));
        fixture = fixture
            .album(&album, &format!("Credited Album {number}"), Some(1990), &[&person()])
            .release(&album, &release)
            .tracks(
                &release,
                &[
                    (&track, &format!("Credited Track {number}")),
                    (&arranged, &format!("Arranged Track {number}")),
                ],
            )
            .work(&work, &format!("Credited Work {number}"))
            .composer(&work, &person())
            .performs(&track, &work)
            .track_role(&role, &arranged, &person(), arranger.clone())
            .edit(|rows| {
                let id = label(number);
                let named = labels::label(Some(&label_name(number)), None);
                rows.releases.last_mut().unwrap().pressing.typed.labels =
                    vec![labels::with_ids(named, Some(&id), Some(&id))];
            });
    }
    for part in 1..=PARTS {
        fixture = fixture.part(&credited_work(0), &credited_work(part));
    }
    fixture
}

/// The named person as a band with a member, and as a member of a band, with
/// the text and the other name that a catalog gave.
async fn band(records: &bae_records::Records) {
    for (person, id) in [(person(), DISCOGS_PERSON), (band_member(), DISCOGS_MEMBER)] {
        records.link_person_catalog_record(&person, LookupCatalog::Discogs, id).await.unwrap();
    }
    records
        .link_person_catalog_record(&person(), LookupCatalog::MusicBrainz, MUSICBRAINZ_PERSON)
        .await
        .unwrap();
    let member = |id: &str, name: &str| CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: id.to_string(),
        name: name.to_string(),
        instruments: Vec::new(),
    };
    let memberships = FilledMemberships {
        members: Some(vec![member("2", "Member Name")]),
        bands: Some(vec![member("3", "Band Name")]),
    };
    let fill = PersonFill {
        memberships,
        texts: extras::texts(),
        other_names: vec![OTHER_NAME.to_string()],
        ..PersonFill::default()
    };
    records.fill_person_for_test(&person(), fill).await;
}

/// The catalog's id of the album that the library lacks and keeps the page of.
pub(crate) const LACKED_ALBUM: &str = "0c4a9f9c-3333-4222-8333-944455556666";

/// MusicBrainz's id of the work that the library lacks and keeps the page of.
pub(crate) const LACKED_WORK: &str = "0c4a9f9c-4444-4222-8333-944455556666";

/// The pages that bae keeps of [`LACKED_ALBUM`], with as many tracks as `holds` says, and of
/// [`LACKED_WORK`], with as many parts.
async fn lacked_pages(records: &bae_records::Records, holds: Holds) {
    let release = "0c4a9f9c-8888-4222-8333-944455556666";
    let release = lacked_sources::release_of(LACKED_ALBUM, release, holds.tracks).await;
    records.save_lacked_album(LACKED_ALBUM, release).await.unwrap();
    let work = lacked_sources::work_of(LACKED_WORK, holds.tracks);
    records.save_lacked_work(LACKED_WORK, work).await.unwrap();
}

/// The release group of an album that the catalogs list for the named person
/// and that the library holds as another artist's.
const HELD_GROUP: &str = "11111111-0000-4000-8000-000000000001";

/// The address of a cover of an album the library lacks, which it keeps.
pub(crate) const CATALOG_COVER: &str = "https://example.com/cover.jpg";

/// The Discogs id of the named person, and of the member of their band.
pub(crate) const DISCOGS_PERSON: &str = "1";
pub(crate) const DISCOGS_MEMBER: &str = "2";

/// What the catalogs list for the named person: the albums of
/// [`Holds::listed`] from both catalogs, each as one they made and one they
/// arranged, a third of Discogs' as one they produced too, and a tenth held by
/// the library; three works for each album the library credits to them, a third of
/// the works the library's; a list of roles that has one role still to resolve;
/// the lists of the band's member, held back; and a cover.
async fn catalogued(records: &bae_records::Records, holds: Holds) {
    let count = holds.credits;
    // The library holds a tenth of the listed albums, half of them as albums
    // that credit the person, as arranger too, so no section lists those among
    // what the catalogs add, and the rest as other people's.
    let own = holds.listed / 20;
    let others = holds.listed / 10 - own;
    assert!(
        own <= holds.credits && others <= holds.albums,
        "the library has a release for each album it holds"
    );
    let releases = (0..others)
        .map(|number| bulk_library::release_id(number as u64))
        .chain((0..own).map(credited_release));
    for (number, release) in releases.enumerate() {
        let held = ReleaseRecord::album(
            &MetadataRef::new(Catalog::MusicBrainz, catalogued_group(number))
                .expect("a MusicBrainz id"),
        );
        records.insert_release_records(&release, &[held]).await.unwrap();
    }
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzAlbums,
            MUSICBRAINZ_PERSON,
            holds.musicbrainz_listed().map(catalogued_album).collect(),
        )
        .await
        .unwrap();
    let discogs = holds.discogs_listed().map(|number| {
        let linked = holds.musicbrainz_listed().contains(&number);
        discogs_album(number, linked)
    });
    records
        .save_artist_list_for_test(ArtistList::Discogs, DISCOGS_PERSON, discogs.collect())
        .await
        .unwrap();
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzWorks,
            MUSICBRAINZ_PERSON,
            (0..count * 3).map(|number| catalogued_work(number, count)).collect(),
        )
        .await
        .unwrap();
    records.queue_artist_lists_for_test(&person()).await.unwrap();
    let waiting = UnresolvedRole {
        kind: RoleTargetKind::Release,
        id: "release".to_string(),
        role: CreditRole::Kind(CreditRoleKind::Arranger),
    };
    let read = ListRead {
        items: Vec::new(),
        unresolved: vec![waiting],
        next: ListNext::Done,
        ..ListRead::default()
    };
    records
        .store_list_read_for_test(ArtistList::MusicBrainzRoles, MUSICBRAINZ_PERSON, read)
        .await
        .unwrap();
    records.queue_artist_lists_for_test(&band_member()).await.unwrap();
    records
        .hold_artist_list_for_test(ArtistList::Discogs, DISCOGS_MEMBER, Some(i64::MAX), false)
        .await
        .unwrap();
    records.keep_catalog_cover_for_test(CATALOG_COVER, b"a cover".to_vec()).await.unwrap();
}

/// Album `number` of the named person as MusicBrainz lists it, with an
/// arranger's role on it.
fn catalogued_album(number: usize) -> ListedItem {
    ListedItem::Album(album_listed(
        AlbumPage::ReleaseGroup(catalogued_group(number)),
        number,
        vec![AlbumSection::Albums, AlbumSection::Role(CreditRole::Kind(CreditRoleKind::Arranger))],
    ))
}

/// [`catalogued_album`] `number` as Discogs lists it, linked to its release
/// group, as an album the person made.
pub(crate) fn catalogued_master(number: usize) -> ListedItem {
    discogs_listed(number, Some(catalogued_group(number)), vec![AlbumSection::Albums])
}

/// Album `number` as Discogs lists it for the named person, `linked` to the
/// release group that MusicBrainz lists it as.
fn discogs_album(number: usize, linked: bool) -> ListedItem {
    let mut sections =
        vec![AlbumSection::Albums, AlbumSection::Role(CreditRole::Kind(CreditRoleKind::Arranger))];
    if number.is_multiple_of(3) {
        sections.push(AlbumSection::Role(CreditRole::Kind(CreditRoleKind::Producer)));
    }
    discogs_listed(number, linked.then(|| catalogued_group(number)), sections)
}

fn discogs_listed(
    number: usize,
    release_group: Option<String>,
    sections: Vec<AlbumSection>,
) -> ListedItem {
    let page = AlbumPage::Discogs { page: DiscogsPage::Master(number.to_string()), release_group };
    ListedItem::Album(album_listed(page, number, sections))
}

pub(crate) fn catalogued_group(number: usize) -> String {
    match number {
        0 => HELD_GROUP.to_string(),
        _ => format!("release-group {number}"),
    }
}

fn album_listed(page: AlbumPage, number: usize, sections: Vec<AlbumSection>) -> ListedAlbum {
    ListedAlbum {
        page,
        title: format!("Catalogued Album {number}"),
        year: Some(1990),
        credit: Some("Person Name".to_string()),
        cover_url: Some(CATALOG_COVER.to_string()),
        sections,
    }
}

/// Work `number` as MusicBrainz lists it, one of the library's `held` first.
fn catalogued_work(number: usize, held: usize) -> ListedItem {
    let id = if number < held {
        format!("mb-work-{}", credited_work(number))
    } else {
        format!("catalogued work {number}")
    };
    ListedItem::Work(ListedWork {
        id,
        title: format!("Catalogued Work {number}"),
        credit: Some("Person Name".to_string()),
        part_of: None,
    })
}

/// A cover and the named person's picture, each tenth of the library's releases
/// waiting to be exported, and every other one asked to download: that many
/// fill a window of the Storage Manager's list, which begins with them, in the
/// smaller of the libraries that grow too.
async fn pictures_and_queues(store: &Store, records: &bae_records::Records, holds: Holds) {
    write_cover(records, long_release::MANY_CREDITS_RELEASE, "a cover").await;
    write_person_image(records, &person(), "a picture").await;
    let each = |step: usize| -> Vec<String> {
        (0..holds.albums as u64).step_by(step).map(bulk_library::release_id).collect()
    };
    let (pinned, file) = (each(2), audio_file(store).await);
    store.call(move |sql| bae_transfers::queue_pins_of_file_on(sql, &pinned, file)).await.unwrap();
    let outputs = bae_transfers::output_queue::Outputs::new(store.clone());
    for release in each(10) {
        outputs.enqueue(crate::saves::transfers::exported(release)).await.unwrap();
    }
}

/// Wait until each download of the library on one device has failed: that
/// library has no storage to download from.
async fn downloads_failed(store: &Store) {
    let mut downloads = bae_transfers::download_rows::subscribe_downloads(store);
    let failed = async {
        loop {
            let shown = downloads.next_inline().await.expect("the store is open").unwrap();
            if shown.iter().all(|one| matches!(one.step, DownloadStep::Failed { .. })) {
                return;
            }
        }
    };
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, failed)
        .await
        .expect("each download fails");
}

/// The audio file of the first of the named person's albums.
pub(crate) async fn audio_file(store: &Store) -> coven::FileId {
    test_records(store).get_files_for_release(&credited_release(0)).await.unwrap()[0].file
}
