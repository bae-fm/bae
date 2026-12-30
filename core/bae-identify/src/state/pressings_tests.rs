//! How an offered row's pressing is looked up on the catalog it has no
//! record of.

use super::*;
use crate::documents::{FullReading, ReleaseDocument};
use crate::signals::DiscIdSignal;
use crate::state::tests::*;
use crate::state::*;
use crate::IdentifyFailure;
use bae_catalogs::album_links::AlbumLinks;
use bae_catalogs::records::{LookupRef, MetadataRef};
use bae_catalogs::search::SourceFailure;
use bae_catalogs::LookupFailure;
/// An offered row whose page names no Discogs release and which prints no
/// barcode is looked up on Discogs by its catalog number, under its label
/// and the artist its record credits, and only a release printing that
/// number under the row's label answers. The run then goes round until a
/// round brings nothing new, asking each key once.
#[test]
fn a_row_with_no_link_and_no_barcode_is_looked_up_by_its_number_under_its_label() {
    let state = disc_run_of_folder("Some Album", &[]);
    let record = MetadataResult {
        artist: Some(bae_types::credits::CreditLine::of_name("Artist Name")),
        ..mk_result("mb-1", Some("g"))
    };
    let reading = crate::state::step(
        state,
        IdentifyEvent::DiscidLookupAnswered {
            disc_id: "d".into(),
            outcome: Ok(DiscIdAnswer::for_test(vec![record])),
        },
    );
    let (state, effects, asked) = answer_rounds(
        reading,
        |release| ReleaseDocument {
            labels: vec![bae_types::pressing::ReleaseLabel::of(Some("Label One"), Some("XY-100"))],
            album_links: match release.catalog() {
                LookupCatalog::MusicBrainz => AlbumLinks::Read(Vec::new()),
                _ => AlbumLinks::NotAsked,
            },
            ..plain_document(&[])
        },
        |source, _| match source {
            LookupCatalog::Discogs => vec![
                labelled(DG, "dg-1", "Label One Records", "XY-100"),
                labelled(DG, "dg-2", "Other Label", "XY-100"),
            ],
            _ => Vec::new(),
        },
    );
    let number = PressingKey::CatalogNumber {
        number: "XY-100".to_string(),
        label: "Label One".to_string(),
        artist: Some("Artist Name".to_string()),
    };
    assert_eq!(asked.pressings.first(), Some(&(DG, number)));
    let mut keys = asked.pressings.clone();
    keys.dedup();
    assert_eq!(keys, asked.pressings, "each key is asked once");
    assert!(
        effects.iter().all(|effect| matches!(effect, Effect::KeepAlbumLinks { .. })),
        "the last round asks nothing: {effects:?}"
    );
    let rows = rows_of(&state);
    let found = |id: &str| rows.iter().find(|(result, _, _)| result.release_id == id);
    found("dg-1").expect("the label's release is pooled");
    assert!(found("dg-2").is_none(), "another label's number is not it");
}

/// An offered row whose page names no Discogs release is looked up on
/// Discogs by every barcode it prints and every catalog number it prints
/// under a label, each its own key: a row printing two of each asks four.
#[test]
fn a_row_with_no_link_is_looked_up_by_every_barcode_and_every_number() {
    let state = disc_run_of_folder("Some Album", &[]);
    let record = MetadataResult {
        artist: Some(bae_types::credits::CreditLine::of_name("Artist Name")),
        ..mk_result("mb-1", Some("g"))
    };
    let reading = crate::state::step(
        state,
        IdentifyEvent::DiscidLookupAnswered {
            disc_id: "d".into(),
            outcome: Ok(DiscIdAnswer::for_test(vec![record])),
        },
    );
    let (_, _, asked) = answer_rounds(
        reading,
        |release| ReleaseDocument {
            barcodes: vec!["5012345678900".to_string(), "5012345678917".to_string()],
            labels: vec![
                bae_types::pressing::ReleaseLabel::of(Some("Label One"), Some("XY-100")),
                bae_types::pressing::ReleaseLabel::of(Some("Label Two"), Some("AB-200")),
            ],
            album_links: match release.catalog() {
                LookupCatalog::MusicBrainz => AlbumLinks::Read(Vec::new()),
                _ => AlbumLinks::NotAsked,
            },
            ..plain_document(&[])
        },
        |_, _| Vec::new(),
    );
    let number = |number: &str, label: &str| PressingKey::CatalogNumber {
        number: number.to_string(),
        label: label.to_string(),
        artist: Some("Artist Name".to_string()),
    };
    assert_eq!(
        asked.pressings,
        vec![
            (DG, PressingKey::Barcode { barcode: "5012345678900".to_string() }),
            (DG, PressingKey::Barcode { barcode: "5012345678917".to_string() }),
            (DG, number("XY-100", "Label One")),
            (DG, number("AB-200", "Label Two")),
        ]
    );
}

