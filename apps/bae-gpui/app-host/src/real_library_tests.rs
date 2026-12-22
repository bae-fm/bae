use std::time::Duration;

use bae_gpui::open_window_with_host;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
};
use bae_gpui_fixtures::RealLibraryFixture;
use gpui::{QuitMode, TestAppContext, VisualTestContext, WindowAppearance};

#[gpui::test]
async fn real_library_settles_with_its_first_profile(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let fixture = RealLibraryFixture::empty().await.expect("prepare the real library");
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
            )
        })
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", fixture.log_tail()));

    let root = window.entity(cx).unwrap();
    let profile = loop {
        let notified = root.next_notification(Duration::ZERO, cx);
        match root.read_with(cx, |root, _| root.smoke_profile()) {
            Ok(Some(profile)) => break profile,
            Ok(None) => notified.await,
            Err(error) => panic!("{error}\n{}", fixture.log_tail()),
        }
    };

    loop {
        let notified = profile.next_notification(Duration::ZERO, cx);
        let line = cx.read(|cx| profile.read(cx).line(cx));
        if line == RealLibraryFixture::PROFILE {
            loop {
                let (reads, work, wait) = root.read_with(cx, |root, _| {
                    (
                        root.unanswered_reads(),
                        root.smoke_work_counts(),
                        root.smoke_wait_for_screen_work(),
                    )
                });
                if (reads, work) == (0, Some((0, 0))) {
                    break;
                }
                wait.unwrap_or_else(|| panic!("The fixture closed.\n{}", fixture.log_tail())).await;
            }
            break;
        }
        assert_eq!(line, "No name", "{}", fixture.log_tail());
        notified.await;
    }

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
