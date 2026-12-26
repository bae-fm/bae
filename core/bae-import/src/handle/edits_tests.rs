//! The draft's edits: typed album and track fields, artist assignments, the
//! picked library album, edits refused while an import owns the candidate, and
//! the list keeping the edited row selected.

use super::*;
use crate::handle::tests::*;
use crate::list::{FollowedImportList, ImportListRead};
use crate::selection::SingleSelection;
use crate::{
    BarcodeChange, CandidateEditField, Credited, DraftFieldEdit, ImportListItem, ImportListView,
    LabelChange, PendingFilter, PersonAssignment, PressingChange, PressingFactEdit,
};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{RemoteImage, RemoteImageSet};
use bae_catalogs::test_image_host::{cover_png, RemoteImageHost};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

// ── The album picker: a picked library album over the one the records name ──

/// A candidate with no records files under a new album until the person
/// picks one; the pick shows on the pane, and clearing it leaves the
/// candidate to its records again.
#[tokio::test(flavor = "multi_thread")]
async fn a_picked_album_shows_over_what_the_records_name() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    assert_eq!(pane(&handle, &key).await.draft().unwrap().album, crate::DraftAlbum::New);

    let artist = make_person("Artist Name", None, None);
    handle.services.records.insert_person(&artist).await.unwrap();
    let (album, _release) =
        insert_library_release(&handle.services.store, &artist.id, "Library Album").await;

    handle
        .set_candidate_album(&key, crate::AlbumPick::Album { album_id: album.id.clone() })
        .await
        .unwrap();
    assert_eq!(
        pane(&handle, &key).await.draft().unwrap().album,
        crate::DraftAlbum::Picked {
            album_id: album.id.clone(),
            line: crate::AlbumLine::TitleAndPeople {
                title: "Library Album".to_string(),
                artist_line: bae_types::credits::CreditLine::of_name("Artist Name"),
            },
        }
    );

    handle.set_candidate_album(&key, crate::AlbumPick::Records).await.unwrap();
    let after = pane(&handle, &key).await.draft().unwrap().album.clone();
    shut_down(handle).await;
    assert_eq!(after, crate::DraftAlbum::New);
}

/// The person can pick a new album over a library album, and the pick stays
/// until they pick another: the pane shows it as a picked new album, and a
/// library album picked after it replaces it.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_album_can_be_picked_and_replaced() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let artist = make_person("Artist Name", None, None);
    handle.services.records.insert_person(&artist).await.unwrap();
    let (album, _release) =
        insert_library_release(&handle.services.store, &artist.id, "Library Album").await;

    handle.set_candidate_album(&key, crate::AlbumPick::New).await.unwrap();
    let new = pane(&handle, &key).await.draft().unwrap().album.clone();
    handle
        .set_candidate_album(&key, crate::AlbumPick::Album { album_id: album.id.clone() })
        .await
        .unwrap();
    let library = pane(&handle, &key).await.draft().unwrap().album.clone();
    handle.set_candidate_album(&key, crate::AlbumPick::New).await.unwrap();
    handle.set_candidate_album(&key, crate::AlbumPick::Records).await.unwrap();
    let records = pane(&handle, &key).await.draft().unwrap().album.clone();
    shut_down(handle).await;
    assert_eq!(new, crate::DraftAlbum::PickedNew);
    assert!(matches!(library, crate::DraftAlbum::Picked { .. }));
    assert_eq!(
        records,
        crate::DraftAlbum::New,
        "leaving it to the records drops the new-album pick"
    );
}

/// An album no longer in the library cannot be picked.
#[tokio::test(flavor = "multi_thread")]
async fn an_album_not_in_the_library_cannot_be_picked() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let picked = handle
        .set_candidate_album(
            &key,
            crate::AlbumPick::Album {
                album_id: "0b7e1f1e-0000-4000-8000-000000000000".to_string(),
            },
        )
        .await;
    let after = pane(&handle, &key).await.draft().unwrap().album.clone();
    shut_down(handle).await;
    assert!(picked.is_err());
    assert_eq!(after, crate::DraftAlbum::New);
}

