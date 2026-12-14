//! A composer's page: its works under every work they are part of, then its
//! unlinked release and track credits, kept in order as the rows it reads
//! change.

use crate::*;
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, test_records};
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};

const COMPOSER: &str = "1c2f7a4e-0b1d-4c3e-8f5a-6b7c8d9e0a01";
const OTHER_COMPOSER: &str = "1c2f7a4e-0b1d-4c3e-8f5a-6b7c8d9e0a02";
/// Two works the composer isn't credited on, each heading parts it is.
const ALPHA_PARENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b01";
const BETA_PARENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b02";
/// A part of Beta Parent's.
const MOVEMENT_TWO: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b03";
/// A part of both parents'.
const MOVEMENT_ONE: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b04";
/// A credited work part of none that also heads a credited part.
const GAMMA_WORK: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b05";
const PART_OF_GAMMA: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b06";
/// A credited work part of none, with no parts.
const DELTA_SOLO: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b07";
/// A part of Alpha Parent's that the composer isn't credited on.
const UNCREDITED_PART: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b08";
const CREDIT_ON_FIRST: &str = "6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f01";
const CREDIT_ON_SECOND: &str = "6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f02";
const CREDIT_ON_TRACK_ZERO: &str = "6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f03";
const CREDIT_ON_TRACK_ONE: &str = "6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f04";

const RELEASE_FIRST: &str = "4f5a0d7b-3e4a-4f6b-9c8d-9e0f1a2b3d01";
const RELEASE_SECOND: &str = "4f5a0d7b-3e4a-4f6b-9c8d-9e0f1a2b3d02";
const ALBUM_FIRST: &str = "3e4f9c6a-2d3f-4e5a-8b7c-8d9e0f1a2c01";
const ALBUM_SECOND: &str = "3e4f9c6a-2d3f-4e5a-8b7c-8d9e0f1a2c02";
const TRACK_ZERO: &str = "5a6b1e8c-4f5b-4a7c-8d9e-0f1a2b3c4e01";
const TRACK_ONE: &str = "5a6b1e8c-4f5b-4a7c-8d9e-0f1a2b3c4e02";

/// A composer credited on parts of two works it isn't credited on, one part
/// of both, a work part of none heading a part of its own, and a lone work;
/// and holding release credits on two albums and track credits on two tracks
/// of the first, none linked by a work. Titles mix case, which the page's
/// order weighs after the letters.
async fn write_page(db: &Store) {
    let written_by = (Catalog::Discogs, CreditedAs::of(CreditRoleKind::Writer));
    let composer = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Composer));
    RecordsFixture::new()
        .artist(COMPOSER, "Composer Name")
        .artist(OTHER_COMPOSER, "Composer Name Other")
        .work(ALPHA_PARENT, "Alpha Parent")
        .work(BETA_PARENT, "beta Parent")
        .work_of_type(MOVEMENT_TWO, "Movement Two", "part")
        .work_of_type(MOVEMENT_ONE, "movement One", "part")
        .work(GAMMA_WORK, "Gamma Work")
        .work_of_type(PART_OF_GAMMA, "Part Of Gamma", "part")
        .work(DELTA_SOLO, "Delta Solo")
        .part(BETA_PARENT, MOVEMENT_ONE)
        .part(BETA_PARENT, MOVEMENT_TWO)
        .part(ALPHA_PARENT, MOVEMENT_ONE)
        .part(GAMMA_WORK, PART_OF_GAMMA)
        .composer(MOVEMENT_TWO, COMPOSER)
        .composer(MOVEMENT_ONE, COMPOSER)
        .composer(GAMMA_WORK, COMPOSER)
        .composer(PART_OF_GAMMA, COMPOSER)
        .composer(DELTA_SOLO, COMPOSER)
        .composer(DELTA_SOLO, OTHER_COMPOSER)
        .album(ALBUM_FIRST, "Album First", None, &[])
        .album(ALBUM_SECOND, "album Second", None, &[])
        .release(ALBUM_FIRST, RELEASE_FIRST)
        .release(ALBUM_SECOND, RELEASE_SECOND)
        .tracks(RELEASE_FIRST, &[(TRACK_ZERO, "Track Title Zero"), (TRACK_ONE, "Track Title One")])
        .release_role(CREDIT_ON_SECOND, RELEASE_SECOND, COMPOSER, written_by.clone())
        .release_role(CREDIT_ON_FIRST, RELEASE_FIRST, COMPOSER, written_by.clone())
        .track_role(CREDIT_ON_TRACK_ONE, TRACK_ONE, COMPOSER, composer.clone())
        .track_role(CREDIT_ON_TRACK_ZERO, TRACK_ZERO, COMPOSER, composer.clone())
        .write(&test_records(db))
        .await;
}

