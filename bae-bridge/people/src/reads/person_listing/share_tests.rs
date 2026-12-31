//! How much of a person's lists a page says is fetched while it says that bae
//! is fetching them.

use super::*;
use crate::types::{BridgeAlbumLayout, BridgeListsNotice};
use bae_catalogs::artist_lists::{
    ArtistList, ListEntries, ListNext, ListRead, RoleTargetKind, UnresolvedRole,
};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, test_records};
use bae_records::Records;
use bae_types::credit_role::{CreditRole, CreditRoleKind};
use std::sync::Arc;
use std::time::Duration;

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
const MUSICBRAINZ_ARTIST: &str = "7c000000-0000-4000-8000-000000000007";
const DISCOGS_ARTIST: &str = "4242";
const CREDITED: &str = "0a1b2c3d-0002-4000-8000-000000000002";
const RETURNED: &str = "0a1b2c3d-0003-4000-8000-000000000003";
const OTHER_ARTIST: &str = "7c000000-0000-4000-8000-000000000008";
const ALBUM: &str = "0a1b2c3d-0004-4000-8000-000000000004";
const RELEASE: &str = "0a1b2c3d-0005-4000-8000-000000000005";

/// Longer than a saved list is taken as the catalog's.
const LATER: Duration = Duration::from_secs(31 * 24 * 60 * 60);

/// A person who links a MusicBrainz and a Discogs artist, whose lists are
/// queued as their page's opening queues them, on a clock the test moves.
struct Page {
    db: Store,
    records: Records,
    clock: Arc<coven::FixedClock>,
    _folder: bae_util::test_files::TestFolder,
}

impl Page {
    async fn open() -> Self {
        let folder = bae_util::test_files::TestFolder::new();
        let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
        let sources = bae_store::TestSources::on(&(clock.clone() as coven::ClockRef));
        let (_installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
            bae_app_base::SCHEMA,
            folder.path(),
            &sources,
            |builder| builder,
        )
        .await;
        let db = sources.store(handle);
        let records = test_records(&db);
        RecordsFixture::new()
            .artist(PERSON, "Person Name")
            .catalog_ids(PERSON, Some(DISCOGS_ARTIST), Some(MUSICBRAINZ_ARTIST))
            .write(&records)
            .await;
        let page = Self { db, records, clock, _folder: folder };
        page.queue().await;
        page
    }

    async fn queue(&self) {
        self.records.queue_artist_lists_for_test(PERSON).await.unwrap();
    }

    async fn notice(&self) -> Option<BridgeListsNotice> {
        self.notice_of(PERSON).await
    }

    async fn notice_of(&self, person: &str) -> Option<BridgeListsNotice> {
        subscribe_person_listing(&self.db, person, BridgeAlbumLayout::Rows)
            .next_inline()
            .await
            .expect("the query stays open")
            .unwrap()
            .notice
    }

    /// The share the page shows, which says that bae is fetching.
    async fn share(&self) -> Option<f64> {
        match self.notice().await {
            Some(BridgeListsNotice::Fetching { share }) => share,
            other => panic!("the page is not fetching: {other:?}"),
        }
    }

    /// A call of `list` answered that it has `total` entries, `fetched` of them
    /// by now, and reads on from `next`.
    async fn answer(&self, list: ArtistList, total: u32, fetched: u32, next: ListNext) {
        let entries = ListEntries { total, fetched };
        self.store(list, ListRead { next, entries, ..ListRead::default() }).await;
    }

    async fn store(&self, list: ArtistList, read: ListRead) {
        self.records.store_list_read_for_test(list, key(list), read).await.unwrap();
    }

    /// The first call of the roles list left `releases` releases to resolve.
    async fn answer_roles(&self, releases: u32) {
        let unresolved = (0..releases)
            .map(|number| UnresolvedRole {
                kind: RoleTargetKind::Release,
                id: format!("release-{number}"),
                role: CreditRole::Kind(CreditRoleKind::Producer),
            })
            .collect();
        let entries = ListEntries { total: releases, fetched: 0 };
        let read = ListRead { unresolved, entries, ..ListRead::default() };
        self.store(ArtistList::MusicBrainzRoles, read).await;
    }

    async fn resolve_one_role(&self) {
        let list = ArtistList::MusicBrainzRoles;
        self.records.resolve_roles_for_test(list, key(list), 1, Vec::new()).await.unwrap();
    }