/// The draft keeps its barcode rows as the form holds them, in order, a blank
/// row the person has not filled yet included, and a removal takes only the
/// row it names.
#[tokio::test(flavor = "multi_thread")]
async fn the_draft_keeps_its_barcode_rows_as_typed() {
    let (fixture, hash) = three_track_draft().await;
    let change = |changes: Vec<BarcodeChange>| {
        let handle = fixture.handle.clone();
        let key = fixture.key.clone();
        async move {
            handle
                .set_candidate_edit_field(
                    &key,
                    DraftFieldEdit::Pressing(PressingChange::Barcodes(changes)),
                )
                .await
                .unwrap();
        }
    };
    let stored = || async { stored_draft(&fixture.handle, &hash).await.pressing.barcodes };
    let add = |code: &str| BarcodeChange::Add { code: code.to_string() };

    change(vec![add("0123456789012"), add(""), add("5012345678900")]).await;
    let added = stored().await;
    assert_eq!(
        added.iter().map(|row| &*row.code).collect::<Vec<_>>(),
        ["0123456789012", "", "5012345678900"]
    );

    let removed = |row: usize| BarcodeChange::Remove { id: added[row].id.clone() };
    change(vec![removed(0), removed(1)]).await;
    assert_eq!(stored().await, added[2..]);
}

/// The draft keeps its label rows as the form holds them, in order, each field
/// as typed, a blank row the person has not filled yet included, and a change
/// or a removal reaches only the row it names.
#[tokio::test(flavor = "multi_thread")]
async fn the_draft_keeps_its_label_rows_as_typed() {
    let (fixture, hash) = three_track_draft().await;
    let change = |changes: Vec<LabelChange>| {
        let handle = fixture.handle.clone();
        let key = fixture.key.clone();
        async move {
            handle
                .set_candidate_edit_field(
                    &key,
                    DraftFieldEdit::Pressing(PressingChange::Labels(changes)),
                )
                .await
                .unwrap();
        }
    };
    let stored = || async { stored_draft(&fixture.handle, &hash).await.pressing.labels };
    let add = |name: &str, number: &str| LabelChange::Add {
        name: name.to_string(),
        catalog_number: number.to_string(),
    };
    let read = |rows: &[crate::RawLabelEdit]| {
        rows.iter().map(|row| (row.name.clone(), row.catalog_number.clone())).collect::<Vec<_>>()
    };
    let pair = |name: &str, number: &str| (name.to_string(), number.to_string());

    change(vec![add(" Label Name ", "CAT-001"), add("", ""), add("", "CAT 002")]).await;
    let added = stored().await;
    assert_eq!(read(&added), [pair(" Label Name ", "CAT-001"), pair("", ""), pair("", "CAT 002")]);

    let removed = |row: usize| LabelChange::Remove { id: added[row].id.clone() };
    let named = LabelChange::Name { id: added[1].id.clone(), name: "Other Label".to_string() };
    change(vec![named, removed(0), removed(2)]).await;
    assert_eq!(read(&stored().await), [pair("Other Label", "")]);
}

/// Text for a label row that the draft does not have is refused, and the draft
/// keeps the labels it had, the change made before the refused one included.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_label_change_leaves_the_stored_labels() {
    let (fixture, hash) = three_track_draft().await;
    let added = LabelChange::Add { name: "Label One".to_string(), catalog_number: String::new() };
    let labels = DraftFieldEdit::Pressing(PressingChange::Labels(vec![added]));
    fixture.handle.set_candidate_edit_field(&fixture.key, labels).await.unwrap();
    let stored = stored_draft(&fixture.handle, &hash).await.pressing.labels;

    let changes = DraftFieldEdit::Pressing(PressingChange::Labels(vec![
        LabelChange::Name { id: stored[0].id.clone(), name: "Label Two".to_string() },
        LabelChange::Name { id: "gone".to_string(), name: "Typed".to_string() },
    ]));
    let refused = fixture.handle.set_candidate_edit_field(&fixture.key, changes).await;

    assert!(matches!(refused, Err(crate::ImportError::TypedRowGone(_))), "{refused:?}");
    assert_eq!(stored_draft(&fixture.handle, &hash).await.pressing.labels, stored);
}