/// A string that is no key to compare barcodes by is looked up nowhere, and a
/// code two records write two ways is looked up once.
#[test]
fn only_real_barcodes_are_looked_up_and_each_code_once() {
    let state = disc_run_of_folder("Some Album", &[]);
    let mut record = mk_result("mb-1", Some("g"));
    record.barcodes = vec![
        "none".to_string(),
        "LBL-1001-A1".to_string(),
        "1234567".to_string(),
        "0000000000000".to_string(),
        "0 12345 67890 5".to_string(),
        "012345678905".to_string(),
    ];
    let reading = crate::state::step(
        state,
        IdentifyEvent::DiscidLookupAnswered {
            disc_id: "d".into(),
            outcome: Ok(DiscIdAnswer::for_test(vec![record])),
        },
    );
    let (_, _, asked) = answer_rounds(
        reading,
        |_| ReleaseDocument {
            barcodes: vec!["0012345678905".to_string()],
            album_links: AlbumLinks::Read(Vec::new()),
            ..plain_document(&[])
        },
        |_, _| Vec::new(),
    );
    assert_eq!(
        asked.pressings,
        vec![(DG, PressingKey::Barcode { barcode: "0 12345 67890 5".to_string() })]
    );
}

/// A code the run has asked a catalog about is not asked again when another
/// row writes it another way.
#[test]
fn a_code_asked_for_one_row_is_not_asked_again_for_another() {
    use bae_types::pressing::Packaging::{Digipak, JewelCase};
    let mut first = packed_in(MB, "mb-1", "g-1", JewelCase);
    first.barcodes = vec!["0 12345 67890 5".to_string()];
    let mut second = packed_in(MB, "mb-2", "g-1", Digipak);
    second.barcodes = vec!["012345678905".to_string()];
    let reading = disc_run_reading(vec![first, second], Vec::new());
    let (state, _, asked) = answer_rounds(reading, |_| plain_document(&[]), |_, _| Vec::new());
    assert_eq!(rows_of(&state).len(), 2, "both rows are offered");
    assert_eq!(
        asked.pressings,
        vec![(DG, PressingKey::Barcode { barcode: "0 12345 67890 5".to_string() })]
    );
}

/// A pressing lookup that fails leaves the run failed, naming the catalog.
#[test]
fn a_failed_pressing_lookup_fails_the_run() {
    let state = disc_run_of_folder("Some Album", &[]);
    let mut record = mk_result("mb-1", Some("g"));
    record.barcodes = vec!["5012345678900".to_string()];
    let (mut state, mut effects) = crate::state::step(
        state,
        IdentifyEvent::DiscidLookupAnswered {
            disc_id: "d".into(),
            outcome: Ok(DiscIdAnswer::for_test(vec![record])),
        },
    );
    while let Some(effect) = effects.pop() {
        let event = match effect {
            Effect::ReadReleases { releases, .. } => IdentifyEvent::ReleasesRead {
                read: releases
                    .into_iter()
                    .map(|release| ReleaseReading {
                        release: release.release().clone(),
                        document: Err(LookupFailure::Network),
                    })
                    .collect(),
            },
            Effect::LookupPressing { source, key } => {
                assert_eq!(
                    (source, &key),
                    (DG, &PressingKey::Barcode { barcode: "5012345678900".to_string() })
                );
                IdentifyEvent::PressingLookupAnswered {
                    source,
                    key,
                    outcome: Err(LookupFailure::Timeout),
                }
            }
            other => panic!("unexpected {other:?}"),
        };
        let (next, more) = crate::state::step(state, event);
        state = next;
        effects.extend(more);
    }
    let IdentifyState::Failed { failures, .. } = &state else {
        panic!("expected Failed, got {state:?}");
    };
    assert_eq!(
        failures,
        &vec![IdentifyFailure::Pressing(SourceFailure {
            source: DG.catalog(),
            failure: LookupFailure::Timeout,
        })]
    );
}

