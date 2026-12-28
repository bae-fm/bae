//! A candidate's cover picker shows the gallery core's read returns for the picture the person
//! focused, and says when the lookup of the catalogs' pictures failed.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverKey, BridgeError, BridgeErrorCategory,
};
use bae_gpui_bae_kit_services::ImportPictureReads;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportPictures, FakeImporter, OwedAnswers};
use bae_gpui_services::{
    cover_gallery_state::{CoverGalleryOwner, CoverGalleryState},
    importer::Importer,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

const KEY: &[u8] = b"candidate";

fn gallery() -> BridgeCoverGallery {
    BridgeCoverGallery {
        catalog_linked: true,
        groups: Vec::new(),
        shows_strip: false,
        keeps_discogs_line: false,
        shown: None,
    }
}

#[gpui::test]
fn a_focused_picture_is_read_and_a_failed_lookup_is_stated(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let pictures = Rc::new(FakeImportPictures::new(line.clone()));
    let importer = FakeImporter::new(line.clone());
    importer
        .failures
        .lock()
        .unwrap()
        .push_back(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline"));
    let reads = pictures.clone();
    let owner = CoverGalleryOwner::Candidate {
        key: KEY.to_vec(),
        open: Rc::new(move |request| reads.cover_gallery(request)),
    };
    let strings = cx.update(|cx| crate::test_strings::english().into_entity(cx));
    let state = cx.new(|cx| {
        CoverGalleryState::new(
            owner,
            None,
            move || Box::pin(importer.clone().refresh_candidate_covers(KEY.to_vec())),
            strings,
            count.clone(),
            |error| panic!("{error}"),
            |bug| panic!("{bug}"),
            cx,
        )
    });
    let request = |focus| BridgeCoverGalleryRequest { candidate_key: KEY.to_vec(), focus };
    pictures.galleries.answer(request(None), Some(gallery()));
    settling.wait(cx, |_| count.value()).unwrap();

    state.read_with(cx, |state, _| {
        assert!(state.content().is_some_and(|content| content.catalog_linked));
        assert!(!state.is_refreshing());
        assert!(state.failure().unwrap().line.starts_with("Failed to load covers: "));
    });

    let focused = BridgeCoverKey::File { file_id: "front".into() };
    state.update(cx, |state, cx| state.focus(focused.clone(), cx));
    pictures.galleries.answer(request(Some(focused)), None);
    settling.wait(cx, |_| count.value()).unwrap();

    state.read_with(cx, |state, _| {
        assert!(state.content().is_none());
        assert_eq!(state.read_failure().unwrap().line, "This release is no longer in the library.");
    });
}

#[gpui::test]
fn an_internal_error_of_the_read_or_the_lookup_is_reported_as_a_bug(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let pictures = Rc::new(FakeImportPictures::new(line.clone()));
    let importer = FakeImporter::new(line.clone());
    importer.failures.lock().unwrap().push_back(BridgeError::internal("the lookup broke"));
    let reads = pictures.clone();
    let owner = CoverGalleryOwner::Candidate {
        key: KEY.to_vec(),
        open: Rc::new(move |request| reads.cover_gallery(request)),
    };
    let strings = cx.update(|cx| crate::test_strings::english().into_entity(cx));
    let bugs: Rc<RefCell<Vec<String>>> = Rc::default();
    let reported = bugs.clone();
    let _state = cx.new(|cx| {
        CoverGalleryState::new(
            owner,
            None,
            move || Box::pin(importer.clone().refresh_candidate_covers(KEY.to_vec())),
            strings,
            count.clone(),
            |error| panic!("{error}"),
            move |bug| reported.borrow_mut().push(bug.to_string()),
            cx,
        )
    });
    pictures.galleries.fail(BridgeError::internal("the read broke"));
    settling.wait(cx, |_| count.value()).unwrap();

    let bugs = bugs.borrow();
    assert_eq!(bugs.len(), 2, "{bugs:?}");
    for cause in ["the lookup broke", "the read broke"] {
        assert!(bugs.iter().any(|bug| bug.ends_with(cause)), "{bugs:?}");
    }
}