/// The next snapshot the list delivers, with the selection of `selected`.
async fn delivered(
    handle: &ImportServiceHandle,
    list: &FollowedImportList,
    selected: &[crate::CandidateKey],
) -> ImportListRead {
    tokio::time::timeout(HANG_GUARD, handle.next_list_read(list, selected.to_vec()))
        .await
        .expect("the list delivers")
}

/// The candidate rows `snapshot` holds: each one's stable key, and its row.
fn candidate_rows(snapshot: &ImportListRead) -> Vec<(String, &crate::TriageRow)> {
    snapshot
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            ImportListItem::Candidate { row, .. } => Some((item.stable_key(), row)),
            ImportListItem::GroupHeader(_) | ImportListItem::Invalid { .. } => None,
        })
        .collect()
}

/// Every edit the pane's album fields write but the title, one after
/// another: the years, the labels, the barcodes and a choice of what the
/// pressing is.
fn field_edits() -> Vec<DraftFieldEdit> {
    vec![
        DraftFieldEdit::Text { field: CandidateEditField::PressingYear, value: "1997".to_string() },
        DraftFieldEdit::Text { field: CandidateEditField::PressingYear, value: "1998".to_string() },
        DraftFieldEdit::Text { field: CandidateEditField::AlbumYear, value: "1995".to_string() },
        DraftFieldEdit::Pressing(PressingChange::Labels(vec![LabelChange::Add {
            name: "Label Name".to_string(),
            catalog_number: "CAT-2".to_string(),
        }])),
        DraftFieldEdit::Pressing(PressingChange::Barcodes(vec![BarcodeChange::Add {
            code: "0123456789012".to_string(),
        }])),
        DraftFieldEdit::Pressing(PressingChange::Fact(PressingFactEdit::Status(Some(
            bae_types::pressing::ReleaseStatus::Promotion,
        )))),
    ]
}

