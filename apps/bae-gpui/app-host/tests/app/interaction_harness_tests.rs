use std::{
    cell::Cell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui::{MainWindow, WelcomeWindow};
use bae_gpui_app_host::pictures::library_with_picture;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::GpuiTheme,
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    test_work::{TestWork, Work},
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiSpinner,
};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, uniform_list, AnyView, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Size,
    StatefulInteractiveElement, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::FakeApp;

#[gpui::test]
async fn interaction_harness_switches_a_library_with_a_delayed_first_read(
    _cx: &mut TestAppContext,
) {
    const MEMBERS_READ: &str = "subscribe_members_view";
    let mut first = FakeLibrary::new("delayed");
    first.delay_members();
    let mut host = FakeBridgeHost::with_library(first);
    host.libraries.push(Arc::new(FakeLibrary::new("replacement")));
    let app = FakeApp::open(host).await;
    app.settle().unwrap_err();
    let delayed_session = app
        .host
        .line
        .snapshot()
        .open_reads
        .iter()
        .find(|read| read.subscription.name == MEMBERS_READ && read.awaiting_first_answer)
        .and_then(|read| read.session_id)
        .expect("The delayed library is waiting for its first members answer");

    app.cx.update(|cx| {
        app.root
            .update(cx, |root, _, cx| root.switch_library("replacement".into(), cx))
            .unwrap()
            .unwrap();
    });
    app.settle().unwrap();
    let reads = app.host.line.snapshot().open_reads;
    assert!(reads.iter().all(|read| read.session_id != Some(delayed_session)), "{reads:?}");
    assert!(
        reads
            .iter()
            .any(|read| read.subscription.name == MEMBERS_READ && read.session_id.is_some()),
        "The replacement library has no members read: {reads:?}"
    );
    assert!(app
        .host
        .line
        .calls()
        .iter()
        .any(|request| request.name == "subscribe_members_view.cancel"));
    app.finish();
}

#[gpui::test]
async fn interaction_harness_applies_a_failed_first_read(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("unreadable-profile");
    library
        .set_members(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure")));
    let app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert_eq!(app.host.line.snapshot().first_answers_awaited, 0);
    app.finish();
}

#[gpui::test]
async fn interaction_harness_shows_a_failed_playback_read(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("unreadable-up-next");
    library.up_next = Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"));
    let app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    assert_eq!(app.shown_error_detail().as_deref(), Some("Fixture failure"));
    app.finish();
}

#[gpui::test]
async fn interaction_harness_delivers_parked_frames_and_finite_timers(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let ran_frame = Rc::new(Cell::new(false));
    let ran_timer = Rc::new(Cell::new(false));
    let frame = ran_frame.clone();
    let timer = ran_timer.clone();
    app.cx.update(|cx| {
        app.root
            .update(cx, |_, window, cx| {
                TestWork::next_frame(window, cx, "Finish the test frame", move |_, _| {
                    frame.set(true)
                });
                let (wait, pending) =
                    TestWork::timer(cx, "Finish the test timer", Duration::from_millis(20));
                cx.spawn(async move |_, _| {
                    wait.await;
                    timer.set(true);
                    drop(pending);
                })
                .detach();
            })
            .unwrap();
    });
    app.cx.run_until_parked();
    assert!(!ran_frame.get());
    app.settle().unwrap();
    assert!(ran_frame.get());
    assert!(ran_timer.get());
    app.finish();
}

#[gpui::test]
async fn interaction_harness_waits_for_a_command_and_its_picture(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let line = app.host.line.clone();
    let delivered = Rc::new(Cell::new(None));
    let result = delivered.clone();
    app.cx.update(|cx| {
        let command = TestWork::begin(cx, "Load the preview", Work::Command);
        cx.spawn(async move |cx| {
            line.call("preview", "", || Ok(())).await.unwrap();
            let picture = cx.update(|cx| TestWork::begin(cx, "Preview cover", Work::Picture));
            let bytes = line.image("preview_cover", "", || Ok([12, 34])).await.unwrap();
            // The bridge has returned. Keep the picture pending through its app work.
            let (decode, timer) =
                cx.update(|cx| TestWork::timer(cx, "Decode cover", Duration::from_millis(1)));
            decode.await;
            result.set(Some(bytes[0] + bytes[1]));
            drop((picture, timer, command));
        })
        .detach();
    });
    app.settle().unwrap();
    assert_eq!(delivered.get(), Some(46));
    app.finish();
}

#[gpui::test]
async fn interaction_harness_waits_for_an_external_wake(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let clock = app.cx.executor().now();
    let completed = Rc::new(Cell::new(false));
    let observed = completed.clone();
    let (started, start) = std::sync::mpsc::channel();
    let (respond, response) = async_channel::bounded(1);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            start.recv_timeout(Duration::from_secs(5)).unwrap();
            respond.send_blocking(()).unwrap();
        });
        app.cx.update(|cx| {
            let command = TestWork::begin(cx, "Wait for the fixture worker", Work::Command);
            cx.spawn(async move |_| {
                started.send(()).unwrap();
                response.recv().await.unwrap();
                observed.set(true);
                drop(command);
            })
            .detach();
        });
        app.settle().unwrap();
    });
    assert!(completed.get());
    assert_eq!(app.cx.executor().now(), clock);
    app.finish();
}