/// Each MusicBrainz release a disc ID names links its own Discogs release,
/// which no lookup returned. Once the releases are read, each row is looked
/// up on Discogs by the release its page names, and each goes on the list
/// beside its row: two rows, each carrying both catalogs' records, whose
/// Discogs records are read in turn. The album their documents state is kept.
#[test]
fn a_disc_id_s_releases_are_looked_up_on_discogs_by_their_links() {
    use bae_types::pressing::Packaging::{Digipak, JewelCase};
    let reading = disc_run_reading(
        vec![packed_in(MB, "mb-1", "g-1", JewelCase), packed_in(MB, "mb-2", "g-1", Digipak)],
        Vec::new(),
    );
    let (state, effects, asked) = answer_rounds(
        reading,
        |release| match release.key() {
            "mb-1" => linking_document("dg-1", "7"),
            "mb-2" => linking_document("dg-2", "7"),
            _ => plain_document(&[]),
        },
        |_, key| match key {
            PressingKey::Link { release } if release.key() == "dg-1" => {
                vec![packed_in(DG, "dg-1", "7", JewelCase)]
            }
            PressingKey::Link { .. } => vec![packed_in(DG, "dg-2", "7", Digipak)],
            other => panic!("a row whose page names a link is asked by it: {other:?}"),
        },
    );

    assert_eq!(
        asked.reads[0],
        vec![LookupRef::new(MB, "mb-1"), LookupRef::new(MB, "mb-2")],
        "the offered records are read first"
    );
    assert_eq!(
        asked.pressings,
        vec![
            (DG, PressingKey::Link { release: LookupRef::new(DG, "dg-1") }),
            (DG, PressingKey::Link { release: LookupRef::new(DG, "dg-2") }),
        ],
        "then each row by the release its page names"
    );
    assert_eq!(
        asked.reads[1..],
        [vec![LookupRef::new(DG, "dg-1"), LookupRef::new(DG, "dg-2")]],
        "then the releases found, now on the offered rows"
    );

    let rows = rows_of(&state);
    let of = |release_id: &str| {
        rows.iter()
            .find(|(result, _, _)| result.release_id == release_id)
            .cloned()
            .unwrap_or_else(|| panic!("{release_id} is on the list: {rows:?}"))
    };
    for (release, linked) in [("mb-1", "dg-1"), ("mb-2", "dg-2")] {
        let (named, named_by_disc_id, named_row) = of(release);
        let (_, linked_by_disc_id, linked_row) = of(linked);
        assert_eq!(linked_row, named_row, "{linked} shares {release}'s row");
        assert!(named_row < 100, "{release}'s row is offered");
        assert!(named_by_disc_id && !linked_by_disc_id);
        assert_eq!(
            named.album_links,
            AlbumLinks::Read(vec![MetadataRef::new(DG.catalog(), "7").unwrap()]),
            "the group is every album its read releases' documents name, each \
             once"
        );
    }
    assert_ne!(of("mb-1").2, of("mb-2").2, "the two pressings are two rows");
    assert_eq!(
        effects,
        vec![Effect::KeepAlbumLinks {
            kept: vec![("g-1".to_string(), vec![MetadataRef::new(DG.catalog(), "7").unwrap()])],
        }]
    );
}

// An offered row with a Discogs record and none on MusicBrainz.

/// What the Discogs release `dg-1` prints: a barcode and a number under a
/// label.
fn printing_both() -> MetadataResult {
    MetadataResult {
        barcodes: vec!["5012345678900".to_string()],
        ..labelled(DG, "dg-1", "Label One", "XY-100")
    }
}

/// A document stating the label and number [`printing_both`] does.
fn discogs_document() -> ReleaseDocument {
    ReleaseDocument { labels: printing_both().labels, ..plain_document(&[]) }
}

/// A run on both catalogs whose barcode found `dg-1` on Discogs alone, asking
/// to read it in full once its identification read is in.
fn asking_in_full() -> (IdentifyState, Vec<Effect>) {
    let (state, _) = update(
        started_with(vec![MB, DG]),
        signals(DiscIdSignal::Absent, BarcodeSignal::Settled { codes: artwork_codes(&["A"]) }, &[]),
    );
    let (state, _) = crate::state::step(state, barcode_missed(MB, "A"));
    let (state, effects) =
        crate::state::step(state, barcode_matched(DG, "A", vec![printing_both()]));
    let [Effect::ReadReleases { .. }] = effects.as_slice() else {
        panic!("the run reads its offered record, got {effects:?}");
    };
    let (state, effects) = crate::state::step(
        state,
        IdentifyEvent::ReleasesRead {
            read: vec![ReleaseReading {
                release: LookupRef::new(DG, "dg-1"),
                document: Ok(discogs_document()),
            }],
        },
    );
    let [Effect::ReadInFull { release, .. }] = effects.as_slice() else {
        panic!("the Discogs release is read in full and nothing searched, got {effects:?}");
    };
    assert_eq!(*release, LookupRef::new(DG, "dg-1"));
    (state, effects)
}