/// Select the identified row under `view`, write every pane edit to its
/// draft, the album title last, and read the list until it shows the title:
/// the row shows the title, so that read reflects every write before it. The
/// row keeps its key and stays selected, and neither the selection nor the
/// view moved.
async fn edits_under(view: ImportListView) {
    let (handle, _tmp, key) = picked_fixture("edited-while-selected").await;
    let list = handle.subscribe_whole_list(view);
    let opened = delivered(&handle, &list, &[]).await;
    let stable_key = crate::list::candidate_stable_key(&key);
    assert_eq!(
        candidate_rows(&opened).into_iter().map(|(stable, _)| stable).collect::<Vec<_>>(),
        vec![stable_key.clone()],
        "the view shows the identified row"
    );
    let selected =
        handle.read_list_for_test(list.request().clone(), vec![key.clone()]).await.unwrap();
    assert_eq!(selected.selection.single, Some(SingleSelection::Candidate { key: key.clone() }));

    for edit in field_edits() {
        handle.set_candidate_edit_field(&key, edit).await.unwrap();
    }
    // The album artist field writes on its own path; the credit it leaves
    // still matches a search for the artist.
    handle
        .set_candidate_album_people(
            &key,
            vec![
                Credited::plain(PersonAssignment::named("Artist Name")),
                Credited::plain(PersonAssignment::named("Other Artist")),
            ],
        )
        .await
        .unwrap();
    handle
        .set_candidate_edit_field(
            &key,
            DraftFieldEdit::Text {
                field: CandidateEditField::AlbumTitle,
                value: "Typed Title".to_string(),
            },
        )
        .await
        .unwrap();

    let edited = loop {
        let snapshot = delivered(&handle, &list, std::slice::from_ref(&key)).await;
        let rows = candidate_rows(&snapshot);
        let shows_title = rows.iter().any(|(_, row)| {
            matches!(
                row.reading.album(),
                Some(
                    crate::AlbumLine::TitleAlone { title }
                        | crate::AlbumLine::TitleAndPeople { title, .. }
                ) if title == "Typed Title"
            )
        });
        if shows_title {
            break snapshot;
        }
    };
    let rows = candidate_rows(&edited);
    assert_eq!(
        rows.iter().map(|(stable, _)| stable.clone()).collect::<Vec<_>>(),
        vec![stable_key],
        "the row keeps its key"
    );
    assert_eq!(edited.selection.single, Some(SingleSelection::Candidate { key: key.clone() }));
    assert_eq!(edited.selection, selected.selection, "no edit moved the selection");
    let draft = pane(&handle, &key).await.draft().unwrap().metadata_draft.clone();
    assert_eq!(draft.pressing.year, "1998");
    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_keep_the_row_selected_on_all_of_found() {
    edits_under(ImportListView::default()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_keep_the_row_selected_under_identified() {
    edits_under(ImportListView {
        pending_filter: PendingFilter::Identified,
        ..ImportListView::default()
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_keep_the_row_selected_under_a_search_for_its_artist() {
    edits_under(ImportListView {
        search: crate::SearchText::of("Artist Name"),
        ..ImportListView::default()
    })
    .await;
}

/// Every preparation mutation the pane offers, each refused with the error
/// `is_expected` names, and the whole set left unwritten. The values passed in
/// are inert: a refused mutation stores nothing.
async fn assert_every_mutation_refused(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
    album_title: &str,
    track: crate::RawTrackEdit,
    cover: crate::CoverSelection,
    is_expected: fn(&crate::ImportError) -> bool,
) {
    let refused = |result: Result<(), crate::ImportError>| {
        let error = result.expect_err("the mutation must be refused");
        assert!(is_expected(&error), "unexpected refusal: {error:?}");
    };

    refused(
        handle
            .set_candidate_edit_field(
                key,
                crate::DraftFieldEdit::Text {
                    field: crate::CandidateEditField::AlbumTitle,
                    value: album_title.to_string(),
                },
            )
            .await
            .map(drop),
    );
    let blocked = crate::Credited::plain(crate::PersonAssignment::named("Blocked artist"));
    refused(
        handle.edit_candidate_album_people(key, crate::CreditsEdit::Add(blocked)).await.map(drop),
    );
    refused(
        handle
            .change_candidate_track(
                key,
                track.id.clone(),
                track.file.clone(),
                crate::TrackChange::Title("Blocked title".to_string()),
            )
            .await
            .map(drop),
    );
    refused(
        handle
            .set_candidate_track_people(
                key,
                vec![track.id.clone()],
                crate::TrackPersonAssignments::AlbumPeople,
            )
            .await
            .map(drop),
    );
    refused(handle.set_candidate_cover(key, cover).await.map(drop));
    refused(handle.select_candidate_file_tags(key.clone()).await.map(drop));
    refused(handle.clear_candidate_metadata(key.clone()).await.map(drop));
}

/// A typed field replaces that one field of the form and leaves the rest to
/// the pick. Committing it empty is the person clearing the field, not undoing
/// their edit: the blank is stored and the form comes back blank.
#[tokio::test(flavor = "multi_thread")]
async fn a_typed_field_lands_in_the_next_form_empty_included() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    let tables = handle.services.tables.clone();
    let seeded = pane(&handle, &key).await;
    let seeded_people = seeded.draft().unwrap().metadata_draft.clone().album_person_assignments;

    handle
        .set_candidate_edit_field(
            &key,
            crate::DraftFieldEdit::Text {
                field: crate::CandidateEditField::AlbumTitle,
                value: "Typed Title".to_string(),
            },
        )
        .await
        .unwrap();

    let edited = pane(&handle, &key).await.draft().unwrap().metadata_draft.clone();
    assert_eq!(edited.album_title, "Typed Title");
    assert_eq!(edited.album_person_assignments, seeded_people, "nothing else moved with it");

    handle
        .set_candidate_edit_field(
            &key,
            crate::DraftFieldEdit::Text {
                field: crate::CandidateEditField::AlbumTitle,
                value: String::new(),
            },
        )
        .await
        .unwrap();

    assert_eq!(pane(&handle, &key).await.draft().unwrap().metadata_draft.album_title, "");
    let stored = tables.load_import_candidate_pane_rows(&hash).await.unwrap();
    assert_eq!(
        stored.draft.album_title,
        String::new(),
        "a cleared field is a value the person set, not an absent edit"
    );

    shut_down(handle).await;
}

/// A source-less candidate owns a draft immediately, so direct entry needs no
/// source selection before it can persist edits.
#[tokio::test(flavor = "multi_thread")]
async fn an_edit_with_no_metadata_source_updates_the_draft() {
    let StoredCandidate { handle, key, tmp: _tmp, .. } = stored_candidate().await;

    handle
        .set_candidate_edit_field(
            &key,
            crate::DraftFieldEdit::Text {
                field: crate::CandidateEditField::PressingYear,
                value: "1991".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(pane(&handle, &key).await.draft().unwrap().metadata_draft.pressing.year, "1991");

    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn album_artist_assignments_preserve_existing_and_new_artist_choices() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let existing = make_person("Existing Artist", Some("discogs-existing"), None);
    handle.services.records.insert_person(&existing).await.unwrap();
    let assignments = vec![
        crate::PersonAssignment::picked(existing.clone().into()),
        crate::PersonAssignment::named("New Artist"),
    ];

    handle
        .set_candidate_album_people(&key, crate::Credited::plain_list(assignments.clone()))
        .await
        .unwrap();

    assert_eq!(
        pane(&handle, &key).await.draft().unwrap().metadata_draft.album_person_assignments,
        crate::Credited::plain_list(assignments)
    );
    shut_down(handle).await;
}

/// Each edit is made to what is stored, so neither of two edits of one field
/// or row made one after another undoes the other.
#[tokio::test(flavor = "multi_thread")]
async fn a_later_edit_keeps_the_earlier_one() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let named = |name: &str| crate::Credited::plain(crate::PersonAssignment::named(name));
    let place = |at: u32, name: &str| crate::CreditPlace {
        at,
        artist: crate::PersonAssignment::named(name),
    };
    handle
        .set_candidate_album_people(&key, vec![named("First"), named("Second"), named("Third")])
        .await
        .unwrap();
    let row = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping)[0].clone();

    // Both removals name the places the person saw before either was stored.
    for edit in [
        crate::CreditsEdit::Remove(place(0, "First")),
        crate::CreditsEdit::Remove(place(1, "Second")),
    ] {
        handle.edit_candidate_album_people(&key, edit).await.unwrap();
    }
    for change in [
        crate::TrackChange::Title("Renamed".to_string()),
        crate::TrackChange::Artists(crate::CreditsEdit::Add(named("Someone"))),
    ] {
        handle
            .change_candidate_track(&key, row.id.clone(), row.file.clone(), change)
            .await
            .unwrap();
    }

    let draft = pane(&handle, &key).await.draft().unwrap().metadata_draft.clone();
    assert_eq!(draft.album_person_assignments, vec![named("Third")]);
    let stored = &draft.tracks[0];
    assert_eq!(stored.title, "Renamed");
    assert_eq!(
        stored.person_assignments,
        crate::TrackPersonAssignments::Explicit(vec![named("Someone")])
    );
    shut_down(handle).await;
}

/// The last credit of a field can't be removed from an album.
#[tokio::test(flavor = "multi_thread")]
async fn removing_the_last_album_artist_is_refused() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let only = crate::PersonAssignment::named("Only");
    handle
        .set_candidate_album_people(&key, vec![crate::Credited::plain(only.clone())])
        .await
        .unwrap();

    let remove = crate::CreditsEdit::Remove(crate::CreditPlace { at: 0, artist: only });
    handle.edit_candidate_album_people(&key, remove).await.unwrap_err();

    shut_down(handle).await;
}

/// A row's audio is the folder's to decide, so a row that plays other audio is
/// not the row the person typed in: the title is refused as for a row that is
/// gone, and the draft is left as it was.
#[tokio::test(flavor = "multi_thread")]
async fn a_title_for_a_row_that_plays_other_audio_is_refused_as_a_gone_row() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    let before = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    let stored = stored_draft(&handle, &hash).await;

    let title = crate::TrackChange::Title("Renamed".to_string());
    let refused = handle
        .change_candidate_track(&key, before[0].id.clone(), before[1].file.clone(), title)
        .await;

    assert!(matches!(refused, Err(crate::ImportError::TypedRowGone(_))), "{refused:?}");
    assert_eq!(stored_draft(&handle, &hash).await, stored);
    shut_down(handle).await;
}

/// A title typed in a row that the draft no longer has is refused, and the
/// draft is left as it was.
#[tokio::test(flavor = "multi_thread")]
async fn a_title_typed_in_a_removed_track_is_refused_as_a_gone_row() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    let before = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    let stored = stored_draft(&handle, &hash).await;

    let title = crate::TrackChange::Title("Renamed".to_string());
    let refused = handle
        .change_candidate_track(&key, "gone".to_string(), before[0].file.clone(), title)
        .await;

    assert!(matches!(refused, Err(crate::ImportError::TypedRowGone(_))), "{refused:?}");
    assert_eq!(stored_draft(&handle, &hash).await, stored);
    shut_down(handle).await;
}

/// An edited row comes back edited and its neighbours come back untouched.
#[tokio::test(flavor = "multi_thread")]
async fn an_edited_track_row_redraws_alone() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let before = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    let first = before.first().expect("the folder names tracks").clone();
    let untouched = before[1].title.clone();

    let someone = crate::Credited::plain(crate::PersonAssignment::named("Someone"));
    for change in [
        crate::TrackChange::Title("Renamed".to_string()),
        crate::TrackChange::Artists(crate::CreditsEdit::Add(someone)),
    ] {
        handle
            .change_candidate_track(&key, first.id.clone(), first.file.clone(), change)
            .await
            .unwrap();
    }

    let after = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    assert_eq!(after.len(), before.len());
    assert_eq!(after[0].title, "Renamed");
    assert_eq!(
        after[0].person_assignments,
        crate::TrackPersonAssignments::Explicit(vec![crate::Credited::plain(
            crate::PersonAssignment::named("Someone")
        )])
    );
    assert_eq!(after[0].file, first.file, "the audio the row was bound to rides through the edit");
    assert_eq!(after[1].title, untouched);

    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_claimed_candidate_refuses_every_preparation_mutation() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    let before = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate is prepared");
    let pane_before = pane(&handle, &key).await;
    let first_track = track_rows(&pane_before.draft().unwrap().mapping)[0].clone();
    let cover = pane_before
        .draft()
        .unwrap()
        .cover
        .clone()
        .expect("the fixture has a selected cover")
        .selection();
    handle.claim_candidate_for_import_for_test(&key, "import-1").await;

    assert_every_mutation_refused(&handle, &key, "Blocked title", first_track, cover, |error| {
        matches!(error, crate::ImportError::CandidateImportInProgress)
    })
    .await;

    let after = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate remains prepared");
    assert_eq!(after, before);
    shut_down(handle).await;
}

/// One spreadsheet fill writes the same artist choice onto every named row
/// while preserving each row's title and audio mapping.
#[tokio::test(flavor = "multi_thread")]
async fn track_artist_assignments_fill_across_named_rows() {
    let (handle, _tmp, key, _hash) = pane_fixture().await;
    let before = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    let target_ids = before.iter().map(|track| track.id.clone()).collect();
    let assignments = crate::TrackPersonAssignments::Explicit(vec![crate::Credited::plain(
        crate::PersonAssignment::named("Filled Artist"),
    )]);

    handle.set_candidate_track_people(&key, target_ids, assignments.clone()).await.unwrap();

    let after = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    assert_eq!(after.len(), before.len());
    for (before, after) in before.iter().zip(after.iter()) {
        assert_eq!(after.person_assignments, assignments);
        assert_eq!(after.title, before.title);
        assert_eq!(after.file, before.file);
    }

    shut_down(handle).await;
}

/// A cover is one of the folder's images or the artwork its tags hold, as its
/// scan stored them: a file the folder does not hold, a file that is not one
/// of its images, or tag artwork its tags do not hold is refused to whoever
/// chose it, and the candidate keeps the cover it had.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_the_scan_did_not_store_is_refused() {
    let (handle, _tmp, key, hash) = pane_fixture().await;
    let before = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate is prepared");

    for (cover, refusal) in [
        (
            crate::CoverSelection::Local("gone.jpg".to_string()),
            crate::CoverRefusal::NotInFolder { file_id: "gone.jpg".to_string() },
        ),
        (
            crate::CoverSelection::Local("01 Track.flac".to_string()),
            crate::CoverRefusal::NotAnImage { file_id: "01 Track.flac".to_string() },
        ),
        (
            crate::CoverSelection::Embedded("01 Track.flac".to_string()),
            crate::CoverRefusal::NoTagArtwork { hash: "01 Track.flac".to_string() },
        ),
    ] {
        let error = handle.set_candidate_cover(&key, cover.clone()).await.expect_err("refused");
        assert!(
            matches!(&error, crate::ImportError::Cover(refused) if *refused == refusal),
            "{cover:?}: {error:?}"
        );
    }

    let after = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate remains prepared");
    shut_down(handle).await;
    assert_eq!(after, before);
}

