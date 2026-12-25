//! An empty library opens, shows that it has no albums, and its first reads settle.

use bae_gpui_app_host::settings_directory;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_fixtures::RealLibraryFixture;
use gpui::TestAppContext;

use super::{close_window, open_app, report_step, settled_words};

#[gpui::test]
async fn real_library_settles_with_its_first_reads(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture = RealLibraryFixture::empty().await.expect("prepare the real library");
    report_step("Open the window");
    let settings = settings_directory();
    let window = open_app(cx, fixture.host.clone(), settings.path())
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));

    report_step("Watch for the empty library");
    let root = window.entity(cx).unwrap();
    let mut library = HarnessWindow::new(window.into(), cx);
    let words = settled_words(&root, &mut library, || fixture.log_tail(), cx).await;
    assert!(words.iter().any(|word| word == "No albums"), "{words:?}\n{}", fixture.log_tail());
    let (core_work, undelivered) =
        root.read_with(cx, |root, _| root.smoke_work_counts()).unwrap_or_else(|| {
            panic!("The fixture closed before the library check\n{}", fixture.log_tail())
        });
    eprintln!("The library appeared with {core_work} core work and {undelivered} undelivered live query changes.");
    report_step("Wait for the first reads");
    root.read_with(cx, |root, _| root.smoke_first_reads_settled())
        .unwrap_or_else(|| {
            panic!("The fixture closed before its first reads settled\n{}", fixture.log_tail())
        })
        .await;
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0, "{}", fixture.log_tail());

    close_window(cx, window).await;
}
