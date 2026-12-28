//! What a run keeps of the albums its documents state.

use super::*;
use crate::documents::ReleaseDocument;
use crate::state::tests::*;
use crate::state::*;
use crate::IdentifyFailure;
use bae_catalogs::album_links::AlbumLinks;
use bae_catalogs::search::SourceFailure;
use bae_catalogs::LookupFailure;
/// A catalog number only the fetched documents state joins the albums no
/// document links, and what the group was then read to be is kept.
#[test]
fn a_catalog_number_only_a_document_states_joins_the_albums() {
    let (state, _) = update(
        started_with(vec![MB, DG]),
        signals(DiscIdSignal::Absent, BarcodeSignal::Settled { codes: artwork_codes(&["A"]) }, &[]),
    );
    let (state, _) =
        crate::state::step(state, barcode_matched(MB, "A", vec![pair("mb-1", Some("g-1"))]));
    let reading =
        crate::state::step(state, barcode_matched(DG, "A", vec![discogs_pair("dg-1", Some("7"))]));
    let (state, effects, _) = answer_rounds(
        reading,
        |release| ReleaseDocument {
            labels: vec![bae_types::pressing::ReleaseLabel::of(Some("Imprint"), Some("LB-100"))],
            album_links: match release.catalog() {
                LookupCatalog::MusicBrainz => AlbumLinks::Read(Vec::new()),
                _ => AlbumLinks::NotAsked,
            },
            ..plain_document(&[])
        },
        |_, _| Vec::new(),
    );
    let joined = MetadataRef::new(DG.catalog(), "7").unwrap();
    assert_eq!(
        effects,
        vec![Effect::KeepAlbumLinks { kept: vec![("g-1".to_string(), vec![joined.clone()])] }]
    );
    let mb = rows_of(&state)
        .into_iter()
        .find(|(result, _, _)| result.release_id == "mb-1")
        .expect("mb-1 is on the list")
        .0;
    assert_eq!(mb.album_links, AlbumLinks::Read(vec![joined]));
}

/// A disc ID alone names only MusicBrainz releases: where their documents
/// name no album there is no other catalog's album to compare them against,
/// so nothing is kept, and what an earlier run kept for the group stands.
#[test]
fn a_disc_id_alone_whose_documents_name_nothing_keeps_nothing() {
    let reading = disc_run_reading(vec![pair("mb-1", Some("g-1"))], Vec::new());
    let (state, effects, _) = answer_rounds(
        reading,
        |_| ReleaseDocument { album_links: AlbumLinks::Read(Vec::new()), ..plain_document(&[]) },
        |_, _| Vec::new(),
    );
    assert!(effects.is_empty(), "nothing is kept: {effects:?}");
    assert!(matches!(state, IdentifyState::Found { .. }));
}

/// A document whose album statements a failed page left unread.
fn album_unread(failure: Option<LookupFailure>) -> ReleaseDocument {
    ReleaseDocument {
        album_links: AlbumLinks::Unread,
        album_links_failure: failure.map(|failure| SourceFailure { source: MB.catalog(), failure }),
        ..plain_document(&[])
    }
}

/// A run whose Disc ID answered with one release, whose document left its
/// album unread; `failure` is how the page failed, where one did.
fn settled_with_an_unread_album(failure: Option<LookupFailure>) -> IdentifyState {
    let reading = disc_run_reading(vec![pair("mb-1", Some("g-1"))], Vec::new());
    answer_rounds(reading, |_| album_unread(failure.clone()), |_, _| Vec::new()).0
}

/// A run that would pick a release whose album it could not read, because a
/// page failed, counts the failed lookup and picks nothing.
#[test]
fn an_album_left_unread_by_a_failed_page_stops_the_pick() {
    let state = settled_with_an_unread_album(Some(LookupFailure::Timeout));
    let IdentifyState::Failed { failures, .. } = &state else {
        panic!("expected Failed, got {state:?}");
    };
    assert_eq!(
        failures,
        &vec![IdentifyFailure::Album(SourceFailure {
            source: MB.catalog(),
            failure: LookupFailure::Timeout,
        })]
    );
    assert!(!state.picks_unattended());
}

/// A page bae never asked for is no failure, so the run picks.
#[test]
fn an_album_left_unread_by_a_page_never_asked_for_is_picked() {
    assert!(settled_with_an_unread_album(None).picks_unattended());
}

/// Another release of the picked one's group stating the album unread marks
/// the pick's record so too, which is no failure of the pick's own reading.
#[test]
fn another_release_s_unread_album_does_not_stop_the_pick() {
    let reading = disc_run_reading(
        vec![
            packed_in(MB, "mb-1", "g-1", bae_types::pressing::Packaging::JewelCase),
            packed_in(MB, "mb-2", "g-1", bae_types::pressing::Packaging::Digipak),
        ],
        Vec::new(),
    );
    let (state, _, _) = answer_rounds(
        reading,
        |release| match release.key() {
            "mb-1" => {
                ReleaseDocument { album_links: AlbumLinks::Read(Vec::new()), ..plain_document(&[]) }
            }
            // Lists other tracks than the folder, so it is no match.
            _ => ReleaseDocument {
                source_tracks: bae_catalogs::search::SourceTracks::Listed { count: 7 },
                ..album_unread(Some(LookupFailure::Timeout))
            },
        },
        |_, _| Vec::new(),
    );
    assert_eq!(rows_of(&state)[0].0.album_links, AlbumLinks::Unread);
    assert!(state.picks_unattended(), "{state:?}");
}
