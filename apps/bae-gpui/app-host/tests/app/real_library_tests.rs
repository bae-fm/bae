use std::{
    io::{self, Write},
    time::Duration,
};

use bae_gpui::{open_window_with_host, RootView};
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
};
use bae_gpui_fixtures::RealLibraryFixture;
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{QuitMode, TestAppContext, VisualTestContext, WindowAppearance};

fn report_step(step: &str) {
    // Write directly to stderr so Bazel sees the step even if it kills the test.
    writeln!(io::stderr(), "Real library smoke test: {step}")
        .expect("write the test step to stderr");
}

#[gpui::test]
async fn real_library_settles_with_its_first_profile(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    report_step("Prepare the fixture");
    let fixture = RealLibraryFixture::empty().await.expect("prepare the real library");
    report_step("Open the window");
    let settings = crate::settings_directory();
    let window = cx
        .update(|cx| {
            cx.set_quit_mode(QuitMode::Explicit);
            cx.set_reduce_motion(true);
            open_window_with_host(
                cx,
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
                MessageBugs::new(|detail| panic!("{detail}")),
                fixture.host.clone(),
                BrowseSortPreferences::new(settings.path()),
                std::rc::Rc::new(|_| {}),
                ThisComputer {
                    name: "Test computer".into(),
                    scanner_camera: std::rc::Rc::new(|| {
                        panic!("no test of a real library scans a code")
                    }),
                    now: std::rc::Rc::new(std::time::SystemTime::now),
                },
            )
        })
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));

    report_step("Watch for the first profile");
    let root = window.entity(cx).unwrap();
    let profile_ready = loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        let (sent, received) = async_channel::bounded(1);
        let mut sent = Some(sent);
        let watching = cx
            .update(|cx| {
                RootView::smoke_watch_profile(&root, cx, move |line, _| {
                    if let Some(sent) = sent.take_if(|_| line != "No name") {
                        sent.try_send(line).expect("The test receives the profile line");
                    }
                })
            })
            .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));
        if watching {
            break received;
        }
        notified.await;
    };

    let line = profile_ready
        .recv()
        .await
        .unwrap_or_else(|error| panic!("The profile watch ended: {error}\n{}", fixture.log_tail()));
    let (core_work, undelivered) =
        root.read_with(cx, |root, _| root.smoke_work_counts()).unwrap_or_else(|| {
            panic!("The fixture closed before the profile check\n{}", fixture.log_tail())
        });
    assert_eq!(
        line,
        RealLibraryFixture::PROFILE,
        "Core work: {core_work}, undelivered live query changes: {undelivered}\n{}",
        fixture.log_tail()
    );
    eprintln!("The profile appeared with {core_work} core work and {undelivered} undelivered live query changes.");
    report_step("Wait for the first reads");
    root.read_with(cx, |root, _| root.smoke_first_reads_settled())
        .unwrap_or_else(|| {
            panic!("The fixture closed before its first reads settled\n{}", fixture.log_tail())
        })
        .await;
    assert_eq!(root.read_with(cx, |root, _| root.unanswered_reads()), 0, "{}", fixture.log_tail());

    report_step("Close the window");
    let (sent, received) = async_channel::bounded(1);
    let _closed = cx.update(|cx| {
        cx.on_window_closed(move |_, id| {
            if id == window.window_id() {
                sent.try_send(()).expect("the test receives the window close signal");
            }
        })
    });
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.simulate_keystrokes("ctrl-w");
    received.recv().await.expect("the real window closed");
}