#[gpui::test]
async fn interaction_harness_waits_for_the_apps_pictures(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::with_library(library_with_picture())).await;
    app.settle().unwrap();
    // The main window shows the person's picture, which a worker thread decodes.
    assert!(app.host.line.call_count("avatar") > 0);
    assert_eq!(app.cx.read(|cx| app.root.read(cx).unwrap().unanswered_images()), 0);
    app.finish();
}

#[gpui::test]
fn interaction_harness_gives_each_answer_the_whole_limit(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let start = Instant::now();
    let passed = Rc::new(Cell::new(Duration::ZERO));
    let clock = passed.clone();
    let settling =
        cx.update(|cx| Settling::install(cx, line.clone())).with_clock(move || start + clock.get());
    let (asking, time) = (line.clone(), passed.clone());
    let _command = cx.foreground_executor().spawn(async move {
        for _ in 0..3 {
            asking.call("slow", "", || Ok(())).await.unwrap();
            time.set(time.get() + Duration::from_secs(20));
        }
    });

    settling.wait(cx, |_| 0).unwrap();

    // Twice the 30 seconds that one answer has.
    assert_eq!(passed.get(), Duration::from_secs(60));
}

#[gpui::test]
fn interaction_harness_gives_up_on_answers_without_end(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let _command = cx.foreground_executor().spawn(async move {
        loop {
            line.call("again", "", || Ok(())).await.unwrap();
        }
    });

    let failure = settling.wait(cx, |_| 0).unwrap_err();

    assert!(failure.contains("more than 1000 answers"), "{failure}");
    assert!(failure.ends_with("again(), again()"), "{failure}");
}

struct WorkBudgetBaseline {
    focus: FocusHandle,
    other_focus: FocusHandle,
    pressed: bool,
    theme: GpuiTheme,
}

impl Render for WorkBudgetBaseline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let press = cx.listener(|view, _: &(), _, cx| {
            view.pressed = true;
            cx.notify();
        });
        let button =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("baseline", "Press", &self.focus),
                    self.theme,
                    ButtonAction::Press,
                    move |window, cx| press(&(), window, cx),
                    cx,
                );
        let other =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("other", "Other", &self.other_focus),
                    self.theme,
                    ButtonAction::Press,
                    |_, _| {},
                    cx,
                );
        let root = div().size_full().flex().child(button).child(other);
        ViewWorkCounter::root(root, cx)
    }
}