/// Core refuses a folder image in a format no cover can be, such as a
/// bitmap, so the app can send core a drop of any folder image and let core
/// decide.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_image_in_a_format_no_cover_can_be_is_refused() {
    use crate::folder_scanner::{CandidateFile, FileRole, ScannedFile};
    let (parts, db, tmp) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db.clone());
    let (mut candidate, key, _hash) = unscanned_candidate(&tables, &tmp, "Album").await;
    let scan_path = candidate.path.join("scan.bmp");
    tmp.write(&scan_path, b"BM");
    let metadata = tmp.metadata(&scan_path);
    let modified_at_ns = crate::folder_scanner::file_modified_at_ns(&scan_path, &metadata).unwrap();
    candidate.files.files.push(CandidateFile {
        file: ScannedFile::new(
            scan_path.clone(),
            "scan.bmp".to_string(),
            metadata.len(),
            modified_at_ns,
        ),
        role: FileRole::Artwork,
    });
    let hash = candidate.files.content_hash();
    rescan_into(&tables, candidate.clone()).await;
    let fixture = started(parts, db, candidate, key.clone(), tmp).await;
    let handle = fixture.handle;
    handle.select_candidate_file_tags(key.clone()).await.unwrap();
    let before = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate is prepared");

    let error = handle
        .set_candidate_cover(&key, crate::CoverSelection::Local("scan.bmp".to_string()))
        .await
        .expect_err("refused");
    assert!(
        matches!(
            &error,
            crate::ImportError::Cover(crate::CoverRefusal::NotACover { file_id })
                if file_id == "scan.bmp"
        ),
        "{error:?}"
    );

    let after = crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
        .await
        .unwrap()
        .expect("the candidate remains prepared");
    shut_down(handle).await;
    assert_eq!(after, before);
}

