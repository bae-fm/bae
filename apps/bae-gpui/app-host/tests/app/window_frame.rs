use std::{
    cell::{Cell, RefCell},
    path::Path,
    rc::Rc,
    time::Duration,
};

use bae_gpui::{
    CompanionPlacement, CompanionWindow, RootView, WindowFrameAutosave, WindowPlacementError,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::over,
    focus::{self, SetWindowMaximized},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_components::{GpuiWindow, WindowFrame, WindowToolbar};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::{
    bounds, div, point, px, size, AppContext, Context, CursorStyle, Decorations, EmptyView, Entity,
    FocusHandle, InteractiveElement, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, Size, Styled, TestAppContext, Tiling,
    Window, WindowAppearance, WindowBounds, WindowHandle, WindowOptions,
};

use crate::FakeApp;

async fn framed_app() -> FakeApp {
    framed(FakeBridgeHost::empty_device()).await
}

/// The app over `host`, whose window draws its own caption.
async fn framed(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.cx.simulate_window_decorations_change(
        app.cx.windows()[0],
        Decorations::Client { tiling: Tiling::default() },
    );
    app.settle().unwrap();
    app
}

fn root(app: &FakeApp) -> WindowHandle<RootView<FakeBridgeHost>> {
    app.cx.windows()[0].downcast().unwrap()
}

fn released_root(app: &FakeApp) -> Rc<Cell<bool>> {
    let released = Rc::new(Cell::new(false));
    let mark = released.clone();
    let window = root(app);
    app.cx.update(|cx| {
        let root = window.root(cx).unwrap();
        cx.observe_release(&root, move |_, _| mark.set(true)).detach();
    });
    released
}

fn companion_options(
    app: &FakeApp,
    role: CompanionWindow,
    directory: &Path,
) -> (WindowOptions, CompanionPlacement) {
    let main = root(app);
    app.cx.update(|cx| {
        main.update(cx, |_, window, cx| {
            let strings = Strings::new(
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                    .resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            );
            let (options, placement, warnings) =
                CompanionPlacement::prepare(role, directory, Some(window), &strings, cx).unwrap();
            assert!(warnings.is_empty(), "{warnings:?}");
            (options, placement)
        })
        .unwrap()
    })
}

async fn open_companion(app: &FakeApp, options: WindowOptions) -> WindowHandle<EmptyView> {
    let opening = app.cx.update(|cx| cx.open_window(options, |_, cx| cx.new(|_| EmptyView)));
    app.cx.run_until_parked();
    opening.await.unwrap()
}

async fn moved_companion(
    app: &FakeApp,
    role: CompanionWindow,
    directory: &Path,
) -> (WindowHandle<EmptyView>, Entity<WindowFrameAutosave>) {
    let (mut options, placement) = companion_options(app, role, directory);
    let frame = options.window_bounds.unwrap().get_bounds();
    options.window_bounds =
        Some(WindowBounds::Windowed(bounds(point(px(240.), px(160.)), frame.size)));
    let window = open_companion(app, options).await;
    let autosave = app.cx.update(|cx| {
        window
            .update(cx, |_, window, cx| {
                let autosave = placement.observe(window, cx, |error, _, _| panic!("{error}"));
                autosave.update(cx, |autosave, cx| autosave.flush(window, cx)).unwrap();
                autosave
            })
            .unwrap()
    });
    (window, autosave)
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test uses a temporary device preferences directory"
)]
async fn restores_moved_window(_: &mut TestAppContext) {
    let app = framed_app().await;
    let directory = tempfile::tempdir().unwrap();
    let settings =
        |width, height| CompanionWindow::Settings { content_size: size(px(width), px(height)) };
    let (window, autosave) = moved_companion(&app, settings(500., 320.), directory.path()).await;
    let left_on = app.cx.update(|cx| {
        window
            .update(cx, |_, window, cx| {
                let display = window.display(cx).unwrap().id();
                window.remove_window();
                display
            })
            .unwrap()
    });
    drop(autosave);
    for (width, height) in [(500., 320.), (570., 380.)] {
        let (options, _) = companion_options(&app, settings(width, height), directory.path());
        assert_eq!(
            options.window_bounds,
            Some(WindowBounds::Windowed(bounds(
                point(px(240.), px(160.)),
                size(px(width), px(height))
            ))),
        );
        assert_eq!(options.display_id, Some(left_on));
    }
    let added = gpui::DisplayId::new(20);
    app.cx.simulate_display_added(added, None);
    app.cx.simulate_display_removed(left_on);
    let (options, _) = companion_options(&app, settings(500., 320.), directory.path());
    assert_eq!(
        options.window_bounds,
        Some(WindowBounds::Windowed(bounds(point(px(710.), px(380.)), size(px(500.), px(320.))))),
    );
    assert_eq!(options.display_id, Some(added));
    app.finish();
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test reads a window preference from its temporary directory"
)]
async fn reports_an_unidentified_display_without_losing_the_saved_frame(_: &mut TestAppContext) {
    let app = framed_app().await;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("storage-window.json");
    // The test platform opens each window on the first display, and gives a display that is
    // added again a new identity. So the window that loses its display opens first, and the
    // place is saved on a second display, which stays.
    let (options, placement) =
        companion_options(&app, CompanionWindow::StorageManager, directory.path());
    let window = open_companion(&app, options).await;
    let first = app
        .cx
        .update(|cx| window.update(cx, |_, window, cx| window.display(cx).unwrap().id()).unwrap());
    app.cx.simulate_display_added(gpui::DisplayId::new(20), None);
    app.cx.simulate_display_removed(first);
    let (saved, saved_autosave) =
        moved_companion(&app, CompanionWindow::StorageManager, directory.path()).await;
    app.cx.update(|cx| saved.update(cx, |_, window, _| window.remove_window())).unwrap();
    drop(saved_autosave);
    let before = std::fs::read(&path).unwrap();

    let reports = Rc::new(RefCell::new(Vec::new()));
    let kept = reports.clone();
    let autosave = app.cx.update(|cx| {
        window
            .update(cx, |_, window, cx| {
                placement.observe(window, cx, move |error, _, _| kept.borrow_mut().push(error))
            })
            .unwrap()
    });
    // The test platform moves no window, so the person changes its size.
    app.cx.simulate_window_resize(window.into(), size(px(900.), px(500.)));
    app.cx.executor().advance_clock(Duration::from_secs(1));
    app.cx.run_until_parked();
    assert!(
        matches!(reports.borrow().as_slice(), [WindowPlacementError::UnidentifiedDisplay]),
        "{:?}",
        reports.borrow()
    );
    app.cx.update(|cx| {
        window
            .update(cx, |_, window, cx| {
                let result = autosave.update(cx, |autosave, cx| autosave.flush(window, cx));
                assert!(matches!(result, Err(WindowPlacementError::UnidentifiedDisplay)));
                window.remove_window();
            })
            .unwrap();
    });
    assert_eq!(std::fs::read(&path).unwrap(), before);
    // `companion_options` checks that the reopening gives no warning.
    let (options, _) = companion_options(&app, CompanionWindow::StorageManager, directory.path());
    assert_eq!(
        options.window_bounds,
        Some(WindowBounds::Windowed(bounds(point(px(240.), px(160.)), size(px(1100.), px(660.))))),
    );
    app.finish();
}

