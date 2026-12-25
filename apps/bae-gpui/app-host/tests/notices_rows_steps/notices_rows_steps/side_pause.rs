use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCountdown, BridgeSideHeading, BridgeSidePausePrompt,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::{ViewWorkCounter, WindowWork},
    GpuiSidePause, SidePauseAnswer,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{div, point, px, AppContext, IntoElement, Modifiers, TestAppContext, WindowId};

use super::{close, english, stacked, theme};
use crate::FakeApp;

type Answers = Rc<RefCell<Vec<SidePauseAnswer>>>;

/// A window of the card for one prompt, with `countdown` seconds left.
async fn card(app: &FakeApp, countdown: Option<u64>) -> (HarnessWindow, Answers) {
    let answers = Answers::default();
    let answered = answers.clone();
    let now = SystemTime::UNIX_EPOCH;
    let prompt = BridgeSidePausePrompt {
        id: "pause-1".into(),
        ended: BridgeSideHeading::Sided { side_letter: "A".into() },
        countdown: countdown.map(|seconds| BridgeCountdown {
            key: "core.playback.pause.side_ended.countdown".into(),
            until: now + Duration::from_secs(seconds),
        }),
    };
    let (mut window, stack) = stacked(app, |_, _, _| div().into_any_element()).await;
    window.visual.update(|window, cx| {
        let strings = english().into_entity(cx);
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        let card = cx.new(|cx| {
            GpuiSidePause::new(
                prompt,
                strings,
                theme,
                now,
                move |answer, _, _| answered.borrow_mut().push(answer),
                |bug| panic!("{bug}"),
                cx,
            )
        });
        let sheet = GpuiSidePause::sheet(&card, cx);
        stack.update(cx, |stack, cx| stack.open_sheet(sheet, window, cx));
    });
    app.cx.run_until_parked();
    (window, answers)
}

fn pass(app: &FakeApp, window: &mut HarnessWindow, elapsed: Duration) {
    app.cx.executor().advance_clock(elapsed);
    window.visual.update(|window, cx| window.simulate_next_frame(cx));
    app.cx.run_until_parked();
}

/// The card's window's work since the last look. The app's own window draws on
/// its own schedule.
fn work(counter: &ViewWorkCounter, window: &mut HarnessWindow) -> HashMap<WindowId, WindowWork> {
    let id = window.visual.update(|window, _| window.window_handle().window_id());
    counter.take().into_iter().filter(|(window, _)| *window == id).collect()
}

fn draws(counter: &ViewWorkCounter, window: &mut HarnessWindow) -> usize {
    work(counter, window).values().map(|window| window.draws).sum()
}

#[gpui::test]
async fn card_draws_once_a_second_and_answers_nothing(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let (mut window, answers) = card(&app, Some(2)).await;
    // The card's focus draws once more in the next frame.
    pass(&app, &mut window, Duration::ZERO);
    counter.take();
    pass(&app, &mut window, Duration::from_millis(400));
    assert_eq!(draws(&counter, &mut window), 0, "no second passed");
    for elapsed in [600, 1000] {
        pass(&app, &mut window, Duration::from_millis(elapsed));
        WorkBudget::discrete("Count one second down")
            .allow_draws(1, "The line changed once")
            .check(&work(&counter, &mut window))
            .unwrap();
    }
    pass(&app, &mut window, Duration::from_secs(5));
    assert_eq!(draws(&counter, &mut window), 0, "the line stays at zero");
    assert!(answers.borrow().is_empty(), "core plays on, not the card");
    close(window);
    app.finish();
}

#[gpui::test]
async fn card_answers_once(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    for (press, play) in [("enter", true), ("escape", false)] {
        let (mut window, answers) = card(&app, None).await;
        // The card's focus draws once more in the next frame.
        pass(&app, &mut window, Duration::ZERO);
        for _ in 0..2 {
            counter.take();
            window.shortcut(press);
            app.cx.run_until_parked();
            WorkBudget::discrete("Answer the pause by key")
                .check(&work(&counter, &mut window))
                .unwrap();
        }
        assert_eq!(*answers.borrow(), [SidePauseAnswer { keep_pausing: true, play }], "{press}");
        close(window);
    }
    for (id, play) in [("side-pause-play", true), ("side-pause-close", false)] {
        let (mut window, answers) = card(&app, None).await;
        pass(&app, &mut window, Duration::ZERO);
        for _ in 0..2 {
            counter.take();
            window.click(id);
            app.cx.run_until_parked();
            WorkBudget::discrete("Answer the pause by button")
                .check(&work(&counter, &mut window))
                .unwrap();
        }
        assert_eq!(*answers.borrow(), [SidePauseAnswer { keep_pausing: true, play }], "{id}");
        close(window);
    }
    app.finish();
}

#[gpui::test]
async fn scrim_answers_close_and_the_card_does_not(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let (mut window, answers) = card(&app, None).await;
    pass(&app, &mut window, Duration::ZERO);
    let card = window.visual.debug_bounds("side-pause").unwrap();
    assert_eq!(card.top(), px(0.), "the card is at the window's top");
    window.visual.simulate_click(card.center(), Modifiers::none());
    app.cx.run_until_parked();
    assert!(answers.borrow().is_empty());

    assert!(window.visual.debug_bounds("side-pause-hint").is_none());
    counter.take();
    window.click("side-pause-keep");
    app.cx.run_until_parked();
    WorkBudget::discrete("Clear the pause's box").check(&work(&counter, &mut window)).unwrap();
    assert!(window.visual.debug_bounds("side-pause-hint").is_some());
    let card = window.visual.debug_bounds("side-pause").unwrap();
    window.visual.simulate_click(point(px(10.), card.bottom() + px(20.)), Modifiers::none());
    app.cx.run_until_parked();
    WorkBudget::discrete("Click the pause's scrim").check(&work(&counter, &mut window)).unwrap();
    assert_eq!(*answers.borrow(), [SidePauseAnswer { keep_pausing: false, play: false }]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn card_is_modal_to_a_screen_reader(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (mut window, _) = card(&app, None).await;
    window.activate_accessibility();
    app.cx.run_until_parked();
    let dialog = window.accessible_node("Dialog", "Side A ended");
    assert_eq!(dialog["aria"]["modal"], true, "{dialog}");
    close(window);
    app.finish();
}
