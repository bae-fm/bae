use std::{cell::RefCell, fs, path::Path, rc::Rc};

use bae_gpui_album_grid::AlbumGridListSlot;
use bae_gpui_app_host::browse::rows;
use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeError, BridgeErrorCategory, BridgeLibraryBrowseSection,
    BridgeSortDirection::{Ascending, Descending},
    BridgeSortField::{self, Artist, DateAdded, Title, Year},
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGridFacts, AlbumGrouping, ListReadFailed, PaginatedList,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeAlbumBrowse, OwedAnswers};
use bae_gpui_services::{
    browse_list_slot::BrowseListSlot,
    sort_criterion_choices::SortCriterionChoices,
    sort_criterion_representable::{SortCriteria, SortCriterionField},
    user_defaults_codable::BrowseSortPreferences,
};
use gpui::{Entity, TestAppContext};

type AlbumList = PaginatedList<
    BridgeAlbumAppearance,
    String,
    AlbumGridFacts,
    Vec<BridgeLibraryBrowseSection>,
    AlbumCard,
>;

#[expect(
    clippy::disallowed_methods,
    reason = "the test creates its own temporary desktop preferences directory"
)]
fn edition() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[expect(
    clippy::disallowed_methods,
    reason = "the test writes a device preference outside the library"
)]
fn saved(bytes: &[u8]) -> SortCriteria<BridgeSortField> {
    let edition = edition();
    fs::write(edition.path().join(BridgeSortField::FILE), bytes).unwrap();
    BrowseSortPreferences::new(edition.path()).read().unwrap()
}

/// A slot over the flat list of `browse`'s albums, in the sort that `preferences` saved, and
/// its list.
fn album_slot(
    preferences: &Path,
    browse: FakeAlbumBrowse,
    cx: &mut TestAppContext,
) -> (Entity<AlbumGridListSlot>, Entity<AlbumList>) {
    let preferences = BrowseSortPreferences::new(preferences);
    let sort = preferences.read::<BridgeSortField>().unwrap();
    cx.update(|cx| {
        BrowseListSlot::new(
            preferences,
            sort,
            move |sort| browse.album_list(sort, AlbumGrouping { by_artist: false }),
            |row: &BridgeAlbumAppearance| row.album.id.clone(),
            UnansweredCount::default(),
            |error| panic!("{error}"),
            cx,
        )
    })
}

/// Sort the slot's albums by `field` too, after the fields it is sorted by.
fn add_sort(slot: &Entity<AlbumGridListSlot>, field: BridgeSortField, cx: &mut TestAppContext) {
    slot.update(cx, |slot, cx| {
        slot.edit_sort(
            |sort| {
                sort.add(field);
                Ok(())
            },
            |error, _| panic!("{error}"),
            cx,
        )
        .unwrap();
    });
}