async fn baseline(active: bool) -> (usize, usize) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let counter = app.cx.update(ViewWorkCounter::install);
    let window = app.cx.update(|cx| {
        cx.open_window(Default::default(), |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle().tab_stop(true);
                window.focus(&focus, cx);
                WorkBudgetBaseline {
                    focus,
                    other_focus: cx.focus_handle().tab_stop(true),
                    pressed: false,
                    theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                }
            })
        })
    });
    app.cx.run_until_parked();
    let window = window.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    app.settle().unwrap();
    if active {
        input.activate_accessibility();
        let tree = input.tree();
        let nodes = &tree["nodes"];
        let children = nodes[tree["root"].as_str().unwrap()]["children"].as_array().unwrap();
        assert_eq!(children.len(), 2);
        let press_id = children[0].as_str().unwrap();
        assert_eq!(input.focused_node(), nodes[press_id]);
        let press = &nodes[press_id]["aria"];
        assert_eq!(press["role"], "Button");
        assert_eq!(press["label"], "Press");
        assert!(press["on_action"].as_array().unwrap().iter().any(|action| action == "Click"));
        assert_eq!(nodes[children[1].as_str().unwrap()]["aria"]["label"], "Other");
    } else {
        assert!(!input.visual.update(|window, _| window.is_a11y_active()));
    }
    counter.take();
    if active {
        input.click_accessible("Button", "Press", "baseline");
    } else {
        input.click("baseline");
    }
    app.settle().unwrap();
    assert!(app.cx.read(|cx| window.read(cx).unwrap().pressed));
    let work = counter.take();
    WorkBudget::discrete("Press the baseline button").check(&work).unwrap();
    let error = WorkBudget::discrete("Press the baseline button")
        .allow_draws(0, "Budget violation probe")
        .check(&work)
        .unwrap_err();
    assert!(error.contains("WorkBudgetBaseline") && error.contains("Budget violation probe"));
    let measured = &work[&window.window_id()];
    let rendered: usize = measured.renders.values().flat_map(|views| views.values()).sum();
    assert!(rendered > 0 && measured.draws >= rendered, "{measured:?}");
    let counts = (measured.draws, rendered);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
    counts
}

#[gpui::test]
async fn interaction_harness_counts_with_accessibility_in_a_fresh_context(
    _cx: &mut TestAppContext,
) {
    let first = baseline(false).await;
    assert_eq!(first, baseline(false).await);
    let active = baseline(true).await;
    assert_eq!(active, baseline(true).await);
}

struct RepeatingIndicator;

impl Render for RepeatingIndicator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let root = div().child(GpuiSpinner::new(
            "Fixture activity",
            GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
        ));
        ViewWorkCounter::root(root, cx)
    }
}

#[gpui::test]
async fn interaction_harness_does_not_wait_for_an_indicator_to_stop(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let counter = app.cx.update(ViewWorkCounter::install);
    let opening = app.cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.open_window(Default::default(), |_, cx| cx.new(|_| RepeatingIndicator))
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let clock = app.cx.executor();
    let before = clock.now();
    app.settle().unwrap();
    assert_eq!(clock.now(), before);
    counter.take();

    // With reduced motion the spinner schedules a timer for its next spoke, which still runs if
    // time advances.
    clock.advance_clock(Duration::from_millis(300));
    app.cx.run_until_parked();
    let work = counter.take();
    assert!(work.get(&window.window_id()).is_some_and(|work| work.draws > 0), "{work:?}");
    app.cx.update(|cx| {
        window.update(cx, |_, window, _| window.remove_window()).unwrap();
    });
    app.finish();
}

/// A counted view with no work of its own.
struct Empty;

impl Render for Empty {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full()
    }
}

/// The sibling whose words change.
struct Words(&'static str);

impl Render for Words {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0)
    }
}

/// The containers the app's views stand in.
#[derive(Clone, Copy, Debug)]
enum Container {
    Stacks,
    ScrollView,
    List,
    MainWindow,
}

struct Baseline {
    container: Container,
    words: Entity<Words>,
    empty: Entity<Empty>,
}

