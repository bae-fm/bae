//! These tests check the layout that each write storing a verdict, or
//! changing its text, stores with the verdict's rows.

use crate::tables::import_state::tests::*;
use crate::tables::tests::*;
use crate::tables::watched_path::host_root;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::MetadataResult;
use bae_identify::signals::{TextLine, TextOrigin};
use bae_identify::{Findings, TerminalVerdict};
use bae_store::test_fixtures::empty_db;
use bae_store::Store;

/// A release of its own album, whose label prints catalog number `catalog`.
fn release(release_id: &str, catalog: &str) -> MetadataResult {
    MetadataResult {
        release_id: release_id.to_string(),
        source_group_id: Some(format!("group-{release_id}")),
        labels: vec![bae_types::pressing::ReleaseLabel::of(Some("Label"), Some(catalog))],
        ..sample_match()
    }
}

/// A found verdict offering `a` and `b` as two rows.
fn two_rows() -> TerminalVerdict {
    TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("a", "CAT-A"), release("b", "CAT-B")],
            pressings: vec![0, 1],
            named_notes: Vec::new(),
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    }
}

/// Folder text that prints `CAT-A`.
fn printing_cat_a() -> Vec<TextLine> {
    vec![TextLine { text: "Artist - Album [CAT-A]".to_string(), origin: TextOrigin::FolderName }]
}

/// Each release of `hash`'s verdict, in position order.
async fn verdict_matches(db: &Store, hash: &str) -> Vec<super::test_reads::VerdictMatchesRow> {
    let content_hash = hash.to_string();
    db.read(move |sql| {
        Ok(bae_store::statement_rows(
            &sql,
            &super::test_reads::VerdictMatchesParams { content_hash },
        )?)
    })
    .await
    .unwrap()
}

/// What each release of `hash`'s verdict agrees with the folder's text about,
/// as `release_id catalog-agreement`, in position order.
async fn catalog_agreements(db: &Store, hash: &str) -> Vec<String> {
    verdict_matches(db, hash)
        .await
        .into_iter()
        .map(|found| format!("{} {}", found.release_id, found.agrees_catalog))
        .collect()
}

/// Where each release of `hash`'s verdict is laid out, as `release_id card
/// record_order`, in position order.
async fn places(db: &Store, hash: &str) -> Vec<String> {
    verdict_matches(db, hash)
        .await
        .into_iter()
        .map(|found| {
            let card = found.card.expect("a verdict's release is on a card");
            let order = found.record_order.expect("a verdict's release has its place on its card");
            format!("{} {card} {order}", found.release_id)
        })
        .collect()
}

/// What `hash`'s rows list, as `listing pressing fact value`.
async fn row_statements(db: &Store, hash: &str) -> Vec<String> {
    let content_hash = hash.to_string();
    db.read(move |sql| {
        Ok(bae_store::statement_rows(
            &sql,
            &super::test_reads::VerdictRowStatementsParams { content_hash },
        )?
        .into_iter()
        .map(|row| row.line)
        .collect())
    })
    .await
    .unwrap()
}

/// Store `verdict` with `pool` as the folder's text, for a scanned candidate.
async fn stored_with_text(verdict: &TerminalVerdict, pool: Vec<TextLine>) -> (Store, String) {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    // The library stays open as long as the test holds its handle.
    std::mem::forget(tmp);
    let hash = store_in(&db, 0, verdict, pool).await;
    (db, hash)
}

/// [`stored_with_text`] in a library that exists, for the `n`th scanned
/// candidate: its files differ in size from every other's, so the library
/// holds each apart.
async fn store_in(db: &Store, n: u64, verdict: &TerminalVerdict, pool: Vec<TextLine>) -> String {
    let candidate = track_files_candidate(&[("01 Track.flac", 123_456 + n)]);
    let hash = candidate.content_hash();
    let folder = host_root(&format!("/music/Album{n}"));
    store_candidate_state(db, &candidate, &folder).await;
    let mut row = new_candidate_row(&hash, &folder, verdict);
    row.signals.text_pool = pool;
    assert!(crate::tables::ImportTables::new(db.clone()).store_verdict(&row).await.unwrap());
    hash
}