#[test]
fn nothing_saved() {
    let edition = edition();
    let sort = BrowseSortPreferences::new(edition.path()).read::<BridgeSortField>().unwrap();
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[gpui::test]
fn criteria_persist(cx: &mut TestAppContext) {
    let edition = edition();
    let browse = FakeAlbumBrowse::new(OwedAnswers::default(), rows(&[]), Vec::new());
    let (slot, _list) = album_slot(edition.path(), browse, cx);
    slot.update(cx, |slot, cx| {
        slot.edit_sort(|sort| sort.replace(DateAdded, Artist), |error, _| panic!("{error}"), cx)
            .unwrap();
    });
    add_sort(&slot, Year, cx);
    cx.run_until_parked();
    let reopened = BrowseSortPreferences::new(edition.path()).read::<BridgeSortField>().unwrap();
    assert_eq!(reopened.terms(), &[(Artist, Descending), (Year, Ascending)]);
}

/// The ids of the open reads of a list's count.
fn count_reads(line: &OwedAnswers) -> Vec<usize> {
    let open = line.snapshot().open_reads.into_iter();
    open.filter(|read| read.subscription.name == "subscribe_list_count")
        .map(|read| read.id)
        .collect()
}

#[gpui::test]
fn a_shown_list_stays_while_the_next_one_waits(cx: &mut TestAppContext) {
    let edition = edition();
    let line = OwedAnswers::default();
    let browse = FakeAlbumBrowse::new(line.clone(), rows(&["album"]), Vec::new());
    let listing = browse.listing.clone();
    let (slot, list) = album_slot(edition.path(), browse, cx);
    slot.update(cx, |slot, cx| slot.show(cx));
    line.drawn_at_each_answer(|| cx.run_until_parked());

    listing.fail_lists(Some(BridgeError::diagnostic(BridgeErrorCategory::Database, "locked")));
    add_sort(&slot, Artist, cx);
    cx.run_until_parked();
    // The new order's rows answer, and its count does not.
    assert!(line.hand_on("subscribe_list_view"));
    cx.run_until_parked();
    slot.read_with(cx, |slot, _| {
        assert_eq!(slot.shown_sort().unwrap().terms(), &[(DateAdded, Descending)]);
    });
    list.read_with(cx, |list, _| {
        assert!(list.replacement_error().is_some());
        assert_eq!(list.row(0).map(|row| row.album.id.as_str()), Some("album"));
    });
    let between = count_reads(&line);
    assert_eq!(between.len(), 1);

    listing.fail_lists(None);
    add_sort(&slot, Year, cx);
    line.drawn_at_each_answer(|| cx.run_until_parked());

    slot.read_with(cx, |slot, _| {
        assert_eq!(
            slot.shown_sort().unwrap().terms(),
            &[(DateAdded, Descending), (Artist, Ascending), (Year, Ascending)]
        );
    });
    assert!(!count_reads(&line).contains(&between[0]));
}

#[gpui::test]
fn a_failed_list_gives_way_to_the_next(cx: &mut TestAppContext) {
    let edition = edition();
    let line = OwedAnswers::default();
    let browse = FakeAlbumBrowse::new(line.clone(), rows(&["album"]), Vec::new());
    let listing = browse.listing.clone();
    listing.fail_lists(Some(BridgeError::diagnostic(BridgeErrorCategory::Database, "locked")));
    let (slot, list) = album_slot(edition.path(), browse, cx);
    let reported = Rc::new(RefCell::new(Vec::new()));
    let reports = reported.clone();
    cx.update(|cx| {
        cx.subscribe(&list, move |_, failure: &ListReadFailed, _| {
            reports.borrow_mut().push(failure.0.clone())
        })
        .detach()
    });
    slot.update(cx, |slot, cx| slot.show(cx));
    line.drawn_at_each_answer(|| cx.run_until_parked());
    list.read_with(cx, |list, _| assert!(list.initial_error().is_some()));

    let later = BridgeError::diagnostic(BridgeErrorCategory::Database, "busy");
    listing.fail_lists(Some(later.clone()));
    add_sort(&slot, Artist, cx);
    line.drawn_at_each_answer(|| cx.run_until_parked());

    slot.read_with(cx, |slot, _| {
        assert_eq!(slot.sort().terms(), &[(DateAdded, Descending), (Artist, Ascending)]);
    });
    list.read_with(cx, |list, _| assert_eq!(list.initial_error(), Some(&later)));
    assert!(reported.borrow().is_empty());
}

#[test]
fn unknown_field_fails_whole() {
    let sort = saved(
        br#"[{"field":{"title":{}},"direction":{"ascending":{}}},
        {"field":{"unknown":{}},"direction":{"ascending":{}}}]"#,
    );
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn plain_names_fail() {
    let sort = saved(br#"[{"field":"title","direction":"ascending"}]"#);
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn not_data() {
    assert_eq!(saved(b"title").terms(), &[(DateAdded, Descending)]);
}

#[test]
fn empty_list() {
    assert_eq!(saved(b"[]").terms(), &[(DateAdded, Descending)]);
}

#[test]
fn repeated_saved_field_sorts_by_default() {
    let sort = saved(
        br#"[{"field":{"artist":{}},"direction":{"ascending":{}}},
        {"field":{"artist":{}},"direction":{"descending":{}}}]"#,
    );
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn edits_keep_criteria_valid() {
    let offered =
        |sort: &SortCriteria<BridgeSortField>| SortCriterionChoices::new(sort).available_fields;
    let mut sort = SortCriteria::<BridgeSortField>::default();
    assert_eq!(offered(&sort), [Title, Artist, Year]);
    sort.remove(DateAdded);
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
    sort.add(Artist);
    sort.add(Artist);
    assert_eq!(offered(&sort), [Title, Year]);
    sort.replace(DateAdded, Artist).unwrap();
    sort.replace(DateAdded, DateAdded).unwrap();
    assert!(sort.replace(Title, Year).is_err());
    assert_eq!(sort.terms(), &[(DateAdded, Descending), (Artist, Ascending)]);
    sort.set_direction(Artist, Descending).unwrap();
    sort.replace(Artist, Title).unwrap();
    assert_eq!(offered(&sort), [Artist, Year]);
    sort.remove(DateAdded);
    assert_eq!(sort.terms(), &[(Title, Descending)]);
    assert_eq!(offered(&sort), [Artist, Year, DateAdded]);
}