/// What a row of a page shows, as the tests read it: its part of the page (0
/// the works, 1 the release credits, 2 the track credits) and the work or
/// credit.
type Shown = (i64, &'static str);

/// The rows of `artist`'s page by what they show: the work's or the credit's
/// id, matched to the fixture's.
async fn page(db: &Store, artist: &str) -> Vec<Shown> {
    let ids = [
        ALPHA_PARENT,
        BETA_PARENT,
        MOVEMENT_TWO,
        MOVEMENT_ONE,
        GAMMA_WORK,
        PART_OF_GAMMA,
        DELTA_SOLO,
        CREDIT_ON_FIRST,
        CREDIT_ON_SECOND,
        CREDIT_ON_TRACK_ZERO,
        CREDIT_ON_TRACK_ONE,
    ];
    let named = |id: &str| *ids.iter().find(|known| **known == id).expect("a fixture id");
    crate::test_people::composer_page_items(db, artist)
        .await
        .into_iter()
        .map(|(section, item)| (section, named(&item)))
        .collect()
}

/// The page [`write_page`] makes for its composer.
fn whole_page() -> Vec<Shown> {
    vec![
        (0, ALPHA_PARENT),
        (0, MOVEMENT_ONE),
        (0, BETA_PARENT),
        (0, MOVEMENT_ONE),
        (0, MOVEMENT_TWO),
        (0, DELTA_SOLO),
        (0, GAMMA_WORK),
        (0, PART_OF_GAMMA),
        (1, CREDIT_ON_FIRST),
        (1, CREDIT_ON_SECOND),
        (2, CREDIT_ON_TRACK_ZERO),
        (2, CREDIT_ON_TRACK_ONE),
    ]
}

#[tokio::test]
async fn a_composer_page_lists_each_work_under_every_work_it_is_part_of_then_its_credits() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    write_page(&db).await;

    // Movement One is part of both parents and shows under each; Gamma Work,
    // credited and heading a credited part, shows once.
    assert_eq!(page(&db, COMPOSER).await, whole_page());
    assert_eq!(page(&db, OTHER_COMPOSER).await, vec![(0, DELTA_SOLO)]);
}

/// Deleting the release that alone performs the composer's parts takes the
/// works heading them off the page: one deleted with its part, and one that
/// another release keeps through a part the composer isn't credited on.
#[tokio::test]
async fn deleting_a_parts_last_release_takes_its_headings_off_the_page() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    RecordsFixture::new()
        .artist(COMPOSER, "Composer Name")
        .work(ALPHA_PARENT, "Alpha Parent")
        .work(MOVEMENT_ONE, "Movement One")
        .work(UNCREDITED_PART, "Uncredited Part")
        .part(ALPHA_PARENT, MOVEMENT_ONE)
        .part(ALPHA_PARENT, UNCREDITED_PART)
        .composer(MOVEMENT_ONE, COMPOSER)
        .work(BETA_PARENT, "Beta Parent")
        .work(MOVEMENT_TWO, "Movement Two")
        .part(BETA_PARENT, MOVEMENT_TWO)
        .composer(MOVEMENT_TWO, COMPOSER)
        .work(DELTA_SOLO, "Delta Solo")
        .composer(DELTA_SOLO, COMPOSER)
        .album(ALBUM_FIRST, "Album First", None, &[])
        .release(ALBUM_FIRST, RELEASE_FIRST)
        .tracks(RELEASE_FIRST, &[(TRACK_ZERO, "Track Title Zero")])
        .album(ALBUM_SECOND, "Album Second", None, &[])
        .release(ALBUM_SECOND, RELEASE_SECOND)
        .tracks(RELEASE_SECOND, &[(TRACK_ONE, "Track Title One")])
        .performs(TRACK_ZERO, MOVEMENT_ONE)
        .performs(TRACK_ZERO, MOVEMENT_TWO)
        .performs(TRACK_ONE, UNCREDITED_PART)
        .performs(TRACK_ONE, DELTA_SOLO)
        .write(&records)
        .await;

    delete_release(&records, RELEASE_FIRST).await;

    assert_eq!(
        crate::test_people::composer_page_items(&db, COMPOSER).await,
        [(0, DELTA_SOLO.to_string())]
    );
}