/// The write that stores a verdict also stores where each release stands in
/// its row and card, which of its fields the text agrees with, and what each
/// card and row says.
#[tokio::test]
async fn a_stored_verdict_holds_its_layout() {
    let (db, hash) = stored_with_text(&two_rows(), printing_cat_a()).await;

    assert_eq!(catalog_agreements(&db, &hash).await, vec!["a 1", "b 0"]);
    assert_eq!(places(&db, &hash).await, vec!["a 0 0", "b 1 0"]);
    assert_eq!(
        row_statements(&db, &hash)
            .await
            .into_iter()
            .filter(|line| line.contains(" catalog_number "))
            .collect::<Vec<_>>(),
        vec!["offered 0 catalog_number CAT-A", "offered 1 catalog_number CAT-B"]
    );
}

/// Discounting the catalog number the text prints makes the write check the
/// rows again, and the row that matched it no longer agrees.
#[tokio::test]
async fn striking_a_number_out_reorders_the_stored_rows() {
    let (db, hash) = stored_with_text(&two_rows(), printing_cat_a()).await;
    assert_eq!(catalog_agreements(&db, &hash).await, vec!["a 1", "b 0"]);

    crate::tables::ImportTables::new(db.clone())
        .save_import_candidate_lookup_choices(
            &hash,
            &bae_identify::LookupChoices {
                discounted_catalogs: vec!["CAT-A".to_string()],
                ..bae_identify::LookupChoices::default()
            },
        )
        .await
        .unwrap();

    assert_eq!(catalog_agreements(&db, &hash).await, vec!["a 0", "b 0"]);
}

/// Storing new signals for a candidate that has a verdict checks the
/// verdict's rows again against the new text.
#[tokio::test]
async fn new_signals_judge_the_verdict_rows_again() {
    let (db, hash) = stored_with_text(&two_rows(), Vec::new()).await;
    assert_eq!(catalog_agreements(&db, &hash).await, vec!["a 0", "b 0"]);

    let mut row = new_candidate_row(&hash, &host_root("/music/Album"), &two_rows());
    row.signals.text_pool = vec![TextLine {
        text: "Artist - Album [CAT-B]".to_string(),
        origin: TextOrigin::FolderName,
    }];
    assert!(crate::tables::ImportTables::new(db.clone()).store_verdict(&row).await.unwrap());

    assert_eq!(catalog_agreements(&db, &hash).await, vec!["a 0", "b 1"]);
}

/// Storing a verdict puts two records of one pressing in one row, the lead
/// first.
#[tokio::test]
async fn two_records_of_one_pressing_lay_out_as_one_row() {
    let mut discogs = release("d", "CAT-A");
    discogs.source = LookupCatalog::Discogs;
    discogs.source_group_id = None;
    let verdict = TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("a", "CAT-A"), discogs],
            pressings: vec![0, 0],
            named_notes: Vec::new(),
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    };
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;

    assert_eq!(places(&db, &hash).await, vec!["a 0 0", "d 0 1"]);
}

/// Loads the verdict's cards from the stored rows, the way the pane reads
/// them.
async fn stored_cards(db: &Store, hash: &str) -> bae_identify::VerdictCards {
    crate::tables::ImportTables::new(db.clone()).load_verdict_cards_for_test(hash).await.unwrap()
}

/// The statement returns the cards the verdict's write laid out: the card
/// whose offered row the text agrees with first, then the other offered
/// card, then the card holding only the row the agreement check set aside,
/// with that row's count and each row's badges.
#[tokio::test]
async fn verdict_cards_statement_reads_the_stored_cards() {
    let verdict = TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("b", "CAT-B"), release("a", "CAT-A")],
            pressings: vec![0, 1],
            named_notes: Vec::new(),
            narrowed_out: bae_identify::NarrowedOut {
                matches: vec![release("c", "CAT-C")],
                pressings: vec![0],
            },
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    };
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;

    let read = stored_cards(&db, &hash).await;

    let ids: Vec<&str> = read.cards.groups.iter().map(|group| group.id.as_str()).collect();
    assert_eq!(ids, ["group-a", "group-b", "group-c"]);
    let rows = |group: &bae_identify::release_group::ReleaseGroup| {
        (
            group.pressings().map(|row| row.lead().release_id.clone()).collect::<Vec<_>>(),
            group.narrowed_out().map(|row| row.lead().release_id.clone()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        read.cards.groups.iter().map(rows).collect::<Vec<_>>(),
        [
            (vec!["a".to_string()], Vec::new()),
            (vec!["b".to_string()], Vec::new()),
            (Vec::new(), vec!["c".to_string()]),
        ]
    );
    assert_eq!(read.narrowed_out_count, 1);
    let catalog_agrees = |release: &str| {
        read.cards
            .agreements
            .iter()
            .find(|(id, _)| id == release)
            .map(|(_, row)| row.fields.catalog)
    };
    assert_eq!(["a", "b", "c"].map(catalog_agrees), [Some(true), Some(false), Some(false)]);
}

/// The cards read of a key returns the cards of the verdict stored for its
/// files, one row for each pressing row, grouped into the cards the verdict's
/// layout stored.
#[tokio::test]
async fn the_cards_read_of_a_key_returns_the_stored_verdicts_cards() {
    let verdict = TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("b", "CAT-B"), release("a", "CAT-A")],
            pressings: vec![0, 1],
            named_notes: Vec::new(),
            narrowed_out: bae_identify::NarrowedOut {
                matches: vec![release("c", "CAT-C")],
                pressings: vec![0],
            },
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    };
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;
    let key = crate::CandidateKey::folder(&host_root("/music/Album0"));
    let tables = crate::tables::ImportTables::new(db.clone());
    let mut query = tables.subscribe_candidate_cards(&key);

    let read = query.next_inline().await.unwrap().unwrap();

    let stored = stored_cards(&db, &hash).await;
    assert_eq!(read, stored.cards);
    assert!(!read.groups.is_empty());
    let mut runtime = tables.subscribe_candidate_runtime(&key);
    let view = runtime.next_inline().await.unwrap().unwrap();
    assert!(view.has_cards, "the runtime read says the key has cards");
}

