//! The Mac's `ImportStore` cases that rest on a candidate's read and its pane. The case that a
//! read installs the folder is `a_new_candidate_shows_once_all_reads_returned`, of
//! `desktop_subscriptions_tests`.

use bae_gpui_bae_kit::{BridgeImportQueueSummary, BridgeMetadataPresentation};
use bae_gpui_services::{
    candidate_pane_state::{CandidateSearchState, FindOnlineSection, PaneMove},
    import_store::ImportStore,
};
use gpui::{AppContext, TestAppContext};

use super::{head, Pane, KEY};

const OTHER: &[u8] = b"other";

#[gpui::test]
fn re_read_replaces_candidate(cx: &mut TestAppContext) {
    let test = Pane::showing(cx);

    let mut renamed = head(BridgeMetadataPresentation::FindOnline);
    renamed.candidate.source_folder_name = "Renamed".into();
    renamed.candidate.skipped = true;
    test.reads.head.answer(KEY.to_vec(), Some(renamed));
    test.settle(cx);

    assert_eq!(test.presentation(cx), BridgeMetadataPresentation::FindOnline);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap().head.read(cx).as_ref().unwrap();
        assert_eq!(shown.candidate.source_folder_name, "Renamed");
        assert!(shown.candidate.skipped);
    });
}

#[gpui::test]
fn a_read_on_the_draft_moves_the_pane(cx: &mut TestAppContext) {
    let test = Pane::new(cx);
    test.select(Some(KEY), cx);
    test.answer(KEY, head(BridgeMetadataPresentation::FindOnline), cx);
    assert_eq!(test.presentation(cx), BridgeMetadataPresentation::FindOnline);

    test.reads.head.answer(KEY.to_vec(), Some(head(BridgeMetadataPresentation::Draft)));
    test.settle(cx);

    assert_eq!(test.presentation(cx), BridgeMetadataPresentation::Draft);
}

#[gpui::test]
fn the_pane_keeps_where_the_person_moved_it(cx: &mut TestAppContext) {
    let test = Pane::showing(cx);
    let typed = CandidateSearchState { artist: "Artist Name".into(), ..Default::default() };
    test.state(cx).update(cx, |state, cx| {
        state.move_pane(PaneMove::Open(FindOnlineSection::Search), cx);
        state.commit_search(typed.clone(), cx);
    });

    // Away and back before the other candidate's reads return.
    test.select(Some(OTHER), cx);
    test.select(Some(KEY), cx);
    test.answer(KEY, head(BridgeMetadataPresentation::Draft), cx);

    assert_eq!(test.presentation(cx), BridgeMetadataPresentation::FindOnline);
    test.state(cx).read_with(cx, |state, _| {
        assert_eq!(state.section(), FindOnlineSection::Search);
        assert_eq!(state.search(), &typed);
    });

    test.select(Some(OTHER), cx);
    test.answer(OTHER, head(BridgeMetadataPresentation::Draft), cx);
    test.select(Some(KEY), cx);
    test.answer(KEY, head(BridgeMetadataPresentation::Draft), cx);

    assert_eq!(test.presentation(cx), BridgeMetadataPresentation::Draft);
    test.state(cx).read_with(cx, |state, _| {
        assert_eq!(state.search(), &CandidateSearchState::default());
    });
}

/// Moves the pane to the draft and then online, over a read that opens on `opens_on`.
fn assert_pane_moves_land(opens_on: BridgeMetadataPresentation, cx: &mut TestAppContext) {
    let test = Pane::showing(cx);
    let state = test.state(cx);
    let stands = |cx: &TestAppContext| {
        state.read_with(cx, |state, _| (state.presentation(Some(opens_on)), state.section()))
    };

    state.update(cx, |state, cx| {
        state.move_pane(PaneMove::Open(FindOnlineSection::Search), cx);
        state.move_pane(PaneMove::Draft, cx);
    });
    assert_eq!(stands(cx), (BridgeMetadataPresentation::Draft, FindOnlineSection::Search));

    state.update(cx, |state, cx| state.move_pane(PaneMove::FindOnline, cx));
    assert_eq!(stands(cx), (BridgeMetadataPresentation::FindOnline, FindOnlineSection::Search));
}

mod a_pane_move_lands_the_same_whatever_the_read_opens_on {
    use super::*;

    #[gpui::test]
    fn the_draft(cx: &mut TestAppContext) {
        assert_pane_moves_land(BridgeMetadataPresentation::Draft, cx);
    }

    #[gpui::test]
    fn find_online(cx: &mut TestAppContext) {
        assert_pane_moves_land(BridgeMetadataPresentation::FindOnline, cx);
    }
}

#[gpui::test]
fn watched_folders_are_unknown_before_the_summary(cx: &mut TestAppContext) {
    let store = cx.new(|_| ImportStore::default());
    store.read_with(cx, |store, _| assert!(store.summary().is_none()));

    let summary = BridgeImportQueueSummary { has_watched_folders: false, has_groups: false };
    store.update(cx, |store, cx| store.apply_summary(summary, cx));

    store.read_with(cx, |store, _| {
        assert_eq!(store.summary().map(|summary| summary.has_watched_folders), Some(false));
    });
}