/// A range or a pick among a composer's credited tracks comes in the order its
/// page lists the credits, which is by track.
#[tokio::test]
async fn a_composers_credited_track_ranges_and_picks_follow_the_order_of_its_page() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    write_page(&db).await;
    let views = LibraryViews::new(db.clone());

    let both = vec![TRACK_ZERO.to_string(), TRACK_ONE.to_string()];
    let range = |artist: &str, anchor: &str, target: &str| {
        views.composer_credit_track_range(artist.into(), anchor.into(), target.into())
    };
    assert_eq!(range(COMPOSER, TRACK_ONE, TRACK_ZERO).await.unwrap(), both);
    assert_eq!(range(COMPOSER, TRACK_ZERO, TRACK_ONE).await.unwrap(), both);
    assert!(range(OTHER_COMPOSER, TRACK_ZERO, TRACK_ONE).await.unwrap().is_empty());
    assert_eq!(
        views
            .composer_credit_picked_tracks(
                COMPOSER.into(),
                vec![TRACK_ONE.into(), TRACK_ZERO.into()]
            )
            .await
            .unwrap(),
        both
    );
}

/// A heading work another device names otherwise moves its group, the rows
/// it heads with it; a retitled album moves its release's credits; credits a
/// work an edit comes to link leave the page.
#[test]
fn the_page_keeps_its_order_as_titles_and_credits_change() {
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        let db = devices.a();
        let records = test_records(db);
        devices.pause().await;
        write_page(db).await;
        RecordsFixture::new()
            .work(ALPHA_PARENT, "Zeta Parent")
            .write(&test_records(devices.b()))
            .await;
        devices.resume().await;
        devices
            .settle("the later title", async |_, db| {
                db.read_row(crate::search::WorkTitleParams { work: ALPHA_PARENT.into() })
                    .await
                    .unwrap()
                    .title
                    == "Zeta Parent"
            })
            .await;
        let mut expected = whole_page();
        let alpha = expected.drain(0..2).collect::<Vec<_>>();
        expected.splice(6..6, alpha);
        assert_eq!(page(db, COMPOSER).await, expected);

        records.rename_album_for_test(ALBUM_FIRST, "album Third").await.unwrap();
        assert_eq!(
            page(db, COMPOSER).await[8..],
            [
                (1, CREDIT_ON_SECOND),
                (1, CREDIT_ON_FIRST),
                (2, CREDIT_ON_TRACK_ZERO),
                (2, CREDIT_ON_TRACK_ONE),
            ]
        );

        // An edit applying a catalog that names the same credits and links
        // track one to the composer's lone work.
        let written_by = (Catalog::Discogs, CreditedAs::of(CreditRoleKind::Writer));
        let composer = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Composer));
        let links = RecordsFixture::new()
            .release_role(CREDIT_ON_FIRST, RELEASE_FIRST, COMPOSER, written_by.clone())
            .track_role(CREDIT_ON_TRACK_ONE, TRACK_ONE, COMPOSER, composer.clone())
            .track_role(CREDIT_ON_TRACK_ZERO, TRACK_ZERO, COMPOSER, composer.clone())
            .performs(TRACK_ONE, DELTA_SOLO)
            .rows();
        records.apply_release_links_for_test(RELEASE_FIRST, links).await.unwrap();
        assert_eq!(
            page(db, COMPOSER).await[8..],
            [(1, CREDIT_ON_SECOND), (2, CREDIT_ON_TRACK_ZERO)]
        );
    });
}
