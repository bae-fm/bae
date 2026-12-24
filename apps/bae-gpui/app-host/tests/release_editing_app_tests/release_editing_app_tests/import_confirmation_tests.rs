//! The banners above an import: what the library holds and why the import failed.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, theme::ThemeSpace, BridgeCandidateImportStatus, BridgeError,
    BridgeErrorCategory, BridgeLibraryAlbumLinks, BridgeLibraryAlbumMatch, BridgeLibraryStatus,
};
use bae_gpui_bae_kit_views::focus;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_import_confirmation::{ImportBannersFocus, ImportConfirmationBanners};
use bae_gpui_work_budgets::import_banner_press;
use gpui::{div, px, AppContext, IntoElement, ParentElement, Styled, TestAppContext};

use crate::{
    stage::{close, stacked, theme},
    test_strings::english,
    FakeApp,
};

const HELD: &str = "This release is already in your library";
const ALBUM_HELD: &str = "Another release of this album is in your library";

/// What the banners show: none of it by default.
#[derive(Clone, Default)]
struct Shown {
    library_status: Option<BridgeLibraryStatus>,
    import_status: Option<BridgeCandidateImportStatus>,
    error: Option<&'static str>,
    failure: Option<BridgeError>,
    can_edit: bool,
}

struct Banners {
    app: FakeApp,
    window: HarnessWindow,
    /// What the presses asked for: `retry`, or the album to view.
    asked: Rc<RefCell<Vec<String>>>,
}

impl Banners {
    async fn open(shown: Shown) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let asked: Rc<RefCell<Vec<String>>> = Rc::default();
        let strings = app.cx.update(|cx| cx.new(|_| english()));
        let drawn = asked.clone();
        let (window, _) = stacked(&app, move |stack, window, cx| {
            let focus = ImportBannersFocus {
                view: focus::kept_focus("view-focus", window, cx),
                retry: focus::kept_focus("retry-focus", window, cx),
                details: focus::kept_focus("details-focus", window, cx),
                error_details: focus::kept_focus("error-details-focus", window, cx),
            };
            let (retried, viewed) = (drawn.clone(), drawn.clone());
            let banners = ImportConfirmationBanners {
                library_status: shown.library_status.clone(),
                import_status: shown.import_status.clone(),
                error: shown.error.map(|line| DisplayError::new(line.into())),
                failure: shown.failure.clone(),
                can_edit: shown.can_edit,
                retry: Rc::new(move |_, _| retried.borrow_mut().push("retry".into())),
                view_in_library: Rc::new(move |album, _, _| viewed.borrow_mut().push(album.into())),
                theme: theme(),
            };
            div()
                .w(px(600.))
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED)
                .children(banners.elements(&focus, stack, &strings, cx))
                .into_any_element()
        })
        .await;
        app.settle().expect("the banners draw");
        Self { app, window, asked }
    }

    /// Click the control `id` names, whose work a press's budget bounds.
    fn click(&mut self, interaction: &'static str, id: &'static str) {
        let window = &mut self.window;
        self.app.counted(import_banner_press(interaction), |app| {
            window.click(id);
            app.settle().expect("the press is handled");
        });
    }

    fn shows(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted == words)
    }

    fn has(&mut self, id: &'static str) -> bool {
        self.window.visual.debug_bounds(id).is_some()
    }

    fn finish(self) {
        let Self { app, window, .. } = self;
        close(window);
        app.finish();
    }
}

fn album(id: &str, title: &str) -> BridgeLibraryAlbumMatch {
    BridgeLibraryAlbumMatch { album_id: id.into(), album_title: title.into() }
}

fn one() -> BridgeLibraryAlbumLinks {
    BridgeLibraryAlbumLinks::One { album: album("first", "Low Tide Hours") }
}

fn several() -> BridgeLibraryAlbumLinks {
    let albums = vec![album("first", "Low Tide Hours"), album("second", "Paper Lanterns")];
    BridgeLibraryAlbumLinks::Several { albums }
}

fn offline() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")
}

