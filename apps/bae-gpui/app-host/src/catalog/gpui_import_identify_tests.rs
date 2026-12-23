//! Identification in the import pane: the way to the Discogs key, and the picked candidate's
//! cover.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::AccentChoice, BridgeAlbumLine, BridgeCandidateDraftSummary, BridgeCoverChoice,
    BridgeCoverImageSource, BridgeCoverSelection, BridgeImageRef, BridgeLibraryImageType,
    BridgePressingFacts, BridgePressingOffers, BridgeRawPressingEdit, BridgeRawReleaseEdit,
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_release_editing::FindOnlineDiscogsBar;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    import_stores::desktop_subscriptions_tests::Test,
    test_strings::english,
};

struct BarWindow {
    root: FocusHandle,
    navigation: Entity<SettingsNavigation>,
    ui: Entity<UiStore>,
    open_focus: FocusHandle,
    dismiss_focus: FocusHandle,
    shown_on: Rc<Cell<Option<SettingsPage>>>,
}

impl Render for BarWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let navigation = self.navigation.clone();
        let shown_on = self.shown_on.clone();
        let strings = english();
        let bar = FindOnlineDiscogsBar {
            open_focus: &self.open_focus,
            dismiss_focus: &self.dismiss_focus,
        }
        .element(
            self.navigation.clone(),
            self.ui.clone(),
            dark_theme(AccentChoice::Mint),
            &strings,
            Rc::new(move |_, cx| shown_on.set(Some(navigation.read(cx).selected_page()))),
            cx,
        );
        ViewWorkCounter::root(focus::window_root(div().size_full(), &self.root).child(bar), cx)
    }
}

#[gpui::test]
async fn opening_the_discogs_key_selects_the_import_pane_before_presentation(
    _cx: &mut TestAppContext,
) {
    let mut fixture = ComponentWindow::open(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let alert = cx.new(AppErrorAlert::new);
        BarWindow {
            root,
            navigation: cx.new(|_| SettingsNavigation::default()),
            ui: cx.new(|cx| UiStore::new(alert, cx)),
            open_focus: cx.focus_handle(),
            dismiss_focus: cx.focus_handle(),
            shown_on: Rc::default(),
        }
    })
    .await;

    fixture.input("Open the settings", |window| window.click("open-discogs-settings"));

    let shown_on = fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().shown_on.get());
    assert_eq!(shown_on, Some(SettingsPage::Import));
    fixture.finish();
}

fn cover() -> BridgeCoverChoice {
    BridgeCoverChoice {
        selection: BridgeCoverSelection::ReleaseImage { file_id: "front".into() },
        image: BridgeCoverImageSource::Library {
            image: BridgeImageRef {
                id: "front".into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            },
        },
    }
}

fn summary_with_cover() -> BridgeCandidateDraftSummary {
    BridgeCandidateDraftSummary {
        picked_library_status: None,
        metadata_draft: BridgeRawReleaseEdit {
            album_title: "Album Title".into(),
            album_person_assignments: Vec::new(),
            album_year: String::new(),
            pressing: BridgeRawPressingEdit {
                year: String::new(),
                labels: Vec::new(),
                barcodes: Vec::new(),
                facts: BridgePressingFacts {
                    area: None,
                    media: Vec::new(),
                    status: None,
                    packaging: None,
                    discogs_details: Vec::new(),
                },
                media_is_empty: true,
                discogs_details_are_empty: true,
            },
        },
        album_line: BridgeAlbumLine::TitleAlone { title: "Album Title".into() },
        pressing_offers: BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() },
        release_lines: None,
        metadata_draft_is_blank: false,
        metadata_provenance: None,
        release_link: None,
        cover: Some(cover()),
        has_cover_files: true,
        source_audio: None,
        track_count: 0,
        untitled_track_count: 0,
        records: None,
    }
}

#[gpui::test]
fn a_picked_candidate_shows_its_cover(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.summary.answer(key.to_vec(), Some(summary_with_cover()));
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    test.pane.read_with(cx, |pane, cx| {
        let summary = pane.shown(cx).unwrap().summary.read(cx).as_ref().unwrap();
        let shown = summary.cover.as_ref().unwrap();
        assert_eq!(shown.selection, cover().selection);
        assert_eq!(shown.image, cover().image);
    });
}
