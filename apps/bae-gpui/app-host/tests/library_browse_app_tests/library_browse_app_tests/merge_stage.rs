//! A person's page over a fake library whose *Merge…* opens the merge sheet, and the people the
//! sheet finds and previews.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeArtistSearchResult, BridgeExistingPerson, BridgeMergeCandidate, BridgeMergePerson,
    BridgeMergePreview, BridgeMergeSection, BridgeMergedPage, BridgePeopleList,
    BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView, BridgePersonSectionKind,
};
use bae_gpui_bae_kit_views::shot_elements::{Role, Semantics};
use bae_gpui_fake_core::FakePeopleFixtures;
use gpui::TestAppContext;

use super::person_stage::{fixtures, head, PersonStage, PERSON};

pub(super) const OTHER: &str = "person-2";

/// The pause after which the finder reads what its field's text finds.
const PAUSE: Duration = Duration::from_millis(200);

pub(super) const QUESTION: &str = "Merge Person Name and Composer 01?";
pub(super) const WHICH_NAME: &str = "Which name does the page keep?";

fn candidate(person_id: &str, name: &str) -> BridgeMergeCandidate {
    let artist = BridgeExistingPerson {
        person_id: person_id.into(),
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    };
    let found =
        BridgeArtistSearchResult { artist, image: None, matched_other_name: None, says: None };
    let sections = vec![BridgePersonSectionKind::Albums, BridgePersonSectionKind::Works];
    BridgeMergeCandidate { found, sections }
}

/// The key of the finder's list for `text`.
pub(super) fn merge_key(text: &str) -> String {
    format!("{:?}", BridgePeopleList::PersonMerge { person_id: PERSON.into(), text: text.into() })
}

/// The finder's rows of the people `found`, by id and name.
pub(super) fn rows(found: &[(&str, &str)]) -> BridgePeopleListRows {
    let rows = found.iter().map(|(id, name)| candidate(id, name)).collect();
    BridgePeopleListRows::PersonMerge { rows }
}

/// The library now finds `found` for `text`, which the list's live count and rows hear. The row
/// the list keeps on top is now at `top_row`.
pub(super) fn found_more(
    stage: &mut PersonStage,
    text: &str,
    found: &[(&str, &str)],
    top_row: u64,
    cx: &mut TestAppContext,
) {
    let key = merge_key(text);
    let count = found.len() as u64;
    stage.people.set_list(key.clone(), vec![Ok(rows(found))]);
    stage.people.answer_count(&key, Ok(BridgePeopleListCount { rows: count, items: count }));
    stage.people.answer_window(
        &key,
        Ok(BridgePeopleListView { start: 0, rows: rows(found), top_row_moved_to: Some(top_row) }),
    );
    stage.settle(cx);
}

/// What the finder finds for `text`.
pub(super) fn find(fixtures: &mut FakePeopleFixtures, text: &str, found: &[(&str, &str)]) {
    fixtures.lists.set(merge_key(text), vec![Ok(rows(found))]);
}

fn sections(albums: u64, works: u64) -> Vec<BridgeMergeSection> {
    vec![
        BridgeMergeSection { kind: BridgePersonSectionKind::Albums, count: albums },
        BridgeMergeSection { kind: BridgePersonSectionKind::Works, count: works },
    ]
}

pub(super) fn preview() -> BridgeMergePreview {
    let person = |id: &str, name: &str, albums, works| BridgeMergePerson {
        head: head(id, name),
        sections: sections(albums, works),
    };
    BridgeMergePreview {
        first: person(PERSON, "Person Name", 24, 31),
        second: person(OTHER, "Composer 01", 2, 6),
        merged: BridgeMergedPage { picture: None, sections: sections(25, 36) },
    }
}

/// The page's person and two others, whom `Composer 0` finds, the first of them previewed.
pub(super) fn merge_fixtures() -> FakePeopleFixtures {
    let mut fixtures = fixtures(Vec::new(), Vec::new());
    find(&mut fixtures, "", &[]);
    let composers = [(OTHER, "Composer 01"), ("person-3", "Composer 02")];
    find(&mut fixtures, "Composer 0", &composers);
    fixtures.editor.preview.set((PERSON.into(), OTHER.into()), vec![Ok(Some(preview()))]);
    for kept in ["This", "Other"] {
        let key = (PERSON.into(), OTHER.into(), kept.into());
        fixtures.editor.merge.set(key, vec![Ok(head(PERSON, "Person Name"))]);
    }
    fixtures
}

/// The page with the merge sheet open on it.
pub(super) fn open_merge(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> PersonStage {
    let mut stage = PersonStage::open_merging(fixtures, cx);
    stage.press(Role::Popup, "More", cx);
    stage.press(Role::Text, "Merge…", cx);
    stage
}

/// Types `text` into the finder's field and waits out the pause.
pub(super) fn type_name(stage: &mut PersonStage, text: &str, cx: &mut TestAppContext) {
    stage.window.type_text(text);
    cx.executor().advance_clock(PAUSE);
    stage.settle(cx);
}

/// The row of a found person, as a reader names it.
pub(super) fn found_row(name: &str) -> String {
    format!("{name}, Albums, Works")
}

/// The sheet with `Composer 01` picked from what `Composer 0` finds.
pub(super) fn open_picked(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> PersonStage {
    let mut stage = open_merge(fixtures, cx);
    type_name(&mut stage, "Composer 0", cx);
    stage.press(Role::Button, &found_row("Composer 01"), cx);
    stage
}

/// The sheet's question about merging the page's person with `Composer 01`.
pub(super) fn open_question(fixtures: FakePeopleFixtures, cx: &mut TestAppContext) -> PersonStage {
    let mut stage = open_picked(fixtures, cx);
    stage.press(Role::Button, "Merge…", cx);
    stage
}

pub(super) fn shows(stage: &mut PersonStage, words: &str) -> bool {
    stage.words().iter().any(|painted| painted == words)
}

/// What the one control of `role` named `name` says of itself.
pub(super) fn semantics(stage: &mut PersonStage, role: Role, name: &str) -> Semantics {
    let painted = stage.window.painted_semantics();
    let mut found = painted
        .into_iter()
        .map(|(semantics, _)| semantics)
        .filter(|semantics| semantics.role == role && semantics.label.as_deref() == Some(name));
    let semantics = found.next().unwrap_or_else(|| panic!("no {name} is painted"));
    assert!(found.next().is_none(), "more than one {name} is painted");
    semantics
}