#[gpui::test]
async fn closing_lets_the_window_go(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    let released = released_root(&app);
    app.interaction(WorkBudget::discrete("Close with the caption button"), |window| {
        window.click("window-close");
    });
    assert!(app.cx.windows().is_empty());
    assert!(released.get());
    app.finish();
}

#[gpui::test]
async fn caption_buttons_paint_hover_and_press_states(_: &mut TestAppContext) {
    // A library's window can grow, so its Maximize is on.
    let mut app = framed(FakeBridgeHost::device_with_a_library()).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let transparent = gpui::transparent_black().into();
    let hover = over(transparent, theme.color(GpuiThemeColor::HOVER)).into();
    let pressed = over(transparent, theme.color(GpuiThemeColor::PRESSED)).into();
    let outside = point(px(250.), px(300.));
    let left = MouseButton::Left;
    let modifiers = Modifiers::none();
    for id in ["window-minimize", "window-zoom", "window-close"] {
        let target = app.window.visual.debug_bounds(id).unwrap();
        let position = target.center();
        assert!(!app.window.paints_fill(target, hover), "{id} starts hovered");
        assert!(!app.window.paints_fill(target, pressed), "{id} starts pressed");

        app.interaction(WorkBudget::discrete("Hover over a caption button"), |window| {
            window.visual.simulate_mouse_move(position, None, modifiers);
        });
        assert!(app.window.paints_fill(target, hover), "{id} hover fill");

        app.interaction(WorkBudget::discrete("Press a caption button"), |window| {
            window.visual.simulate_mouse_down(position, left, modifiers);
        });
        assert!(app.window.paints_fill(target, pressed), "{id} press fill");

        app.interaction(WorkBudget::discrete("Release outside the caption button"), |window| {
            window.visual.simulate_mouse_move(outside, Some(left), modifiers);
            window.visual.simulate_mouse_up(outside, left, modifiers);
        });
        assert!(!app.window.paints_fill(target, hover), "{id} kept its hover fill");
        assert!(!app.window.paints_fill(target, pressed), "{id} kept its press fill");
    }
    app.finish();
}