/// Land the read in full of `dg-1`.
fn answered_in_full(
    state: IdentifyState,
    outcome: Result<FullReading, LookupFailure>,
) -> (IdentifyState, Vec<Effect>) {
    crate::state::step(
        state,
        IdentifyEvent::FullReadAnswered {
            release: LookupRef::new(DG, "dg-1"),
            outcome: outcome.map(Box::new),
        },
    )
}

/// The full reading of `dg-1`, linking the MusicBrainz releases `links`.
fn linking(links: &[&str], musicbrainz_failure: Option<LookupFailure>) -> FullReading {
    FullReading {
        document: ReleaseDocument {
            links: links.iter().map(|id| MetadataRef::new(MB.catalog(), *id).unwrap()).collect(),
            ..discogs_document()
        },
        musicbrainz_failure,
    }
}

fn pressing_failures(state: &IdentifyState) -> Vec<IdentifyFailure> {
    let IdentifyState::Failed { failures, .. } = state else {
        panic!("expected Failed, got {state:?}");
    };
    failures.clone()
}

/// Where MusicBrainz links one release to the Discogs release's page, the run
/// reads that release, which joins the row, and searches MusicBrainz for
/// nothing the row prints.
#[test]
fn the_release_musicbrainz_links_joins_the_row_and_nothing_is_searched() {
    let (state, _) = asking_in_full();
    let (state, effects, asked) = answer_rounds(
        answered_in_full(state, Ok(linking(&["mb-9"], None))),
        |_| plain_document(&[]),
        |_, key| {
            assert!(matches!(key, PressingKey::Link { .. }), "{key:?}");
            vec![mk_result("mb-9", Some("g"))]
        },
    );
    assert_eq!(
        asked.pressings,
        vec![(MB, PressingKey::Link { release: LookupRef::new(MB, "mb-9") })]
    );
    assert_eq!(asked.full_reads, vec![], "the release is read in full once");
    assert!(effects.iter().all(|effect| matches!(effect, Effect::KeepAlbumLinks { .. })));
    let rows = rows_of(&state);
    let row = |id: &str| rows.iter().find(|(result, _, _)| result.release_id == id).unwrap().2;
    assert_eq!(row("dg-1"), row("mb-9"));
    assert_eq!(state.read_releases().len(), 2, "one reading of each release");
}

/// Where MusicBrainz names no one release for the Discogs release's address,
/// the row is searched for by its barcode and catalog number.
#[test]
fn a_row_musicbrainz_links_to_nothing_is_searched_for_by_what_it_prints() {
    let (state, _) = asking_in_full();
    let (_, _, asked) = answer_rounds(
        answered_in_full(state, Ok(linking(&[], None))),
        |_| plain_document(&[]),
        |_, _| Vec::new(),
    );
    assert_eq!(
        asked.pressings,
        vec![
            (MB, PressingKey::Barcode { barcode: "5012345678900".to_string() }),
            (
                MB,
                PressingKey::CatalogNumber {
                    number: "XY-100".to_string(),
                    label: "Label One".to_string(),
                    artist: None,
                }
            ),
        ]
    );
    assert_eq!(asked.full_reads, vec![]);
}

/// MusicBrainz failing to say what links the address fails the run, which
/// sends no searches in its place and asks no second time.
#[test]
fn a_failed_address_lookup_fails_the_run_and_searches_nothing() {
    let (state, _) = asking_in_full();
    let (state, effects) = answered_in_full(state, Ok(linking(&[], Some(LookupFailure::Timeout))));
    assert!(
        effects.iter().all(|effect| matches!(effect, Effect::KeepAlbumLinks { .. })),
        "{effects:?}"
    );
    assert_eq!(
        pressing_failures(&state),
        vec![IdentifyFailure::Pressing(SourceFailure {
            source: MB.catalog(),
            failure: LookupFailure::Timeout,
        })]
    );
    assert!(!state.picks_unattended());
}