/// A found verdict offering each of `matches` as its own row.
fn each_its_own_row(matches: Vec<MetadataResult>) -> TerminalVerdict {
    let pressings = (0..matches.len() as u32).collect();
    found(matches, pressings, None, 11)
}

/// A release of the album `album`, which `source` files under that album.
fn of_album(
    source: LookupCatalog,
    release_id: &str,
    album: Option<&str>,
    catalog: &str,
) -> MetadataResult {
    MetadataResult {
        source,
        source_group_id: album.map(str::to_string),
        ..release(release_id, catalog)
    }
}

/// What the statement answers as the album `verdict`'s offered rows share.
async fn shared_album_of(verdict: TerminalVerdict) -> Option<bae_identify::SharedAlbum> {
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;
    crate::tables::ImportTables::new(db.clone()).load_shared_album_for_test(&hash).await.unwrap()
}

/// Two offered rows on one album are several pressings of it: the statement
/// answers the album and each row's lead, the row the folder's text agrees
/// with first.
#[tokio::test]
async fn several_pressings_of_one_album_name_it_in_each_catalog() {
    let mb = |release_id: &str, catalog: &str| {
        of_album(LookupCatalog::MusicBrainz, release_id, Some("group-1"), catalog)
    };
    let shared = shared_album_of(each_its_own_row(vec![mb("b", "CAT-B"), mb("a", "CAT-A")]))
        .await
        .expect("two pressings of one album");
    assert_eq!(
        shared.link.albums(),
        [bae_catalogs::records::MetadataRef::new(
            bae_catalogs::catalog::Catalog::MusicBrainz,
            "group-1"
        )
        .unwrap()]
    );
    assert_eq!(
        shared.leads,
        vec![
            bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, "a"),
            bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, "b"),
        ],
        "the rows as the cards order them"
    );
}

#[tokio::test]
async fn one_pressing_offers_no_album_to_be_unsure_about() {
    let mb = of_album(LookupCatalog::MusicBrainz, "a", Some("group-1"), "CAT-A");
    assert_eq!(shared_album_of(each_its_own_row(vec![mb])).await, None);
}

#[tokio::test]
async fn pressings_of_two_albums_share_none() {
    let verdict = each_its_own_row(vec![
        of_album(LookupCatalog::MusicBrainz, "a", Some("group-1"), "CAT-A"),
        of_album(LookupCatalog::MusicBrainz, "b", Some("group-2"), "CAT-B"),
    ]);
    assert_eq!(shared_album_of(verdict).await, None);
}

#[tokio::test]
async fn pressings_no_catalog_files_under_an_album_share_none() {
    let verdict = each_its_own_row(vec![
        of_album(LookupCatalog::Discogs, "a", None, "CAT-A"),
        of_album(LookupCatalog::Discogs, "b", None, "CAT-B"),
    ]);
    assert_eq!(shared_album_of(verdict).await, None);
}