#[gpui::test]
async fn a_disabled_maximize_paints_no_hover(_: &mut TestAppContext) {
    // A setup screen keeps the window at its size, so its Maximize is off.
    let mut app = framed_app().await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let hover = over(gpui::transparent_black().into(), theme.color(GpuiThemeColor::HOVER)).into();
    let target = app.window.visual.debug_bounds("window-zoom").unwrap();
    app.interaction(WorkBudget::discrete("Hover over a disabled caption button"), |window| {
        window.visual.simulate_mouse_move(target.center(), None, Modifiers::none());
    });
    assert!(!app.window.paints_fill(target, hover), "a disabled Maximize paints a hover fill");
    app.finish();
}

/// For each caption button, how far its right edge is from the window's right side and its top
/// is from the window's top.
fn caption_places(app: &mut FakeApp, width: f32) -> [(Pixels, Pixels); 3] {
    ["window-minimize", "window-zoom", "window-close"].map(|id| {
        let button = app.window.visual.debug_bounds(id).unwrap();
        (px(width) - button.right(), button.top())
    })
}

#[gpui::test]
async fn caption_buttons_stay_their_inset_from_the_corner(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    app.interaction(WorkBudget::resize("Size the window"), |window| {
        window.resize(size(px(900.), px(600.)));
    });
    let places = caption_places(&mut app, 900.);
    let [_, _, close] = places;
    assert_eq!(close, (ThemeSpace::EDGE, ThemeSpace::RELATED));
    assert!(places.iter().all(|(_, top)| *top == ThemeSpace::RELATED), "{places:?}");

    app.interaction(WorkBudget::resize("Resize the framed window"), |window| {
        window.resize(size(px(1000.), px(640.)));
    });
    assert_eq!(caption_places(&mut app, 1000.), places);
    app.finish();
}

/// The radii that the painted shapes reaching each corner of the window have there, in the
/// order top left, top right, bottom right, bottom left.
fn radii_at_window_corners(app: &mut FakeApp) -> [Vec<Pixels>; 4] {
    app.window.visual.update(|window, _| {
        let scale = window.scale_factor();
        let edges = bounds(point(px(0.), px(0.)), window.viewport_size()).scale(scale);
        let mut radii: [Vec<Pixels>; 4] = Default::default();
        for quad in window.painted_quads() {
            // GPUI paints a rounded quad as strips, each masked from the whole quad.
            let painted = quad.bounds.intersect(&quad.content_mask.bounds);
            let top = painted.top() == edges.top();
            let bottom = painted.bottom() == edges.bottom();
            let left = painted.left() == edges.left();
            let right = painted.right() == edges.right();
            let corners = quad.corner_radii;
            let reached = [
                (top && left, corners.top_left),
                (top && right, corners.top_right),
                (bottom && right, corners.bottom_right),
                (bottom && left, corners.bottom_left),
            ];
            for (at, (reaches, radius)) in radii.iter_mut().zip(reached) {
                let radius = px(radius.as_f32() / scale);
                if reaches && !at.contains(&radius) {
                    at.push(radius);
                }
            }
        }
        radii
    })
}

