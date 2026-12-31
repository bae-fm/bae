//! What the writes of a list store: a list read over again, the roles still to
//! resolve, and when a saved list is read again.

use super::*;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::artist_lists::{AlbumPage, AlbumSection, ListEntries, ListNext, ListedAlbum};
use bae_catalogs::catalog::LookupCatalog;
use bae_types::credit_role::CreditRoleKind;
use std::sync::Arc;

const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
const ARTIST: &str = "7c000000-0000-4000-8000-000000000007";

/// A library of one person who links a MusicBrainz artist, on a clock the test
/// moves.
async fn linked() -> (Records, Arc<coven::FixedClock>, bae_util::test_files::TestFolder) {
    let folder = bae_util::test_files::TestFolder::new();
    let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let sources = bae_store::TestSources::on(&(clock.clone() as coven::ClockRef));
    let (_installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        crate::test_fixtures::TEST_SCHEMA,
        folder.path(),
        &sources,
        |builder| builder,
    )
    .await;
    let records = crate::test_fixtures::test_records(&sources.store(handle));
    RecordsFixture::new().artist(PERSON, "Some Name").write(&records).await;
    records.link_person_catalog_record(PERSON, LookupCatalog::MusicBrainz, ARTIST).await.unwrap();
    (records, clock, folder)
}

fn album(number: u8) -> ListedItem {
    ListedItem::Album(ListedAlbum {
        page: AlbumPage::ReleaseGroup(format!("group-{number}")),
        title: format!("Title {number}"),
        year: Some(1990),
        credit: None,
        cover_url: None,
        sections: vec![AlbumSection::Albums],
    })
}

async fn queued(records: &Records) -> Vec<ArtistList> {
    let now = i64::MAX;
    let mut lists = Vec::new();
    let pages = [PERSON.to_string()];
    records.queue_artist_lists(PERSON, false).await.unwrap();
    while let Some((step, _)) = records.next_list_step(&pages, now).await.unwrap() {
        if lists.contains(&step.list) {
            break;
        }
        lists.push(step.list);
        records.hold_list(&step, None, ListFailure::Unreachable).await.unwrap();
    }
    lists
}

#[tokio::test]
async fn a_list_read_again_drops_what_the_catalog_no_longer_answers() {
    let (records, _clock, _folder) = linked().await;
    let list = ArtistList::MusicBrainzAlbums;
    records.save_artist_list_for_test(list, ARTIST, vec![album(1), album(2)]).await.unwrap();
    records.save_artist_list_for_test(list, ARTIST, vec![album(2), album(3)]).await.unwrap();
    assert_eq!(records.listed_titles_for_test(list).await, ["Title 2", "Title 3"]);
}

#[tokio::test]
async fn a_saved_list_is_read_again_once_it_is_old() {
    let (records, clock, _folder) = linked().await;
    records
        .save_artist_list_for_test(ArtistList::MusicBrainzAlbums, ARTIST, vec![album(1)])
        .await
        .unwrap();
    assert_eq!(
        queued(&records).await,
        [ArtistList::MusicBrainzWorks, ArtistList::MusicBrainzRoles]
    );

    clock.advance(FRESH_FOR + Duration::from_secs(60));
    records.queue_artist_lists(PERSON, true).await.unwrap();
    let (step, _) =
        records.next_list_step(&[PERSON.to_string()], i64::MAX).await.unwrap().expect("a list");
    assert_eq!(step.list, ArtistList::MusicBrainzAlbums);
}

#[tokio::test]
async fn a_list_of_roles_is_saved_once_each_role_is_resolved() {
    let (records, _clock, _folder) = linked().await;
    records.queue_artist_lists(PERSON, false).await.unwrap();
    let step = ListStep {
        list: ArtistList::MusicBrainzRoles,
        artist_key: ARTIST.to_string(),
        progress: ListProgress::Unread,
    };
    let producer = CreditRole::Kind(CreditRoleKind::Producer);
    let unresolved = ["r1", "r2"]
        .map(|id| UnresolvedRole {
            kind: RoleTargetKind::Release,
            id: id.to_string(),
            role: producer.clone(),
        })
        .to_vec();
    records
        .store_list_read(
            &step,
            CatalogServer::Official,
            ListRead {
                items: Vec::new(),
                unresolved,
                next: ListNext::Done,
                entries: ListEntries { total: 2, fetched: 0 },
            },
        )
        .await
        .unwrap();

    let first = records.unresolved_roles(&step, 1).await.unwrap().expect("a role to resolve");
    assert_eq!(first.targets.keys().collect::<Vec<_>>(), ["r1"]);
    records.store_resolved_roles(&step, first, vec![album(1)]).await.unwrap();
    let second = records.unresolved_roles(&step, 1).await.unwrap().expect("a role to resolve");
    records.store_resolved_roles(&step, second, Vec::new()).await.unwrap();

    assert_eq!(records.unresolved_roles(&step, 1).await.unwrap(), None);
    assert!(!queued(&records).await.contains(&ArtistList::MusicBrainzRoles));
}

#[tokio::test]
async fn each_list_gets_its_first_call_before_one_is_read_on() {
    let (records, _clock, _folder) = linked().await;
    records.queue_artist_lists(PERSON, false).await.unwrap();
    let page = [PERSON.to_string()];
    for list in
        [ArtistList::MusicBrainzAlbums, ArtistList::MusicBrainzWorks, ArtistList::MusicBrainzRoles]
    {
        // With no page open, too, the next list is one that no call has read.
        let (closed, _) = records.next_list_step(&[], i64::MAX).await.unwrap().expect("a list");
        assert_eq!(closed.progress, ListProgress::Unread);
        let (step, _) = records.next_list_step(&page, i64::MAX).await.unwrap().expect("a list");
        assert_eq!(step.list, list);
        let read = ListRead { next: ListNext::From(1), ..ListRead::default() };
        records.store_list_read(&step, CatalogServer::Official, read).await.unwrap();
    }
    let (step, _) = records.next_list_step(&page, i64::MAX).await.unwrap().expect("a list");
    let read_to = ListProgress::ReadTo { from: 1, server: CatalogServer::Official };
    assert_eq!((step.list, step.progress), (ArtistList::MusicBrainzAlbums, read_to));
}