    /// A call of `list` answered that the mirror has no such artist.
    async fn lack(&self, list: ArtistList) {
        self.records.lack_artist_list_for_test(list, key(list)).await.unwrap();
    }

    /// A call of `list` failed: with `needs_key`, for want of a key.
    async fn fail(&self, list: ArtistList, needs_key: bool) {
        self.records.hold_artist_list_for_test(list, key(list), None, needs_key).await.unwrap();
    }
}

fn key(list: ArtistList) -> &'static str {
    match list {
        ArtistList::Discogs => DISCOGS_ARTIST,
        _ => MUSICBRAINZ_ARTIST,
    }
}

fn of(fetched: u32, total: u32) -> Option<f64> {
    Some(f64::from(fetched) / f64::from(total))
}

#[tokio::test]
async fn the_share_waits_for_each_list_and_does_not_fall_as_one_finishes() {
    let page = Page::open().await;
    assert_eq!(page.share().await, None);

    page.answer(ArtistList::MusicBrainzAlbums, 10, 5, ListNext::From(5)).await;
    page.answer(ArtistList::MusicBrainzWorks, 4, 4, ListNext::Done).await;
    page.answer(ArtistList::Discogs, 6, 3, ListNext::From(2)).await;
    assert_eq!(page.share().await, None);
    page.answer_roles(2).await;
    assert_eq!(page.share().await, of(12, 22));

    page.resolve_one_role().await;
    assert_eq!(page.share().await, of(13, 22));
    page.answer(ArtistList::MusicBrainzAlbums, 10, 10, ListNext::Done).await;
    assert_eq!(page.share().await, of(18, 22));

    // A list that starts over has not answered.
    page.answer(ArtistList::Discogs, 0, 0, ListNext::Start).await;
    assert_eq!(page.share().await, None);
    page.answer(ArtistList::Discogs, 6, 3, ListNext::From(2)).await;
    assert_eq!(page.share().await, of(18, 22));

    // A later page that answers another count replaces the list's total.
    page.answer(ArtistList::Discogs, 8, 8, ListNext::Done).await;
    assert_eq!(page.share().await, of(23, 24));
    page.resolve_one_role().await;
    assert_eq!(page.notice().await, None);
}

#[tokio::test]
async fn a_list_held_for_a_key_is_left_out() {
    let page = Page::open().await;
    page.fail(ArtistList::Discogs, true).await;
    page.answer(ArtistList::MusicBrainzWorks, 3, 1, ListNext::From(1)).await;
    page.answer_roles(0).await;
    assert_eq!(page.share().await, None);
    page.answer(ArtistList::MusicBrainzAlbums, 4, 2, ListNext::From(2)).await;
    assert_eq!(page.share().await, of(3, 7));
}

#[tokio::test]
async fn a_saved_list_held_for_a_key_is_left_out() {
    let page = Page::open().await;
    page.answer(ArtistList::Discogs, 6, 6, ListNext::Done).await;
    page.clock.advance(LATER);
    page.queue().await;
    assert_eq!(page.share().await, None);
    page.fail(ArtistList::Discogs, true).await;
    page.answer(ArtistList::MusicBrainzWorks, 3, 1, ListNext::From(1)).await;
    page.answer_roles(0).await;
    page.answer(ArtistList::MusicBrainzAlbums, 4, 2, ListNext::From(2)).await;
    assert_eq!(page.share().await, of(3, 7));
}

#[tokio::test]
async fn a_saved_list_whose_new_read_fails_first_is_left_out_until_it_answers() {
    let page = Page::open().await;
    page.answer(ArtistList::MusicBrainzAlbums, 4, 4, ListNext::Done).await;
    page.clock.advance(LATER);
    page.queue().await;
    page.answer(ArtistList::MusicBrainzWorks, 3, 1, ListNext::From(1)).await;
    page.answer_roles(0).await;
    page.answer(ArtistList::Discogs, 6, 3, ListNext::From(2)).await;
    assert_eq!(page.share().await, None);

    page.fail(ArtistList::MusicBrainzAlbums, false).await;
    assert_eq!(page.share().await, of(4, 9));
    page.answer(ArtistList::MusicBrainzAlbums, 10, 5, ListNext::From(5)).await;
    assert_eq!(page.share().await, of(9, 19));
}