#[gpui::test]
async fn a_tiled_window_squares_the_corners_at_its_tiled_edges(_: &mut TestAppContext) {
    // A library's window paints its body, its page, the player bar and a sheet's scrim
    // into its corners.
    let mut app = framed(FakeBridgeHost::device_with_a_library()).await;
    app.counted(budgets::rename_library_opens("Open Rename library"), |app| {
        app.root.update(&mut app.cx, |root, window, cx| root.rename_library(window, cx)).unwrap();
    });
    let rounded = vec![ThemeRadius::WINDOW];
    let square = vec![px(0.)];
    assert_eq!(radii_at_window_corners(&mut app), [(); 4].map(|()| rounded.clone()));

    let cx = app.cx.clone();
    let window = app.cx.windows()[0];
    app.interaction(WorkBudget::discrete("Tile the window to the left"), |_| {
        cx.simulate_window_decorations_change(
            window,
            Decorations::Client { tiling: Tiling { left: true, ..Tiling::default() } },
        );
    });
    assert_eq!(
        radii_at_window_corners(&mut app),
        [square.clone(), rounded.clone(), rounded, square]
    );
    app.finish();
}

#[gpui::test]
async fn server_decorations_suppress_the_caption(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    let window = app.cx.windows()[0];
    let close = app.window.visual.debug_bounds("window-close").unwrap();
    let maximize = app.window.visual.debug_bounds("window-zoom").unwrap();
    let minimize = app.window.visual.debug_bounds("window-minimize").unwrap();
    assert!(minimize.right() < maximize.left());
    assert!(maximize.right() < close.left());

    app.window.activate_accessibility();
    app.settle().unwrap();
    let tree = app.window.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    for label in ["Minimize", "Maximize", "Close"] {
        assert!(nodes
            .values()
            .any(|node| { node["aria"]["role"] == "Button" && node["aria"]["label"] == label }));
    }
    let cx = app.cx.clone();
    app.interaction(WorkBudget::discrete("Switch to server decorations"), |_| {
        cx.simulate_window_decorations_change(window, Decorations::Server);
    });
    for id in ["window-minimize", "window-zoom", "window-close"] {
        assert!(app.window.visual.debug_bounds(id).is_none(), "{id} under server decorations");
    }
    app.finish();
}

#[gpui::test]
async fn runs_on_resize(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    let root = root(&app);
    let count = Rc::new(Cell::new(0));
    let watch = count.clone();
    let _resize = app.cx.update(|cx| {
        root.update(cx, |_, window, cx| {
            cx.observe_window_bounds(window, move |_, _, _| watch.set(watch.get() + 1))
        })
        .unwrap()
    });
    for (index, width) in [810., 820.].into_iter().enumerate() {
        app.interaction(WorkBudget::resize("Resize the framed window"), |window| {
            window.resize(size(px(width), px(600.)));
        });
        assert_eq!(count.get(), index + 1);
    }
    app.finish();
}

#[gpui::test]
async fn runs_on_the_notices_it_names(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    let root = root(&app);
    let count = Rc::new(Cell::new(0));
    let watch = count.clone();
    let _appearance = app.cx.update(|cx| {
        root.update(cx, |_, window, cx| {
            cx.observe_window_appearance(window, move |_, _, _| watch.set(watch.get() + 1))
        })
        .unwrap()
    });
    app.interaction(WorkBudget::resize("Resize without changing decorations"), |window| {
        window.resize(size(px(810.), px(600.)));
    });
    assert_eq!(count.get(), 0);
    app.cx.simulate_window_decorations_change(root.into(), Decorations::Server);
    app.settle().unwrap();
    assert_eq!(count.get(), 1);
    app.finish();
}

#[gpui::test]
async fn freed_watch_runs_no_more(_: &mut TestAppContext) {
    let mut app = framed_app().await;
    let root = root(&app);
    app.cx.update(|cx| {
        root.update(cx, |_, window, cx| {
            drop(cx.observe_window_bounds(window, |_, _, _| panic!("The watch was released")));
        })
        .unwrap();
    });
    app.interaction(WorkBudget::resize("Resize after releasing the watch"), |window| {
        window.resize(size(px(810.), px(600.)));
    });
    app.finish();
}

async fn check_release<T>(run: impl FnOnce(&mut FakeApp) -> T) -> T {
    let mut app = framed_app().await;
    let released = released_root(&app);
    let result = run(&mut app);
    assert!(!released.get());
    app.finish();
    assert!(released.get());
    result
}

