use bae_types::pressing::{DiscogsDetail, MediaCount, Medium, PressingFacts};

use super::PressingFactEdit;
use crate::{BarcodeChange, LabelChange, PressingRowGone, RawBarcodeEdit, RawLabelEdit};

fn facts(media: &[(Medium, u32)]) -> PressingFacts {
    PressingFacts {
        media: media.iter().map(|&(medium, count)| MediaCount { medium, count }).collect(),
        ..Default::default()
    }
}

/// A count of zero removes only the named carrier.
#[test]
fn a_medium_count_of_zero_removes_that_medium() {
    let mut held = facts(&[(Medium::Cd, 2), (Medium::Dvd, 1)]);
    PressingFactEdit::MediumCount(MediaCount { medium: Medium::Cd, count: 0 }).apply(&mut held);
    assert_eq!(held, facts(&[(Medium::Dvd, 1)]));
}

/// A new count replaces the named carrier's and keeps the others as they are.
#[test]
fn a_medium_count_changes_only_that_medium() {
    let mut held = facts(&[(Medium::Cd, 1), (Medium::Dvd, 1)]);
    PressingFactEdit::MediumCount(MediaCount { medium: Medium::Dvd, count: 3 }).apply(&mut held);
    assert_eq!(held, facts(&[(Medium::Cd, 1), (Medium::Dvd, 3)]));
}

/// A carrier the pressing lacks is added after the others, and removing one
/// it lacks changes nothing.
#[test]
fn a_medium_count_adds_a_missing_medium() {
    let mut held = facts(&[(Medium::Cd, 1)]);
    PressingFactEdit::MediumCount(MediaCount { medium: Medium::Dvd, count: 1 }).apply(&mut held);
    assert_eq!(held, facts(&[(Medium::Cd, 1), (Medium::Dvd, 1)]));
    PressingFactEdit::MediumCount(MediaCount { medium: Medium::Vinyl, count: 0 }).apply(&mut held);
    assert_eq!(held, facts(&[(Medium::Cd, 1), (Medium::Dvd, 1)]));
}

fn details(held: &[DiscogsDetail]) -> PressingFacts {
    PressingFacts { discogs_details: held.to_vec(), ..Default::default() }
}

/// An added detail goes after the others, and one the pressing holds keeps its
/// place.
#[test]
fn an_added_detail_joins_the_end_once() {
    let mut held = details(&[DiscogsDetail::Reissue]);
    PressingFactEdit::AddDiscogsDetail(DiscogsDetail::Stereo).apply(&mut held);
    PressingFactEdit::AddDiscogsDetail(DiscogsDetail::Reissue).apply(&mut held);
    assert_eq!(held, details(&[DiscogsDetail::Reissue, DiscogsDetail::Stereo]));
}

/// A removal takes only the named detail, and removing one the pressing lacks
/// changes nothing.
#[test]
fn a_removed_detail_leaves_the_others() {
    let mut held = details(&[DiscogsDetail::Reissue, DiscogsDetail::Stereo, DiscogsDetail::Mono]);
    PressingFactEdit::RemoveDiscogsDetail(DiscogsDetail::Stereo).apply(&mut held);
    PressingFactEdit::RemoveDiscogsDetail(DiscogsDetail::Flac).apply(&mut held);
    assert_eq!(held, details(&[DiscogsDetail::Reissue, DiscogsDetail::Mono]));
}

fn label(id: &str, name: &str, number: &str) -> RawLabelEdit {
    RawLabelEdit {
        id: id.to_string(),
        name: name.to_string(),
        catalog_number: number.to_string(),
        musicbrainz_label_id: None,
        discogs_label_id: None,
    }
}

fn picked(id: &str, name: &str, label_id: &str) -> RawLabelEdit {
    RawLabelEdit { discogs_label_id: Some(label_id.to_string()), ..label(id, name, "") }
}

fn barcode(id: &str, code: &str) -> RawBarcodeEdit {
    RawBarcodeEdit { id: id.to_string(), code: code.to_string() }
}

fn change_labels(rows: &mut Vec<RawLabelEdit>, changes: impl IntoIterator<Item = LabelChange>) {
    for change in changes {
        change.apply(rows, &mut || "new".to_string()).unwrap();
    }
}

fn add(name: &str, number: &str) -> LabelChange {
    LabelChange::Add { name: name.to_string(), catalog_number: number.to_string() }
}

fn number(id: &str, number: &str) -> LabelChange {
    LabelChange::CatalogNumber { id: id.to_string(), catalog_number: number.to_string() }
}

fn rename(id: &str, name: &str) -> LabelChange {
    LabelChange::Name { id: id.to_string(), name: name.to_string() }
}

fn remove(id: &str) -> LabelChange {
    LabelChange::Remove { id: id.to_string() }
}

