use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LocalizedFailure, StatusTone},
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeFolderLabel,
    BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::S3KeyLine;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiRow, RowText, RowValue};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::web_links::WebLinkError;
use bae_gpui_settings_window::{CloudHomeKey, GpuiCloudHome, OpenPage};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{div, px, IntoElement, ParentElement, Styled, Task, TestAppContext};

use crate::{
    notices_rows_steps::{close, stage, theme, Asked},
    test_strings::english,
    FakeApp,
};

const FOLDER_PAGE: &str = "https://www.dropbox.com/home/Music";
const ACCOUNT: &str = "mara.quill@example.com";

/// A folder's page opens with a press and a release, and its answer draws once
/// more.
fn open_budget() -> WorkBudget {
    WorkBudget::discrete("Open the folder in the browser")
        .allow_draws(3, "the opener's answer draws once more")
}

fn folder(web_url: &str) -> Option<BridgeFolderLabel> {
    Some(BridgeFolderLabel { name: "Music".into(), web_url: web_url.into() })
}

fn dropbox(folder_label: Option<BridgeFolderLabel>) -> BridgeStorageLocation {
    BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "fixture-space".into() },
        account_label: Some(ACCOUNT.into()),
        folder_label,
    }
}

fn s3(endpoint: Option<&str>) -> BridgeStorageLocation {
    BridgeStorageLocation::S3 {
        bucket: "my-bucket".into(),
        region: "us-east-1".into(),
        endpoint: endpoint.map(str::to_owned),
        profile: None,
    }
}

/// The addresses the section asked its opener for.
type Opened = Rc<RefCell<Vec<String>>>;

/// An opener that records each address and answers at once: that the browser
/// did not start while `refuses` holds.
fn opener(opened: &Opened, refuses: &Rc<Cell<bool>>) -> OpenPage {
    let (opened, refuses) = (opened.clone(), refuses.clone());
    Rc::new(move |url, _, _| {
        opened.borrow_mut().push(url.to_string());
        Task::ready(if refuses.get() { Err(WebLinkError::Failed) } else { Ok(()) })
    })
}

/// Makes the line after the last key call, afresh for each draw.
type MakeLine = Box<dyn Fn() -> S3KeyLine>;

/// What a caller passes to its cloud home, and what the section asked of it.
#[derive(Clone)]
struct Caller {
    location: BridgeStorageLocation,
    /// The line after the last key call, until the person dismisses it.
    line: Rc<RefCell<Option<MakeLine>>>,
    asked: Asked,
    /// The title and line of the failure whose causes the person opened.
    causes: Rc<RefCell<Vec<(String, String)>>>,
    bugs: Arc<RecordingBugReporter>,
    open_page: OpenPage,
}

impl Caller {
    fn new(location: BridgeStorageLocation) -> Self {
        Self {
            location,
            line: Rc::default(),
            asked: Asked::default(),
            causes: Rc::default(),
            bugs: Arc::default(),
            open_page: opener(&Opened::default(), &Rc::default()),
        }
    }

    /// A window of this caller's cloud home, with the access key on S3.
    async fn show(&self, app: &FakeApp) -> HarnessWindow {
        let caller = self.clone();
        let strings = english();
        stage(app, move |window, cx| {
            let key = matches!(caller.location, BridgeStorageLocation::S3 { .. }).then(|| {
                let (line, causes) = (caller.line.clone(), caller.causes.clone());
                let dismiss = caller.asked.press("dismiss");
                let after_call = line.borrow().as_ref().map(|make| make());
                CloudHomeKey {
                    id: "AKIA4EXAMPLEOLD".into(),
                    line: after_call,
                    replace: Rc::new(caller.asked.press("replace")),
                    dismiss_line: Rc::new(move |window, cx| {
                        dismiss(window, cx);
                        line.take();
                        window.refresh();
                    }),
                    open_causes: Rc::new(move |title, error, _, _| {
                        causes.borrow_mut().push((title.to_string(), error.line.clone()));
                    }),
                }
            });
            let section = GpuiCloudHome {
                id: "cloud-home".into(),
                location: caller.location.clone(),
                key,
                bugs: caller.bugs.clone(),
                open_page: caller.open_page.clone(),
            };
            div()
                .w(px(600.))
                .child(section.element(theme(), &strings, window, cx))
                .into_any_element()
        })
        .await
    }
}

/// The words the window paints, in the order it paints them.
fn words(window: &mut HarnessWindow) -> Vec<String> {
    window.painted_texts().into_iter().map(|(text, _)| text).collect()
}