impl Render for Baseline {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (words, empty) = (self.words.clone(), self.empty.clone());
        let row = |view: AnyView| div().h(px(100.)).child(view).into_any_element();
        let content = match self.container {
            Container::Stacks => div()
                .size_full()
                .flex()
                .flex_col()
                .child(words)
                .child(div().flex().child(empty).child(div().flex_1()))
                .into_any_element(),
            Container::ScrollView => div()
                .id("baseline-scroll")
                .size_full()
                .overflow_y_scroll()
                .child(words)
                .child(row(empty.into()))
                .into_any_element(),
            Container::List => uniform_list("baseline-list", 2, move |range, _, _| {
                let rows = [row(words.clone().into()), row(empty.clone().into())];
                rows.into_iter().skip(range.start).take(range.len()).collect()
            })
            .size_full()
            .into_any_element(),
            Container::MainWindow => {
                let theme = GpuiTheme::resolve(GpuiAppearance::default(), window.appearance());
                let strings = Strings::new(
                    LocalePreferences::default().resolve(),
                    MessageBugs::new(|detail| panic!("{detail}")),
                );
                let body = div().flex_1().flex().flex_col().child(words).child(empty);
                GpuiWindow::new(cx)
                    .frame(WindowFrame::for_window(window), body, theme, &strings, cx)
                    .into_any_element()
            }
        };
        ViewWorkCounter::root(div().size_full().child(content), cx)
    }
}

mod empty_view_stays_within_the_default_budget {
    use super::*;

    #[gpui::test]
    fn in_stacks(cx: &mut TestAppContext) {
        super::empty_view_stays_within_the_default_budget(cx, Container::Stacks);
    }

    #[gpui::test]
    fn in_a_scroll_view(cx: &mut TestAppContext) {
        super::empty_view_stays_within_the_default_budget(cx, Container::ScrollView);
    }

    #[gpui::test]
    fn in_a_list(cx: &mut TestAppContext) {
        super::empty_view_stays_within_the_default_budget(cx, Container::List);
    }

    #[gpui::test]
    fn in_the_main_window(cx: &mut TestAppContext) {
        super::empty_view_stays_within_the_default_budget(cx, Container::MainWindow);
    }
}

fn empty_view_stays_within_the_default_budget(cx: &mut TestAppContext, container: Container) {
    let counter = cx.update(ViewWorkCounter::install);
    let words = cx.new(|_| Words("a"));
    let sibling = words.clone();
    let window =
        cx.add_window(|_, cx| Baseline { container, words: sibling, empty: cx.new(|_| Empty) });
    let mut window = HarnessWindow::new(window.into(), cx);
    let within_budget = |change: &'static str| {
        let work = counter.take();
        WorkBudget::discrete(change)
            .check(&work)
            .unwrap_or_else(|error| panic!("{container:?}: {error}"));
    };
    window.visual.run_until_parked();
    within_budget("The window appears");

    words.update(cx, |words, cx| {
        words.0 = "a much longer line of words";
        cx.notify();
    });
    window.visual.run_until_parked();
    within_budget("A sibling's words change");

    window.resize(size(px(1000.), px(700.)));
    window.visual.run_until_parked();
    within_budget("The window resizes");
}

#[gpui::test]
async fn the_harness_draws_a_library_at_the_size_it_opens_at(_cx: &mut TestAppContext) {
    draws_main_window_at(FakeBridgeHost::device_with_a_library(), MainWindow::DEFAULT_SIZE).await;
}

#[gpui::test]
async fn the_harness_draws_a_setup_screen_at_its_fixed_size(_cx: &mut TestAppContext) {
    draws_main_window_at(FakeBridgeHost::empty_device(), WelcomeWindow::SIZE).await;
}

async fn draws_main_window_at(host: FakeBridgeHost, size: Size<Pixels>) {
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the screen shows");

    let drawn = app.window.visual.update(|window, _| window.viewport_size());
    assert_eq!(drawn, size);
    app.finish();
}