/// A change names its row by id, so it reaches that row when another reads the
/// same or another write moved it.
#[test]
fn a_label_change_reaches_the_row_it_names() {
    let mut rows = vec![label("a", "Twin", ""), label("b", "Twin", "")];
    change_labels(&mut rows, [number("b", "9"), remove("a")]);
    assert_eq!(rows, [label("b", "Twin", "9")]);
}

fn assert_label_refused(change: LabelChange) {
    let mut rows = vec![label("a", "Name", "1")];
    let refused = change.apply(&mut rows, &mut || "new".to_string());
    assert_eq!(refused, Err(PressingRowGone("gone".to_string())));
    assert_eq!(rows, [label("a", "Name", "1")]);
}

#[test]
fn a_name_typed_in_a_label_row_that_is_gone_is_refused() {
    assert_label_refused(rename("gone", "Typed"));
}

#[test]
fn a_number_typed_in_a_label_row_that_is_gone_is_refused() {
    assert_label_refused(number("gone", "9"));
}

#[test]
fn a_code_typed_in_a_barcode_row_that_is_gone_is_refused() {
    let mut rows = vec![barcode("a", "1")];
    let change = BarcodeChange::Code { id: "gone".to_string(), code: "2".to_string() };
    let refused = change.apply(&mut rows, &mut || "new".to_string());
    assert_eq!(refused, Err(PressingRowGone("gone".to_string())));
    assert_eq!(rows, [barcode("a", "1")]);
}

#[test]
fn the_removal_of_a_row_that_is_gone_succeeds() {
    let mut labels = vec![label("a", "Name", "1")];
    change_labels(&mut labels, [remove("gone")]);
    assert_eq!(labels, [label("a", "Name", "1")]);

    let mut barcodes = vec![barcode("a", "1")];
    let change = BarcodeChange::Remove { id: "gone".to_string() };
    change.apply(&mut barcodes, &mut || "new".to_string()).unwrap();
    assert_eq!(barcodes, [barcode("a", "1")]);
}

#[test]
fn an_added_label_has_its_text() {
    let mut rows = vec![picked("a", "Picked", "1")];
    change_labels(&mut rows, [add("Other", "A1")]);
    assert_eq!(rows, [picked("a", "Picked", "1"), label("new", "Other", "A1")]);
}

#[test]
fn an_added_label_takes_the_ids_of_its_name() {
    let mut rows = vec![picked("a", "Picked", "1")];
    change_labels(&mut rows, [add("Picked", "A1")]);
    assert_eq!(
        rows[1],
        RawLabelEdit { catalog_number: "A1".to_string(), ..picked("new", "Picked", "1") }
    );
}

#[test]
fn an_added_barcode_has_its_code() {
    let mut rows = vec![barcode("a", "1")];
    let add = BarcodeChange::Add { code: "2".to_string() };
    add.apply(&mut rows, &mut || "new".to_string()).unwrap();
    assert_eq!(rows, [barcode("a", "1"), barcode("new", "2")]);
}

/// A row keeps its own catalog ids when another row of its name goes, and when
/// its catalog number is typed.
#[test]
fn a_label_change_keeps_a_rows_own_ids() {
    let mut rows = vec![picked("a", "Twin", "1"), picked("b", "Twin", "2")];
    change_labels(&mut rows, [remove("a"), number("b", "A1")]);
    assert_eq!(
        rows,
        [RawLabelEdit { catalog_number: "A1".to_string(), ..picked("b", "Twin", "2") }]
    );
}

/// A renamed row takes the catalog ids of the row that has its new name, and
/// none when no row has it.
#[test]
fn a_renamed_label_takes_the_ids_of_its_name() {
    let mut rows = vec![picked("a", "One", "1"), picked("b", "Two", "2")];
    change_labels(&mut rows, [rename("a", "Two")]);
    assert_eq!(rows[0], picked("a", "Two", "2"));
    change_labels(&mut rows, [rename("a", "Three")]);
    assert_eq!(rows[0], label("a", "Three", ""));
}

#[test]
fn a_barcode_change_reaches_the_row_it_names() {
    let mut rows = vec![barcode("a", "1"), barcode("b", "1")];
    let code = |id: &str, code: &str| BarcodeChange::Code { id: id.to_string(), code: code.into() };
    let removed = |id: &str| BarcodeChange::Remove { id: id.to_string() };
    for change in [code("b", "2"), removed("a")] {
        change.apply(&mut rows, &mut || "new".to_string()).unwrap();
    }
    assert_eq!(rows, [barcode("b", "2")]);
}

/// One source states the same rows under the same ids each time it is read,
/// and two rows that read the same under two.
#[test]
fn a_stated_row_takes_its_id_from_its_place_and_text() {
    let stated = |position| RawLabelEdit::stated(position, "Twin".to_string(), String::new());
    assert_eq!(stated(0), stated(0));
    assert_ne!(stated(0).id, stated(1).id);
    let other = RawLabelEdit::stated(0, "Other".to_string(), String::new());
    assert_ne!(stated(0).id, other.id);
}