#[gpui::test]
async fn a_failed_open_shows_under_the_button_until_the_next_try(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let (opened, refuses) = (Opened::default(), Rc::new(Cell::new(true)));
    let mut caller = Caller::new(dropbox(folder(FOLDER_PAGE)));
    caller.open_page = opener(&opened, &refuses);
    let mut window = caller.show(&app).await;
    let failure = WebLinkError::Failed.message(&english()).into_owned();

    counter.take();
    window.click("cloud-home-open-browser");
    app.cx.run_until_parked();
    open_budget().check(&counter.take()).unwrap();
    let shown = words(&mut window);
    assert_eq!(shown[shown.len() - 2..], ["Open in browser".to_owned(), failure.clone()]);

    refuses.set(false);
    counter.take();
    window.click("cloud-home-open-browser");
    app.cx.run_until_parked();
    open_budget().check(&counter.take()).unwrap();
    assert!(!words(&mut window).contains(&failure));
    assert_eq!(*opened.borrow(), [FOLDER_PAGE, FOLDER_PAGE]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn a_press_during_an_open_starts_no_second_one(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let opened = Opened::default();
    let asked = opened.clone();
    let (answer, answered) = async_channel::bounded(1);
    let mut caller = Caller::new(dropbox(folder(FOLDER_PAGE)));
    caller.open_page = Rc::new(move |url, _, cx| {
        asked.borrow_mut().push(url.to_string());
        let answered = answered.clone();
        cx.spawn(async move |_| answered.recv().await.expect("the test answers the open"))
    });
    let mut window = caller.show(&app).await;

    for _ in 0..2 {
        counter.take();
        window.click("cloud-home-open-browser");
        app.cx.run_until_parked();
        open_budget().check(&counter.take()).unwrap();
    }
    assert_eq!(*opened.borrow(), [FOLDER_PAGE]);
    answer.send_blocking(Ok(())).unwrap();
    app.cx.run_until_parked();
    window.click("cloud-home-open-browser");
    app.cx.run_until_parked();
    assert_eq!(*opened.borrow(), [FOLDER_PAGE, FOLDER_PAGE]);
    answer.send_blocking(Ok(())).unwrap();
    app.cx.run_until_parked();
    close(window);
    app.finish();
}

/// Show the location's cloud home and read its rows under the provider's.
async fn check_rows(location: BridgeStorageLocation, provider: &str, rows: &[&str]) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = Caller::new(location).show(&app).await;
    let wanted = [&["Cloud home", "Provider", provider][..], rows].concat();
    assert_eq!(words(&mut window), wanted);
    close(window);
    app.finish();
}

#[gpui::test]
async fn s3_with_an_endpoint_shows_its_rows(_cx: &mut TestAppContext) {
    let rows = [
        "Endpoint",
        "https://s3.home.lan",
        "Region",
        "us-east-1",
        "Bucket",
        "my-bucket",
        "Access key ID",
        "AKIA4EXAMPLEOLD",
        "Replace key…",
    ];
    check_rows(s3(Some("https://s3.home.lan")), "S3-compatible", &rows).await;
}

#[gpui::test]
async fn s3_without_an_endpoint_shows_its_rows(_cx: &mut TestAppContext) {
    let rows = [
        "Region",
        "us-east-1",
        "Bucket",
        "my-bucket",
        "Access key ID",
        "AKIA4EXAMPLEOLD",
        "Replace key…",
    ];
    check_rows(s3(None), "S3-compatible", &rows).await;
}

#[gpui::test]
async fn a_dropbox_folder_shows_its_rows(_cx: &mut TestAppContext) {
    let rows = ["Account", ACCOUNT, "Folder", "Music", "Open in browser"];
    check_rows(dropbox(folder(FOLDER_PAGE)), "Dropbox", &rows).await;
}

#[gpui::test]
async fn dropbox_with_no_known_folder_shows_its_account(_cx: &mut TestAppContext) {
    check_rows(dropbox(None), "Dropbox", &["Account", ACCOUNT]).await;
}

#[gpui::test]
async fn a_onedrive_folder_shows_its_rows(_cx: &mut TestAppContext) {
    let location = BridgeStorageLocation::OneDrive {
        drive_id: "fixture-drive".into(),
        folder_id: "fixture-folder".into(),
        account_label: Some(ACCOUNT.into()),
        folder_label: folder("https://onedrive.live.com/Music"),
    };
    let rows = ["Account", ACCOUNT, "Folder", "Music", "Open in browser"];
    check_rows(location, "OneDrive", &rows).await;
}

#[gpui::test]
async fn icloud_shows_its_provider_alone(_cx: &mut TestAppContext) {
    let location = BridgeStorageLocation::CloudKit {
        container: "fixture-container".into(),
        owner: "fixture-owner".into(),
        zone: "fixture-zone".into(),
    };
    check_rows(location, "iCloud", &[]).await;
}

#[gpui::test]
async fn replace_key_runs_its_action_once(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let caller = Caller::new(s3(None));
    let mut window = caller.show(&app).await;

    counter.take();
    window.click("cloud-home-replace-key");
    app.cx.run_until_parked();
    WorkBudget::discrete("Replace the key").check(&counter.take()).unwrap();
    assert_eq!(caller.asked.take(), ["replace"]);
    close(window);
    app.finish();
}

const SAVED: &str = "Saved the new S3 key.";

/// Show the line of a saved key, read the notice it draws, and dismiss it.
async fn check_saved_key(old_key: Option<&str>, notice: &[&str]) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let caller = Caller::new(s3(None));
    let old_key = old_key.map(str::to_owned);
    caller.line.replace(Some(Box::new(move || S3KeyLine::Saved { old_key: old_key.clone() })));
    let mut window = caller.show(&app).await;
    let shown = words(&mut window);
    let replace = shown.iter().position(|word| word == "Replace key…").unwrap();
    assert_eq!(shown[replace + 1..], *notice);

    counter.take();
    window.click("cloud-home-line-dismiss");
    app.cx.run_until_parked();
    WorkBudget::discrete("Dismiss the key's line").check(&counter.take()).unwrap();
    assert_eq!(caller.asked.take(), ["dismiss"]);
    assert_eq!(words(&mut window).last().unwrap(), "Replace key…");
    close(window);
    app.finish();
}