#[gpui::test]
async fn closes_on_failure(_: &mut TestAppContext) {
    assert_eq!(
        check_release(|_| Err::<(), _>("Window test failed")).await,
        Err("Window test failed")
    );
}

#[gpui::test]
async fn a_pressed_window_takes_its_views_down(_: &mut TestAppContext) {
    check_release(|app| {
        app.interaction(WorkBudget::discrete("Click the window body"), |window| {
            window.visual.simulate_click(point(px(250.), px(300.)), Modifiers::none());
        });
    })
    .await;
}

#[gpui::test]
async fn a_window_moved_during_its_test_is_let_go(_: &mut TestAppContext) {
    check_release(|app| {
        let root = root(app);
        let observed_scale = Rc::new(Cell::new(None));
        let scale = observed_scale.clone();
        let _bounds = app.cx.update(|cx| {
            root.update(cx, |_, window, cx| {
                cx.observe_window_bounds(window, move |_, window, _| {
                    scale.set(Some(window.scale_factor()));
                })
            })
            .unwrap()
        });
        app.interaction(
            WorkBudget::discrete("Move to a display with a different scale"),
            |window| {
                window.scale(2.);
            },
        );
        assert_eq!(observed_scale.get(), Some(2.));
    })
    .await;
}

#[gpui::test]
async fn a_window_the_pointer_crosses_is_let_go(_: &mut TestAppContext) {
    check_release(|app| {
        app.interaction(WorkBudget::discrete("Cross the window caption"), |window| {
            let close = window.visual.debug_bounds("window-close").unwrap().center();
            window.visual.simulate_mouse_move(close, None, Modifiers::none());
            window.visual.simulate_mouse_move(point(px(500.), px(300.)), None, Modifiers::none());
        });
    })
    .await;
}

/// A search field's place in the title bar.
struct SearchStandIn;

impl Render for SearchStandIn {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full().debug_selector(|| "search".into())
    }
}

struct CaptionFixture {
    frame: GpuiWindow,
    focus: FocusHandle,
    strings: Strings,
    maximized: bool,
    requests: usize,
    /// Whether the content is the main window's title bar, in place of a frame with a caption
    /// row of its own.
    title_bar: bool,
}

impl Render for CaptionFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let window_frame = WindowFrame::Client {
            maximized: self.maximized,
            tiling: Tiling::default(),
            resizable: true,
            minimizable: true,
        };
        let content = div().flex_1().debug_selector(|| "content".into());
        let frame = if self.title_bar {
            let toolbar = WindowToolbar {
                tabs: div()
                    .w(px(120.))
                    .h(px(34.))
                    .debug_selector(|| "tabs".into())
                    .into_any_element(),
                search: cx.new(|_| SearchStandIn).into(),
                controls: div()
                    .w(px(60.))
                    .h(px(28.))
                    .debug_selector(|| "controls".into())
                    .into_any_element(),
                controls_room: px(60.),
                search_place: Rc::default(),
            };
            let strings = &self.strings;
            let bar =
                self.frame.title_bar(window_frame, false, toolbar, theme, strings, window, cx);
            div().size_full().flex().flex_col().child(bar).child(content)
        } else {
            self.frame.frame(window_frame, content, theme, &self.strings, cx)
        };
        let root = focus::window_root(frame, &self.focus).on_action(cx.listener(
            |view, action: &SetWindowMaximized, _, cx| {
                view.requests += 1;
                view.maximized = action.maximized;
                cx.notify();
            },
        ));
        ViewWorkCounter::root(root, cx)
    }
}

/// A window with a title bar or a framed one, drawn and settled.
async fn caption_fixture(
    app: &FakeApp,
    title_bar: bool,
) -> (ViewWorkCounter, WindowHandle<CaptionFixture>, HarnessWindow) {
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                CaptionFixture {
                    frame: GpuiWindow::new(cx),
                    focus,
                    strings: Strings::new(
                        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                            .resolve(),
                        MessageBugs::new(|message| panic!("{message}")),
                    ),
                    maximized: false,
                    requests: 0,
                    title_bar,
                }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    counter.take();
    (counter, window, input)
}