/// Within one card the statement reads the rows in the order the verdict's
/// write stored: by what the text agrees with.
#[tokio::test]
async fn verdict_cards_order_the_rows_of_one_card_by_agreement() {
    let one_album = |release_id: &str, catalog: &str| {
        of_album(LookupCatalog::MusicBrainz, release_id, Some("group-shared"), catalog)
    };
    let verdict = each_its_own_row(vec![one_album("b", "CAT-B"), one_album("a", "CAT-A")]);
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;

    let read = stored_cards(&db, &hash).await;

    assert_eq!(read.cards.groups.len(), 1, "both rows are of one album");
    let rows: Vec<&str> =
        read.cards.groups[0].pressings().map(|row| row.lead().release_id.as_str()).collect();
    assert_eq!(rows, ["a", "b"], "the row the text agrees with comes first");
}

/// A card that offers a row with more agreements comes before one that
/// offers fewer, whichever the run listed first.
#[tokio::test]
async fn verdict_cards_statement_ranks_cards_by_their_best_offered_row() {
    let verdict = two_rows_listing_the_unagreed_first();
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;

    let cards = stored_cards(&db, &hash).await;

    let ids: Vec<&str> = cards.cards.groups.iter().map(|group| group.id.as_str()).collect();
    assert_eq!(ids, vec!["group-a", "group-b"]);
}

fn two_rows_listing_the_unagreed_first() -> TerminalVerdict {
    TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("b", "CAT-B"), release("a", "CAT-A")],
            pressings: vec![0, 1],
            named_notes: Vec::new(),
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    }
}

/// The statement counts the rows that the agreement check set aside, across
/// every card.
#[tokio::test]
async fn verdict_cards_statement_counts_rows_set_aside() {
    let verdict = TerminalVerdict::Found {
        findings: Findings {
            matches: vec![release("a", "CAT-A")],
            pressings: vec![0],
            named_notes: Vec::new(),
            narrowed_out: bae_identify::NarrowedOut {
                matches: vec![release("c", "CAT-C"), release("d", "CAT-D")],
                pressings: vec![0, 1],
            },
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    };
    let (db, hash) = stored_with_text(&verdict, printing_cat_a()).await;

    let cards = stored_cards(&db, &hash).await;

    assert_eq!(cards.narrowed_out_count, 2);
    assert!(!cards.offers_shared_album, "one offered row is not several pressings");
}

/// A found verdict of `matches` (each its own row unless `pressings` says
/// otherwise), for a folder of `track_count` tracks.
fn found(
    matches: Vec<MetadataResult>,
    pressings: Vec<u32>,
    medium_conflict: Option<bae_identify::MediumConflict>,
    track_count: u32,
) -> TerminalVerdict {
    TerminalVerdict::Found {
        findings: Findings {
            matches,
            pressings,
            named_notes: Vec::new(),
            medium_conflict,
            ..sample_findings()
        },
        track_count,
        ledger: None,
    }
}

/// A release of one album whose tracklist is `source_tracks`.
fn listing(
    release_id: &str,
    source_tracks: Option<bae_catalogs::search::SourceTracks>,
) -> MetadataResult {
    MetadataResult { source_tracks, ..release(release_id, "CAT") }
}

/// The statement reads the decision the verdict's write stored: the release
/// of a fitting pressing as the pick, the failed check where a check is why
/// nothing is picked, no check where several pressings are, and no decision
/// for a verdict that is not found.
#[tokio::test]
async fn verdict_cards_statement_names_the_picked_release_and_the_failed_check() {
    use bae_catalogs::search::SourceTracks::{Listed, Nothing};
    // One library holds every verdict, each over its own candidate.
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    std::mem::forget(tmp);
    let picked = found(vec![listing("fits", Some(Listed { count: 11 }))], vec![0], None, 11);
    let hash = store_in(&db, 0, &picked, Vec::new()).await;
    let cards = stored_cards(&db, &hash).await;
    assert_eq!(cards.decision, Some(bae_identify::FoundDecision::Picks("fits".to_string())));

    let unchecked = found(vec![listing("a", Some(Nothing))], vec![0], None, 11);
    let hash = store_in(&db, 1, &unchecked, Vec::new()).await;
    let cards = stored_cards(&db, &hash).await;
    assert_eq!(
        cards.decision,
        Some(bae_identify::FoundDecision::Declined(Some(
            bae_identify::FolderCheck::SourceTracksUnknown
        )))
    );

    let ruled_out = found(
        vec![listing("a", Some(Listed { count: 11 }))],
        vec![0],
        Some(bae_identify::MediumConflict::CdRip),
        11,
    );
    let hash = store_in(&db, 2, &ruled_out, Vec::new()).await;
    let cards = stored_cards(&db, &hash).await;
    assert_eq!(
        cards.decision,
        Some(bae_identify::FoundDecision::Declined(Some(
            bae_identify::FolderCheck::MediumDisagrees {
                folder: bae_identify::MediumConflict::CdRip
            }
        )))
    );

    let several = found(
        vec![listing("a", Some(Listed { count: 11 })), listing("b", Some(Listed { count: 11 }))],
        vec![0, 1],
        None,
        11,
    );
    let hash = store_in(&db, 3, &several, Vec::new()).await;
    let cards = stored_cards(&db, &hash).await;
    assert_eq!(cards.decision, Some(bae_identify::FoundDecision::Declined(None)));

    let failed = TerminalVerdict::Failed {
        failures: vec![bae_identify::IdentifyFailure::Search(
            bae_catalogs::search::SourceFailure {
                source: bae_catalogs::catalog::Catalog::MusicBrainz,
                failure: bae_catalogs::LookupFailure::Provider { status: Some(503) },
            },
        )],
        findings: Findings {
            matches: vec![listing("a", Some(Listed { count: 11 }))],
            pressings: vec![0],
            named_notes: Vec::new(),
            ..sample_findings()
        },
        track_count: 11,
        ledger: None,
    };
    let hash = store_in(&db, 4, &failed, Vec::new()).await;
    let cards = stored_cards(&db, &hash).await;
    assert_eq!(cards.decision, None, "a failed verdict decides nothing");
}

/// Make `hash`'s candidate's pick the release `release_id` of MusicBrainz.
async fn pick(db: &Store, hash: &str, release_id: &str) {
    let hash = hash.to_string();
    let link = crate::ReleaseLink::Pressing(bae_identify::PressingLink {
        record: bae_catalogs::records::LookupRef::new(
            LookupCatalog::MusicBrainz,
            release_id.to_string(),
        ),
        partners: Vec::new(),
    });
    db.call(move |sql| super::release_link_rows::store_release_link(&sql, &hash, Some(&link)))
        .await
        .unwrap();
}

/// Each offered row's release and whether the pick is it, in card order.
fn chosen_rows(cards: &bae_identify::MatchCards) -> Vec<(String, bool)> {
    cards
        .groups
        .iter()
        .flat_map(bae_identify::release_group::ReleaseGroup::pressings)
        .map(|row| (row.lead().release_id.clone(), row.choice().chosen))
        .collect()
}

/// The next cards `query` delivers; the test fails with a message if none
/// comes within the guard.
async fn next_cards(
    query: &mut coven::LiveQuery<bae_identify::MatchCards, bae_store::DbError>,
    what: &str,
) -> bae_identify::MatchCards {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, query.next_inline())
        .await
        .unwrap_or_else(|_| panic!("{what}: no cards were delivered"))
        .expect("the query stays open")
        .expect("the query reads")
}