/// Discogs failing to give the release in full keeps the run's reading of it
/// and fails the run.
#[test]
fn a_failed_full_read_keeps_the_earlier_reading() {
    let (state, _) = asking_in_full();
    let (state, _) = answered_in_full(state, Err(LookupFailure::Network));
    assert_eq!(
        pressing_failures(&state),
        vec![IdentifyFailure::Pressing(SourceFailure {
            source: DG.catalog(),
            failure: LookupFailure::Network,
        })]
    );
    assert_eq!(state.read_releases().len(), 1);
}

/// The linked release is among the results already, set aside and unread: the
/// run reads it once it joins the row, and asks for it no other way.
#[test]
fn a_linked_release_already_found_is_read_where_it_joins_the_row() {
    let in_country = |mut result: MetadataResult, country: &str| {
        result.area = Some(bae_types::pressing::area(country));
        result
    };
    let mut folder =
        signals(DiscIdSignal::Absent, BarcodeSignal::Settled { codes: artwork_codes(&["A"]) }, &[]);
    folder.text_pool = vec![crate::signals::TextLine {
        text: "Album Title (US)".to_string(),
        origin: crate::signals::TextOrigin::FolderName,
    }];
    let (state, _) = update(started_with(vec![MB, DG]), folder);
    let (state, _) = crate::state::step(
        state,
        barcode_matched(MB, "A", vec![in_country(mk_result("mb-9", Some("g")), "DE")]),
    );
    let reading = crate::state::step(
        state,
        barcode_matched(DG, "A", vec![in_country(discogs_pair("dg-1", Some("g")), "US")]),
    );
    // The first read of dg-1 states no link, so it is read in full.
    let (state, effects) = reading;
    let [Effect::ReadReleases { .. }] = effects.as_slice() else {
        panic!("the run reads its offered record, got {effects:?}");
    };
    let (state, effects) = crate::state::step(
        state,
        IdentifyEvent::ReleasesRead {
            read: vec![ReleaseReading {
                release: LookupRef::new(DG, "dg-1"),
                document: Ok(plain_document(&[])),
            }],
        },
    );
    let [Effect::ReadInFull { .. }] = effects.as_slice() else {
        panic!("the Discogs release is read in full, got {effects:?}");
    };
    let full = FullReading {
        document: ReleaseDocument {
            links: vec![MetadataRef::new(MB.catalog(), "mb-9").unwrap()],
            ..plain_document(&[])
        },
        musicbrainz_failure: None,
    };
    let (state, _, asked) = answer_rounds(
        answered_in_full(state, Ok(full)),
        |_| plain_document(&[]),
        |_, key| panic!("nothing is left to ask for, got {key:?}"),
    );
    assert_eq!(asked.reads, vec![vec![LookupRef::new(MB, "mb-9")]]);
    let rows = rows_of(&state);
    let (linked, _, row) = rows.iter().find(|(result, _, _)| result.release_id == "mb-9").unwrap();
    assert_eq!(*row, rows.iter().find(|(r, _, _)| r.release_id == "dg-1").unwrap().2);
    assert!(linked.source_tracks.is_some(), "the copy found earlier has its document");
}

// A release that a page names and the catalog has no page for.

/// The barcode the releases of [`linked_from`] print.
const LINKED_BARCODE: &str = "5012345678900";

/// `result` printing [`LINKED_BARCODE`].
fn with_barcode(result: MetadataResult) -> MetadataResult {
    MetadataResult { barcodes: vec![LINKED_BARCODE.to_string()], ..result }
}

/// A MusicBrainz release's document naming the Discogs releases `links`.
fn linking_releases(links: &[&str]) -> ReleaseDocument {
    ReleaseDocument {
        links: links.iter().map(|id| MetadataRef::new(DG.catalog(), *id).unwrap()).collect(),
        ..plain_document(&[])
    }
}

/// A disc ID run that offers `mb-1`, which prints [`LINKED_BARCODE`] and
/// whose page names the Discogs releases `links`, landed where each pressing
/// lookup comes to what `pressing` says.
fn linked_from(
    links: &[&str],
    pressing: impl Fn(&PressingKey) -> Result<PressingAnswer, LookupFailure>,
) -> (IdentifyState, Asked) {
    let reading = disc_run_reading(vec![with_barcode(mk_result("mb-1", Some("g")))], Vec::new());
    let (state, _, asked) = answer_rounds_with(
        reading,
        |release| match release.catalog() {
            LookupCatalog::MusicBrainz => linking_releases(links),
            _ => plain_document(&[]),
        },
        |_, key| pressing(key),
    );
    (state, asked)
}

