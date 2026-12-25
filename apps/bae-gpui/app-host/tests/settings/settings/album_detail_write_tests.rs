use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, MouseButton, MouseUpEvent, PlatformInput, TestAppContext};

use super::Settings;

const WRITE: &str = "set_album_head_detail";

/// A write that a later choice replaced still reports its refusal.
#[gpui::test]
async fn replaced_refusal_reports_error(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.app.host.line.hold(WRITE);
    settings.window.click("settings-detail-more");
    settings.window.click("settings-detail-less");
    assert_eq!(settings.node_now("RadioButton", "Less")["aria"]["toggled"], "True");

    // The first write to return, the replaced one, is refused.
    settings.app.host.libraries[0].refuse_next_settings_write(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });
    settings.app.host.line.release(WRITE);
    settings.app.settle().expect("both writes return");

    assert_eq!(settings.writes(WRITE), ["More", "Less"]);
    assert!(settings.window.alert_message().is_some());
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.finish();
}

/// What the app counts as asked of core and not yet received.
fn unanswered(settings: &Settings) -> usize {
    let root = &settings.app.root;
    let count = root.read_with(&settings.app.cx, |root, _| root.unanswered_reads());
    count.expect("the main window is open")
}

/// Has core answer the Detail write that waits for it: core makes the change, sends the
/// settings' new value and returns from the write.
fn answer_write(settings: &mut Settings) {
    let line = settings.app.host.line.clone();
    assert!(line.hand_on(WRITE), "the write makes its change");
    settings.app.cx.run_until_parked();
    assert!(line.hand_on_next(), "core sends the settings' new value");
    settings.app.cx.run_until_parked();
    assert!(line.hand_on(WRITE), "the write returns");
    settings.app.cx.run_until_parked();
}

/// A choice counts from the press until its write waits for core. A later choice, which waits
/// for the same answer, counts no longer once it waits.
#[gpui::test]
async fn counts_from_the_press(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.app.host.line.hold(WRITE);
    settings.app.take_work();

    let more = settings.window.visual.debug_bounds("settings-detail-more");
    let at = more.expect("the pane draws More").center();
    settings.window.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    // Dispatched in one update, so that the count is read before the app runs the write.
    settings.window.visual.update(|window, cx| {
        let release = MouseUpEvent {
            position: at,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count: 1,
        };
        window.dispatch_event(PlatformInput::MouseUp(release), cx);
    });
    assert_eq!(unanswered(&settings), 1);
    settings.app.cx.run_until_parked();
    assert_eq!(unanswered(&settings), 0);
    assert_eq!(settings.writes(WRITE), ["More"]);

    settings.window.click("settings-detail-less");
    assert_eq!(unanswered(&settings), 0);
    assert_eq!(settings.writes(WRITE), ["More"]);

    settings.app.host.line.release(WRITE);
    answer_write(&mut settings);
    assert_eq!(settings.writes(WRITE), ["More", "Less"]);
    assert_eq!(unanswered(&settings), 0);

    answer_write(&mut settings);
    assert_eq!(unanswered(&settings), 0);
    assert_eq!(settings.node_now("RadioButton", "Less")["aria"]["toggled"], "True");

    let budget = WorkBudget::discrete("counts_from_the_press").allow_draws(
        6,
        "each choice's press and release, and the settings' new value from each write",
    );
    budget.check(&settings.app.take_work()).unwrap_or_else(|error| panic!("{error}"));
    settings.finish();
}