#[tokio::test]
async fn a_batch_ends_with_a_list_held_for_a_key_and_the_next_one_counts_afresh() {
    let page = Page::open().await;
    page.fail(ArtistList::Discogs, true).await;
    page.answer(ArtistList::MusicBrainzAlbums, 10, 10, ListNext::Done).await;
    page.answer(ArtistList::MusicBrainzWorks, 5, 5, ListNext::Done).await;
    page.answer_roles(0).await;
    assert_eq!(page.notice().await, None);

    page.clock.advance(LATER);
    page.queue().await;
    // The key is there now, and Discogs answers.
    page.answer(ArtistList::Discogs, 200, 100, ListNext::From(2)).await;
    assert_eq!(page.share().await, None);
    page.answer(ArtistList::MusicBrainzAlbums, 4, 2, ListNext::From(2)).await;
    page.answer(ArtistList::MusicBrainzWorks, 2, 1, ListNext::From(1)).await;
    page.answer_roles(0).await;
    assert_eq!(page.share().await, of(103, 206));
}

#[tokio::test]
async fn a_batch_that_ended_counts_for_nothing_in_the_next_one() {
    let page = Page::open().await;
    page.fail(ArtistList::Discogs, true).await;
    page.answer(ArtistList::MusicBrainzAlbums, 10, 10, ListNext::Done).await;
    page.answer(ArtistList::MusicBrainzWorks, 5, 5, ListNext::Done).await;
    page.answer_roles(0).await;

    // The saved lists are still fresh, so Discogs' alone is in the new batch.
    page.queue().await;
    page.answer(ArtistList::Discogs, 200, 100, ListNext::From(2)).await;
    assert_eq!(page.share().await, of(100, 200));
}

/// A person whose only release is deleted goes with it, and no person links
/// their records until one is written that links them again.
#[tokio::test]
async fn a_queued_list_keeps_its_counts_while_no_person_links_its_record() {
    let page = Page::open().await;
    RecordsFixture::new()
        .artist(CREDITED, "Credited Name")
        .catalog_ids(CREDITED, None, Some(OTHER_ARTIST))
        .album(ALBUM, "Album Title", None, &[CREDITED])
        .release(ALBUM, RELEASE)
        .write(&page.records)
        .await;
    page.records.queue_artist_lists_for_test(CREDITED).await.unwrap();
    for list in [ArtistList::MusicBrainzAlbums, ArtistList::MusicBrainzWorks] {
        let read = ListRead::default();
        page.records.store_list_read_for_test(list, OTHER_ARTIST, read).await.unwrap();
    }
    let list = ArtistList::MusicBrainzRoles;
    let unresolved = ["release-0", "release-1"]
        .map(|id| UnresolvedRole {
            kind: RoleTargetKind::Release,
            id: id.to_owned(),
            role: CreditRole::Kind(CreditRoleKind::Producer),
        })
        .to_vec();
    let entries = ListEntries { total: 2, fetched: 0 };
    let read = ListRead { unresolved, entries, ..ListRead::default() };
    page.records.store_list_read_for_test(list, OTHER_ARTIST, read).await.unwrap();

    delete_release(&page.records, RELEASE).await;
    // The write that queues a page's lists drops the counts of ended batches.
    page.queue().await;
    RecordsFixture::new()
        .artist(RETURNED, "Credited Name")
        .catalog_ids(RETURNED, None, Some(OTHER_ARTIST))
        .write(&page.records)
        .await;
    page.records.resolve_roles_for_test(list, OTHER_ARTIST, 1, Vec::new()).await.unwrap();

    let notice = page.notice_of(RETURNED).await;
    assert_eq!(notice, Some(BridgeListsNotice::Fetching { share: of(1, 2) }));
}

/// A list of an artist that the mirror doesn't have is left out of the share,
/// and the page says nothing of it, also when each list is held so.
#[tokio::test]
async fn a_list_of_an_artist_the_mirror_lacks_shows_no_notice() {
    let page = Page::open().await;
    page.answer(ArtistList::MusicBrainzAlbums, 4, 2, ListNext::From(2)).await;
    page.answer(ArtistList::MusicBrainzWorks, 2, 1, ListNext::From(1)).await;
    page.answer_roles(2).await;
    page.lack(ArtistList::Discogs).await;
    assert_eq!(page.share().await, of(3, 8));

    page.lack(ArtistList::MusicBrainzAlbums).await;
    page.lack(ArtistList::MusicBrainzWorks).await;
    page.lack(ArtistList::MusicBrainzRoles).await;
    assert_eq!(page.notice().await, None);
}