#[gpui::test]
async fn a_release_the_library_lacks_says_nothing(_cx: &mut TestAppContext) {
    let library_status = Some(BridgeLibraryStatus::NotHeld);
    let mut banners = Banners::open(Shown { library_status, ..Default::default() }).await;
    assert!(!banners.shows(HELD) && !banners.shows(ALBUM_HELD));
    assert!(!banners.has("import-view-in-library"));
    banners.finish();
}

/// One album in the library gives *View in library*, which views it.
async fn one_album_views_it(status: BridgeLibraryStatus, words: &str) {
    let library_status = Some(status);
    let mut banners = Banners::open(Shown { library_status, ..Default::default() }).await;
    assert!(banners.shows(words));
    banners.click("view_the_album", "import-view-in-library");
    assert_eq!(*banners.asked.borrow(), ["first"]);
    banners.finish();
}

#[gpui::test]
async fn one_album_with_this_release_views_it(_cx: &mut TestAppContext) {
    one_album_views_it(BridgeLibraryStatus::ReleaseHeld { albums: one() }, HELD).await;
}

#[gpui::test]
async fn one_album_with_another_release_views_it(_cx: &mut TestAppContext) {
    one_album_views_it(BridgeLibraryStatus::AlbumHeld { albums: one() }, ALBUM_HELD).await;
}

/// Several albums give a menu of their titles, which views the one picked.
async fn several_albums_open_a_menu_of_their_titles(status: BridgeLibraryStatus, words: &str) {
    let library_status = Some(status);
    let mut banners = Banners::open(Shown { library_status, ..Default::default() }).await;
    assert!(banners.shows(words));
    banners.click("open_the_albums", "import-view-in-library");
    assert!(banners.shows("Low Tide Hours") && banners.shows("Paper Lanterns"));
    assert!(banners.asked.borrow().is_empty());
    banners.click("view_the_second_album", "menu-line-1");
    assert_eq!(*banners.asked.borrow(), ["second"]);
    banners.finish();
}

#[gpui::test]
async fn several_albums_with_this_release_open_a_menu(_cx: &mut TestAppContext) {
    let status = BridgeLibraryStatus::ReleaseHeld { albums: several() };
    several_albums_open_a_menu_of_their_titles(status, HELD).await;
}

#[gpui::test]
async fn several_albums_with_another_release_open_a_menu(_cx: &mut TestAppContext) {
    let status = BridgeLibraryStatus::AlbumHeld { albums: several() };
    several_albums_open_a_menu_of_their_titles(status, ALBUM_HELD).await;
}

/// A stored failure shows before the failure of the run that goes on, and the pane's own error
/// shows beside it.
#[gpui::test]
async fn a_stored_failure_shows_before_the_runs_beside_the_panes(_cx: &mut TestAppContext) {
    let run = BridgeCandidateImportStatus::Error {
        error: BridgeError::diagnostic(BridgeErrorCategory::Config, "settings"),
    };
    let shown = Shown {
        import_status: Some(run.clone()),
        failure: Some(offline()),
        error: Some("Couldn't save the edit"),
        can_edit: true,
        ..Default::default()
    };
    let mut banners = Banners::open(shown).await;

    assert!(banners.shows("Couldn't save the edit"));
    assert!(banners.has("import-retry"));
    banners.click("retry_the_failed_import", "import-retry");
    assert_eq!(*banners.asked.borrow(), ["retry"]);
    banners.finish();

    let mut running = Banners::open(Shown { import_status: Some(run), ..Default::default() }).await;
    assert!(!running.has("import-retry"), "the run's failure has no Retry");
    running.finish();
}

/// *Retry* is off while the person can't edit.
#[gpui::test]
async fn retry_is_off_while_the_person_cannot_edit(_cx: &mut TestAppContext) {
    let shown = Shown { failure: Some(offline()), can_edit: false, ..Default::default() };
    let mut banners = Banners::open(shown).await;

    banners.click("press_the_off_retry", "import-retry");

    assert!(banners.asked.borrow().is_empty());
    banners.finish();
}