fn linked(id: &str) -> (LookupCatalog, PressingKey) {
    (DG, PressingKey::Link { release: LookupRef::new(DG, id) })
}

fn searched_by_barcode() -> (LookupCatalog, PressingKey) {
    (DG, PressingKey::Barcode { barcode: LINKED_BARCODE.to_string() })
}

fn found(results: Vec<MetadataResult>) -> Result<PressingAnswer, LookupFailure> {
    Ok(PressingAnswer::Releases(results))
}

/// The row of `release_id` on the list of a found state.
fn row_of(state: &IdentifyState, release_id: &str) -> u32 {
    let rows = rows_of(state);
    rows.iter()
        .find(|(result, _, _)| result.release_id == release_id)
        .unwrap_or_else(|| panic!("{release_id} is on the list: {rows:?}"))
        .2
}

#[test]
fn a_link_that_leads_nowhere_is_searched_for_by_barcode() {
    let (state, asked) = linked_from(&["dg-gone"], |key| match key {
        PressingKey::Link { .. } => Ok(PressingAnswer::NoPage),
        _ => found(vec![with_barcode(discogs_pair("dg-2", Some("7")))]),
    });
    assert_eq!(asked.pressings, vec![linked("dg-gone"), searched_by_barcode()]);
    assert_eq!(row_of(&state, "dg-2"), row_of(&state, "mb-1"));
}

#[test]
fn a_match_stands_where_its_link_leads_nowhere_and_no_search_finds_it() {
    let (state, asked) = linked_from(&["dg-gone"], |key| match key {
        PressingKey::Link { .. } => Ok(PressingAnswer::NoPage),
        _ => found(Vec::new()),
    });
    assert_eq!(asked.pressings, vec![linked("dg-gone"), searched_by_barcode()]);
    // `rows_of` takes a found state alone, so the run has no failure.
    let rows = rows_of(&state);
    assert_eq!(rows.len(), 1, "{rows:?}");
}

/// A failed read says nothing about the link, so a run whose read of the
/// linked release ends in `failure` fails and searches nothing in its place.
fn fails_without_a_search(failure: LookupFailure) {
    let (state, asked) = linked_from(&["dg-1"], |_| Err(failure.clone()));
    assert_eq!(asked.pressings, vec![linked("dg-1")]);
    assert_eq!(
        pressing_failures(&state),
        vec![IdentifyFailure::Pressing(SourceFailure { source: DG.catalog(), failure })]
    );
}

#[test]
fn a_refused_read_of_a_link_fails_the_run() {
    fails_without_a_search(LookupFailure::Provider { status: Some(403) });
}

#[test]
fn a_link_that_cannot_be_reached_fails_the_run() {
    fails_without_a_search(LookupFailure::Network);
}

#[test]
fn the_next_release_a_page_names_is_asked_for_where_the_first_has_no_page() {
    let (state, asked) = linked_from(&["dg-gone", "dg-2"], |key| match key {
        PressingKey::Link { release } if release.key() == "dg-2" => {
            found(vec![discogs_pair("dg-2", Some("7"))])
        }
        PressingKey::Link { .. } => Ok(PressingAnswer::NoPage),
        other => panic!("a link is left to ask for, got {other:?}"),
    });
    assert_eq!(asked.pressings, vec![linked("dg-gone"), linked("dg-2")]);
    assert_eq!(row_of(&state, "dg-2"), row_of(&state, "mb-1"));
}

#[test]
fn two_releases_naming_one_release_that_has_no_page_read_it_once() {
    use bae_types::pressing::Packaging::{Digipak, JewelCase};
    let reading = disc_run_reading(
        vec![packed_in(MB, "mb-1", "g", JewelCase), packed_in(MB, "mb-2", "g", Digipak)],
        Vec::new(),
    );
    let (state, _, asked) = answer_rounds_with(
        reading,
        |_| linking_releases(&["dg-gone"]),
        |_, _| Ok(PressingAnswer::NoPage),
    );
    assert_eq!(asked.pressings, vec![linked("dg-gone")]);
    assert_eq!(rows_of(&state).len(), 2);
}