// ── A catalog's cover, picked while the draft changes ──

/// The path on the image host of the catalog picture these tests pick while its
/// download is held.
const HELD_PICTURE: &str = "/held.png";

/// [`pane_fixture`], whose draft is read from the file tags, over an image host
/// that serves [`HELD_PICTURE`], and that picture as a cover to pick.
async fn pane_with_catalog_cover() -> (
    ImportServiceHandle,
    TestFolder,
    crate::CandidateKey,
    String,
    RemoteImageHost,
    crate::cover_art::PreparedCover,
) {
    let images = RemoteImageHost::start().await;
    let url = images.serve_image(HELD_PICTURE, cover_png());
    let (handle, tmp, key, hash) = pane_fixture_with(
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        images.route(bae_util::http::Http::for_test()),
    )
    .await;
    let cover = crate::cover_art::PreparedCover::Remote {
        image: RemoteImageSet::original(url),
        source: Catalog::Discogs,
        fetched: RemoteImage {
            bytes: cover_png(),
            content_type: bae_util::content_type::ContentType::Png,
        },
    };
    (handle, tmp, key, hash, images, cover)
}

/// Pick `cover`, make `meanwhile` while its download is held, then let the
/// download end, and answer what the pick got.
async fn pick_while(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
    images: &RemoteImageHost,
    cover: &crate::cover_art::PreparedCover,
    meanwhile: impl std::future::Future<Output = ()>,
) -> Result<(), crate::ImportError> {
    let hold = images.hold_image(HELD_PICTURE);
    let (picked, ()) = tokio::join!(handle.set_candidate_cover(key, cover.selection()), async {
        tokio::time::timeout(HANG_GUARD, hold.arrived())
            .await
            .expect("the pick asks for the picture");
        meanwhile.await;
        hold.release();
    });
    picked
}