/// A pick changes the cards read of its own key and no other key's: the other
/// key's next cards are the ones its own pick makes. The identify state read
/// of a key reads the pick too, but a pick changes nothing the state shows,
/// so it delivers no value for it.
#[tokio::test]
async fn a_pick_reruns_the_reads_of_its_key_only() {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    std::mem::forget(tmp);
    let first_hash = store_in(&db, 0, &two_rows(), printing_cat_a()).await;
    let second_hash = store_in(&db, 1, &two_rows(), printing_cat_a()).await;
    let first = crate::CandidateKey::folder(&host_root("/music/Album0"));
    let second = crate::CandidateKey::folder(&host_root("/music/Album1"));
    let tables = crate::tables::ImportTables::new(db.clone());
    let mut first_cards = tables.subscribe_candidate_cards(&first);
    let mut second_cards = tables.subscribe_candidate_cards(&second);
    assert_eq!(
        chosen_rows(&next_cards(&mut first_cards, "the first key's first cards").await),
        [("a".to_string(), false), ("b".to_string(), false)]
    );
    next_cards(&mut second_cards, "the second key's first cards").await;

    fetched(&db, "a").await;
    fetched(&db, "b").await;
    pick(&db, &first_hash, "a").await;
    pick(&db, &second_hash, "b").await;

    assert_eq!(
        chosen_rows(&next_cards(&mut first_cards, "the first key's pick").await),
        [("a".to_string(), true), ("b".to_string(), false)],
        "the first key's cards read hears its own pick"
    );
    assert_eq!(
        chosen_rows(&next_cards(&mut second_cards, "the second key's pick").await),
        [("a".to_string(), false), ("b".to_string(), true)],
        "the second key's next cards are the ones its own pick makes"
    );
}