#[gpui::test]
async fn a_saved_key_names_the_old_key_until_dismissed(_cx: &mut TestAppContext) {
    let advice = "Delete the old key, AKIA4EXAMPLEOLD, in your S3 provider’s console.";
    check_saved_key(Some("AKIA4EXAMPLEOLD"), &[SAVED, advice]).await;
}

#[gpui::test]
async fn a_saved_key_with_no_old_key_shows_until_dismissed(_cx: &mut TestAppContext) {
    check_saved_key(None, &[SAVED]).await;
}

#[gpui::test]
async fn a_refused_key_shows_its_line_and_opens_its_causes(_cx: &mut TestAppContext) {
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure");
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let line = failure.display_error(&english()).unwrap().line;
    let title = "Could not use this key";
    let caller = Caller::new(s3(None));
    caller.line.replace(Some(Box::new(move || S3KeyLine::Failed(failure.clone()))));
    let mut window = caller.show(&app).await;
    let shown = words(&mut window);
    assert!(shown.contains(&title.to_owned()) && shown.contains(&line), "{shown:?}");

    counter.take();
    window.click("cloud-home-line-details");
    app.cx.run_until_parked();
    WorkBudget::discrete("Open the key failure's causes").check(&counter.take()).unwrap();
    assert_eq!(*caller.causes.borrow(), [(title.to_owned(), line)]);
    assert!(caller.asked.take().is_empty());
    close(window);
    app.finish();
}

#[gpui::test]
async fn an_address_that_does_not_parse_reports_a_bug(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let opened = Opened::default();
    let mut caller = Caller::new(dropbox(folder("mara.quill's folder")));
    caller.open_page = opener(&opened, &Rc::default());
    let mut window = caller.show(&app).await;

    counter.take();
    window.click("cloud-home-open-browser");
    app.cx.run_until_parked();
    WorkBudget::discrete("Open a broken address").check(&counter.take()).unwrap();
    assert!(opened.borrow().is_empty());
    let reports = caller.bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(!reports[0].1.contains("mara.quill"), "{reports:?}");
    let internal = BridgeErrorCategory::Internal.text(&english());
    assert_eq!(words(&mut window).last(), Some(&internal));
    close(window);
    app.finish();
}

#[gpui::test]
async fn an_address_that_no_browser_may_open_reports_a_bug(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let mut caller = Caller::new(dropbox(folder("file:///mara.quill")));
    caller.open_page = Rc::new(|_, _, _| Task::ready(Err(WebLinkError::Refused)));
    let mut window = caller.show(&app).await;

    counter.take();
    window.click("cloud-home-open-browser");
    app.cx.run_until_parked();
    open_budget().check(&counter.take()).unwrap();
    let reports = caller.bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(!reports[0].1.contains("mara.quill"), "{reports:?}");
    let internal = BridgeErrorCategory::Internal.text(&english());
    assert_eq!(words(&mut window).last(), Some(&internal));
    close(window);
    app.finish();
}

#[gpui::test]
async fn the_provider_rows_fit_a_box_with_other_rows(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let strings = english();
    let location = dropbox(folder(FOLDER_PAGE));
    let mut window = stage(&app, move |window, cx| {
        let mut status = GpuiRow::new("Status");
        status.value = Some(RowValue::Line(RowText {
            text: "Synced".into(),
            tone: Some(StatusTone::Success),
        }));
        let mut rows = vec![BoxRow::Row(Box::new(status))];
        rows.extend(GpuiCloudHome::provider_rows(&location, &strings));
        GpuiBox { rows, empty: None }.element(theme(), &strings, window, cx).into_any_element()
    })
    .await;

    let wanted = ["Status", "Synced", "Provider", "Dropbox", "Account", ACCOUNT, "Folder", "Music"];
    assert_eq!(words(&mut window), wanted);
    close(window);
    app.finish();
}