async fn stored_metadata(
    handle: &ImportServiceHandle,
    hash: &str,
) -> crate::CandidateMetadataDraft {
    crate::tables::preparations::stored_preparation(&handle.services.tables, hash)
        .await
        .unwrap()
        .expect("the candidate is prepared")
        .metadata
}

#[tokio::test(flavor = "multi_thread")]
async fn a_field_typed_while_a_cover_downloads_keeps_both() {
    let (handle, _tmp, key, hash, images, cover) = pane_with_catalog_cover().await;

    let picked = pick_while(&handle, &key, &images, &cover, async {
        handle
            .set_candidate_edit_field(
                &key,
                DraftFieldEdit::Text {
                    field: CandidateEditField::AlbumTitle,
                    value: "Typed Title".to_string(),
                },
            )
            .await
            .unwrap();
    })
    .await;

    picked.unwrap();
    let stored = stored_metadata(&handle, &hash).await;
    shut_down(handle).await;
    assert_eq!(stored.draft.album_title, "Typed Title");
    assert_eq!(stored.cover, Some(cover));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cover_picked_while_another_downloads_stays() {
    let (handle, _tmp, key, hash, images, held) = pane_with_catalog_cover().await;
    let other = crate::cover_art::PreparedCover::Remote {
        image: RemoteImageSet::original(images.serve_image("/other.png", cover_png())),
        source: Catalog::MusicBrainz,
        fetched: RemoteImage {
            bytes: cover_png(),
            content_type: bae_util::content_type::ContentType::Png,
        },
    };
    // The draft starts on a catalog's cover, so the folder image picked during
    // the download replaces it.
    handle.set_candidate_cover(&key, other.selection()).await.unwrap();
    let folder_image = crate::CoverSelection::Local("cover.jpg".to_string());

    let picked = pick_while(&handle, &key, &images, &held, async {
        handle.set_candidate_cover(&key, folder_image.clone()).await.unwrap();
    })
    .await;

    let stored = stored_metadata(&handle, &hash).await;
    shut_down(handle).await;
    assert_cover_changed(picked);
    assert_eq!(stored.cover.map(|cover| cover.selection()), Some(folder_image));
}

/// Clearing keeps the draft's cover, so a pick made before it lands on the
/// cleared draft, as when its picture downloads before the clear.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_picked_while_the_draft_is_cleared_is_stored() {
    let (handle, _tmp, key, hash, images, cover) = pane_with_catalog_cover().await;

    let picked = pick_while(&handle, &key, &images, &cover, async {
        handle.clear_candidate_metadata(key.clone()).await.unwrap();
    })
    .await;

    picked.unwrap();
    let stored = stored_metadata(&handle, &hash).await;
    shut_down(handle).await;
    assert_eq!(stored.provenance, None);
    assert_eq!(stored.cover, Some(cover));
}

/// The tags' reading brings the folder image the cleared draft already has, so
/// the draft's new source alone refuses the pick.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_of_a_draft_read_again_meanwhile_is_refused() {
    let (handle, _tmp, key, hash, images, cover) = pane_with_catalog_cover().await;
    handle.clear_candidate_metadata(key.clone()).await.unwrap();

    let picked = pick_while(&handle, &key, &images, &cover, async {
        handle.select_candidate_file_tags(key.clone()).await.unwrap();
    })
    .await;

    let stored = stored_metadata(&handle, &hash).await;
    shut_down(handle).await;
    assert_cover_changed(picked);
    assert_eq!(
        stored.cover.map(|cover| cover.selection()),
        Some(crate::CoverSelection::Local("cover.jpg".to_string()))
    );
}

fn assert_cover_changed(picked: Result<(), crate::ImportError>) {
    assert!(
        matches!(
            picked,
            Err(crate::ImportError::CandidateState(
                crate::candidate_standing::CandidateStateRefusal::CoverChanged(_)
            ))
        ),
        "{picked:?}"
    );
}
