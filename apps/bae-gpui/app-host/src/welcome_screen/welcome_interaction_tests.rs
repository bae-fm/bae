use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeLibraryState, BridgeOpenError};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::diagnostic(category, detail)
}

async fn welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

/// A device whose active library can't be read, so the launch shows the welcome with every
/// library listed.
fn unreadable_then(library: FakeLibrary) -> FakeBridgeHost {
    let mut broken = FakeLibrary::new("broken");
    broken.library.name = Some("Broken".into());
    broken.library.state = BridgeLibraryState::Unreadable {
        error: diagnostic(BridgeErrorCategory::Internal, "The fixture cannot read it"),
    };
    let mut host = FakeBridgeHost::empty_device();
    host.libraries = vec![Arc::new(broken), Arc::new(library)];
    host
}

fn calls(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls();
    calls.iter().filter(|call| call.name == name).map(|call| format!("{call:?}")).collect()
}

fn texts(app: &mut FakeApp) -> Vec<String> {
    app.window.painted_texts().into_iter().map(|(text, _)| text).collect()
}

fn open_name_step(app: &mut FakeApp) {
    app.interaction(
        WorkBudget::discrete("Create a new library").allow_draws(3, "The field takes the focus"),
        |window| window.click("welcome-create"),
    );
}

#[gpui::test]
async fn create_new_library_asks_for_a_name(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    open_name_step(&mut app);
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_some());
    assert!(app.window.visual.debug_bounds("welcome-create").is_none());
    // Create stays off while the name is blank.
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    assert!(calls(&app, "create_library").is_empty());
    app.finish();
}

#[gpui::test]
async fn cancel_creation_returns_to_welcome(_cx: &mut TestAppContext) {
    let mut app = welcome(FakeBridgeHost::empty_device()).await;
    open_name_step(&mut app);
    app.interaction(
        WorkBudget::discrete("Cancel library creation")
            .allow_draws(3, "The home draws its logo again when it comes back"),
        |window| window.click("welcome-cancel"),
    );
    assert!(app.window.visual.debug_bounds("welcome-create").is_some());
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_none());
    app.finish();
}

#[gpui::test]
async fn create_opens_the_new_library(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = welcome(host).await;
    open_name_step(&mut app);
    app.interaction(
        WorkBudget::discrete("Type the creator's name")
            .allow_draws(10, "Each typed character draws the field"),
        |window| window.type_text("Nora"),
    );
    app.interaction(
        WorkBudget::discrete("Create the library")
            .allow_draws(8, "The create and the open each show their steps"),
        |window| window.click("welcome-create-confirm"),
    );
    assert!(calls(&app, "create_library")[0].contains("Nora, "));
    assert!(app.window.visual.debug_bounds("welcome-create-title").is_none());
    assert!(app.window.visual.debug_bounds("welcome-create").is_none());
    app.finish();
}

#[gpui::test]
async fn clicking_a_library_opens_it(_cx: &mut TestAppContext) {
    let mut app = welcome(unreadable_then(FakeLibrary::new("library-2"))).await;
    app.interaction(
        WorkBudget::discrete("Open a listed library")
            .allow_draws(8, "The open shows its steps before the library"),
        |window| window.click("open-library-library-2"),
    );
    assert_eq!(calls(&app, "open_library").len(), 1);
    assert!(app.window.visual.debug_bounds("open-library-library-2").is_none());
    app.finish();
}

#[gpui::test]
async fn unreadable_name_and_state_show_under_the_name(_cx: &mut TestAppContext) {
    let mut unnamed = FakeLibrary::new("unnamed-library");
    unnamed.library.name = None;
    unnamed.library.state = BridgeLibraryState::NameUnreadable;
    let mut app = welcome(unreadable_then(unnamed)).await;
    let texts = texts(&mut app);
    assert!(texts.iter().any(|text| text == "unnamed-library"), "{texts:?}");
    assert!(texts.iter().any(|text| text.starts_with("Something went wrong")), "{texts:?}");
    assert!(app.window.visual.debug_bounds("open-library-unnamed-library").is_none());
    assert_eq!(calls(&app, "list_libraries").len(), 2);
    assert!(calls(&app, "library_standing").is_empty());
    app.finish();
}

#[gpui::test]
async fn failed_open_details_names_the_damaged_object(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("damaged-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Database, "object 12ab is damaged"),
    });
    let mut app = welcome(FakeBridgeHost::with_library(library)).await;
    app.interaction(
        WorkBudget::discrete("Show why the library did not open")
            .allow_draws(3, "The alert draws its bundled icon when the image decoder delivers it"),
        |window| window.click("library-details"),
    );
    app.window.click("alert-copy");
    let copied = app.window.visual.read_from_clipboard().and_then(|item| item.text());
    assert!(copied.is_some_and(|text| text.contains("object 12ab is damaged")));
    app.finish();
}

#[gpui::test]
async fn retrying_opens_the_busy_library(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("busy-library");
    library.open = Err(BridgeOpenError::Failed {
        error: diagnostic(BridgeErrorCategory::Network, "The fixture is busy"),
    });
    let mut app = welcome(FakeBridgeHost::with_library(library)).await;
    app.interaction(
        WorkBudget::discrete("Retry opening a library")
            .allow_draws(8, "The app shows finding and opening before the retry result"),
        |window| window.click("retry-library"),
    );
    assert_eq!(calls(&app, "open_library").len(), 2);
    assert!(app.window.visual.debug_bounds("retry-library").is_some());
    app.finish();
}
