use std::io;

use gpui::{Modifiers, QuitMode, TestAppContext, VisualTestContext};

use super::*;

#[test]
fn launch_notice_names_the_edition_and_explains_uncertain_delivery() {
    let locales =
        LocalePreferences { languages: vec!["pl".into()], ..Default::default() }.resolve();
    let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
    let edition = NoticeCopy::from_error(&strings, &LaunchError::OtherEdition(Edition::Baeium));
    assert_eq!(edition.title.as_ref(), "Inna edycja jest otwarta");
    assert_eq!(edition.recovery.as_ref(), "Zamknij baeium, a potem ponownie otwórz tę edycję.");
    assert!(edition.cause.is_none());

    let error = LaunchError::Uncertain(io::Error::new(io::ErrorKind::TimedOut, "reply timed out"));
    let uncertain = NoticeCopy::from_error(&strings, &error);
    assert_eq!(uncertain.title.as_ref(), "Nie potwierdzono otwarcia");
    assert_eq!(uncertain.cause.as_deref(), Some("reply timed out"));
    assert_eq!(
        uncertain.recovery.as_ref(),
        "Zanim spróbujesz ponownie, sprawdź, czy okno odtwarzacza pojawiło się na pierwszym planie."
    );
}

async fn open_test_notice(cx: &mut TestAppContext) -> VisualTestContext {
    let locales = LocalePreferences::default().resolve();
    let strings = Strings::new(locales, MessageBugs::new(|detail| panic!("{detail}")));
    let error = LaunchError::Handoff(io::Error::other("Reply timed out"));
    let copy = NoticeCopy::from_error(&strings, &error);
    let window = cx
        .update(|cx| {
            cx.set_quit_mode(QuitMode::Explicit);
            open_notice(cx, Edition::Bae, copy, GpuiAppearance::default(), false)
        })
        .await
        .unwrap();
    VisualTestContext::from_window(window.into(), cx)
}

fn click(cx: &mut VisualTestContext, control: &'static str) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let position = cx.debug_bounds(control).expect("the control is visible").center();
    cx.simulate_click(position, Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
async fn launch_details_reveals_the_causes(cx: &mut TestAppContext) {
    let mut notice = open_test_notice(cx).await;
    notice.update(|window, cx| window.draw(cx).clear(cx));
    assert!(notice.debug_bounds("alert-causes").is_none());
    click(&mut notice, "launch-details");
    notice.update(|window, cx| window.draw(cx).clear(cx));
    assert!(notice.debug_bounds("alert-causes").is_some());
}

#[gpui::test]
async fn launch_copy_copies_the_causes(cx: &mut TestAppContext) {
    let mut notice = open_test_notice(cx).await;
    click(&mut notice, "launch-details");
    click(&mut notice, "alert-copy");
    assert_eq!(
        notice.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("Reply timed out")
    );
}

#[gpui::test]
async fn launch_close_dismisses_the_notice(cx: &mut TestAppContext) {
    let mut notice = open_test_notice(cx).await;
    click(&mut notice, "launch-close");
    assert!(cx.windows().is_empty());
}