#[gpui::test]
async fn the_frame_takes_no_room_from_the_window(_: &mut TestAppContext) {
    let app = framed_app().await;
    let (_, _, mut input) = caption_fixture(&app, false).await;
    let content = input.visual.debug_bounds("content").unwrap();
    // The window's buttons are the tallest thing in this title row.
    let title_row = ThemeSize::HIT_TARGET + ThemeSpace::RELATED * 2.;
    assert_eq!(content.origin, point(px(0.), title_row));
    assert_eq!(content.right(), px(800.));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn caption_toggles_once_and_leaves_the_title_bar_interactive(_: &mut TestAppContext) {
    let app = framed_app().await;
    let (counter, window, mut input) = caption_fixture(&app, true).await;
    let tabs = input.visual.debug_bounds("tabs").unwrap();
    let search = input.visual.debug_bounds("search").unwrap();
    let zoom = input.visual.debug_bounds("window-zoom").unwrap();
    assert_eq!(tabs.center().x, px(400.));
    assert!(search.right() < zoom.left());
    for position in [tabs.center(), search.center(), point(px(100.), px(180.))] {
        input.visual.simulate_click(position, Modifiers::none());
        app.settle().unwrap();
        WorkBudget::discrete("Click content without toggling the window")
            .check(&counter.take())
            .unwrap();
    }
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().requests), 0);
    input.click("window-zoom");
    app.settle().unwrap();
    WorkBudget::discrete("Maximize with the caption button")
        .allow_draws(3, "The caption changes to Restore after the window action")
        .check(&counter.take())
        .unwrap();
    assert!(app.cx.read(|cx| window.read(cx).unwrap().maximized));
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().requests), 1);

    let position = point(px(100.), zoom.center().y);
    input.visual.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    input.visual.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
    });
    app.settle().unwrap();
    WorkBudget::discrete("Restore by double-clicking the empty caption")
        .allow_draws(3, "The caption changes to Maximize after the window action")
        .check(&counter.take())
        .unwrap();
    assert!(!app.cx.read(|cx| window.read(cx).unwrap().maximized));
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().requests), 2);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn two_presses_of_maximize_before_a_redraw_leave_the_window_maximized(
    _: &mut TestAppContext,
) {
    let app = framed_app().await;
    let (_, window, mut input) = caption_fixture(&app, false).await;

    input.click_twice_before_a_redraw("window-zoom");
    app.settle().unwrap();

    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().requests), 2);
    assert!(app.cx.read(|cx| window.read(cx).unwrap().maximized));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// Asserts that the window shows `cursor` with the pointer on the corner that `corner` picks
/// from the window's size.
async fn assert_corner_cursor(corner: fn(Size<Pixels>) -> Point<Pixels>, cursor: CursorStyle) {
    let app = framed_app().await;
    let (_, window, mut input) = caption_fixture(&app, false).await;
    let size = input.visual.update(|window, _| window.viewport_size());
    input.visual.simulate_mouse_move(corner(size), None, Modifiers::none());
    app.settle().unwrap();
    let state = app.cx.read(|cx| cx.debug_state());
    let windows = state["windows"].as_array().expect("the app lists its windows");
    let shown = windows.iter().find(|shown| shown["id"] == window.window_id().as_u64());
    let shown = &shown.expect("the fixture's window is open")["cursor_style"];
    assert_eq!(*shown, serde_json::json!(cursor));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn the_top_left_corner_shows_the_cursor_of_its_diagonal(_: &mut TestAppContext) {
    assert_corner_cursor(|_| point(px(1.), px(1.)), CursorStyle::ResizeUpLeftDownRight).await;
}

#[gpui::test]
async fn the_top_right_corner_shows_the_cursor_of_its_diagonal(_: &mut TestAppContext) {
    assert_corner_cursor(
        |size| point(size.width - px(1.), px(1.)),
        CursorStyle::ResizeUpRightDownLeft,
    )
    .await;
}

#[gpui::test]
async fn the_bottom_left_corner_shows_the_cursor_of_its_diagonal(_: &mut TestAppContext) {
    assert_corner_cursor(
        |size| point(px(1.), size.height - px(1.)),
        CursorStyle::ResizeUpRightDownLeft,
    )
    .await;
}

#[gpui::test]
async fn the_bottom_right_corner_shows_the_cursor_of_its_diagonal(_: &mut TestAppContext) {
    assert_corner_cursor(
        |size| point(size.width - px(1.), size.height - px(1.)),
        CursorStyle::ResizeUpLeftDownRight,
    )
    .await;
}
