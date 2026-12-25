//! The album page over a fake library: its header and Details sheet, and its
//! track columns in a window that scrolls them as the page does.

mod album_header_tests;
mod album_page_change_tests;
mod album_page_picking_tests;
mod album_page_playback_tests;
mod album_page_rating_tests;
mod album_page_reading_tests;
mod album_page_row_tests;
mod album_page_storage_action_tests;
mod album_page_track_menu_tests;
mod artist_direction_tests;
mod credits_direction_tests;
mod gpui_album_storage_tests;
mod mac_album_header_lines_tests;
mod release_details_tests;
mod stage;
mod storage_sheet_stage;

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_album_page::GpuiTrackColumnsContainer;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiWindowTheme, ThemeOpacity},
    BridgeAlbumTrackList, BridgeDurationClock, BridgePlayOutcome, BridgeTrack, BridgeTrackGroup,
    BridgeTrackRating,
};
use bae_gpui_bae_kit_services::PreparedLibrary;
use bae_gpui_bae_kit_views::{
    focus, track_row_bounds::TrackRowBounds, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::{FakeAlbumCommands, FakeAppHandle, FakeLibrary, FakeOutputs};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::{album_page_press, WorkBudget};
use gpui::{
    div, point, px, AppContext, Background, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, StatefulInteractiveElement, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::{
    component_window::ComponentWindow, test_strings::english, track_actions::TrackActionsFixture,
};

type Columns = GpuiTrackColumnsContainer<FakeAppHandle, FakeOutputs, FakeAlbumCommands>;

const RELEASE: &str = "release-1";

/// The track `number` of the fake album, rated `rating`.
fn track(number: usize, rating: BridgeTrackRating) -> BridgeTrack {
    BridgeTrack {
        id: format!("track-{number}"),
        title: format!("Track Title {number}"),
        duration_clock: BridgeDurationClock {
            negative: false,
            hours: None,
            minutes: 3,
            seconds: 0,
        },
        display_artist: None,
        position_text: number.to_string(),
        rating,
        current: None,
    }
}

/// A release of one side of `count` tracks, split into columns as core splits
/// it, whose tracks are all rated `rating`.
fn one_side(count: usize, rating: BridgeTrackRating) -> BridgeAlbumTrackList {
    let tracks: Vec<_> = (1..=count).map(|number| track(number, rating)).collect();
    let second_column_start = (count > 8).then(|| count.div_ceil(2) as u32);
    BridgeAlbumTrackList {
        track_groups: vec![BridgeTrackGroup {
            heading: None,
            tracks,
            total_duration: None,
            second_column_start,
        }],
        revealed_place: None,
    }
}

/// The row of `number` in the window.
fn row(number: usize) -> &'static str {
    format!("album-track-track-{number}").leak()
}

/// The page around the columns: a scroll with the menus and sheets over it.
struct PageHost {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    bounds: TrackRowBounds,
    columns: Option<Entity<Columns>>,
}

impl Render for PageHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.bounds.clear();
        let scroll = div()
            .id("page-scroll")
            .debug_selector(|| "page-scroll".into())
            .size_full()
            .overflow_y_scroll()
            .children(self.columns.clone());
        let content = div().size_full().relative().child(scroll).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Stage {
    window: ComponentWindow<PageHost>,
    ui: Entity<UiStore>,
    alert: Entity<AppErrorAlert>,
    columns: Entity<Columns>,
    bounds: TrackRowBounds,
}

impl Stage {
    /// The columns showing `track_list`, over a library that `library` sets up.
    async fn open(
        track_list: BridgeAlbumTrackList,
        library: impl FnOnce(&mut FakeLibrary),
    ) -> Self {
        let window = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            PageHost { root, stack, theme, bounds: TrackRowBounds::default(), columns: None }
        })
        .await;
        let mut fake = FakeLibrary::new("album");
        fake.play = Some(Ok(BridgePlayOutcome::Playing));
        fake.queue_add = Some(Ok(std::num::NonZeroU32::new(3)));
        fake.album_writes.write = Some(Ok(()));
        library(&mut fake);
        let preset = fake.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let handle = window.app.host.prepared(Arc::new(fake)).open(false).unwrap();
        let view = window.window;
        let fixture = Rc::new(RefCell::new(None));
        let made = fixture.clone();
        window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |page, window, cx| {
                    let actions = TrackActionsFixture::new(
                        handle,
                        preset,
                        page.stack.clone(),
                        page.theme.clone(),
                        window,
                        cx,
                    );
                    let bounds = page.bounds.clone();
                    let columns = cx.new(|cx| Columns::new(actions.actions.clone(), bounds, cx));
                    columns.update(cx, |columns, cx| {
                        columns.show(RELEASE, false, &track_list, window, cx);
                    });
                    page.columns = Some(columns.clone());
                    cx.notify();
                    *made.borrow_mut() = Some((actions.ui, actions.alert, columns));
                })
            })
            .unwrap();
        window.app.settle().unwrap();
        let (ui, alert, columns) = fixture.borrow_mut().take().expect("the page was made");
        let bounds = window.app.cx.read(|cx| view.read(cx).unwrap().bounds.clone());
        Self { window, ui, alert, columns, bounds }
    }

    /// The page's next answer: the release's tracks as they are now.
    fn show(&mut self, budget: WorkBudget, track_list: BridgeAlbumTrackList) {
        let (window, columns) = (self.window.window, self.columns.clone());
        self.window.app.counted(budget, |app| {
            app.cx
                .update(|cx| {
                    window.update(cx, |_, window, cx| {
                        columns.update(cx, |columns, cx| {
                            columns.show(RELEASE, false, &track_list, window, cx);
                        });
                    })
                })
                .unwrap();
        });
    }

    fn center(&mut self, id: &'static str) -> Point<Pixels> {
        let bounds = self.window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("the window draws no {id}")).center()
    }

    /// Click the title side of the row of `number`, which is no control.
    fn click_row(&mut self, budget: WorkBudget, number: usize, modifiers: Modifiers) {
        let at = self.center(row(number));
        self.window.counted(budget, |window| window.visual.simulate_click(at, modifiers));
    }

    fn open_menu(&mut self, number: usize) {
        let at = self.center(row(number));
        self.window.input("Open a row's menu", |window| {
            window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
            window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        });
    }

    /// Rest the pointer on the row of `number` until it fills.
    fn rest_pointer_on(&mut self, number: usize) {
        let at = self.center(row(number));
        self.window.counted(WorkBudget::discrete("Point at a row"), |window| {
            window.visual.simulate_mouse_move(at, None, Modifiers::none());
            window.visual.executor().advance_clock(Duration::from_millis(50));
        });
    }

    /// Press the control or menu line `id`, after which the window draws once
    /// for each of `answers`.
    fn press_line(&mut self, id: &'static str, answers: usize) {
        self.window.counted(album_page_press("Press a line", answers), |window| window.click(id));
    }

    /// Control-click the rows of `numbers`, one after another.
    fn pick<const N: usize>(&mut self, numbers: [usize; N]) {
        for number in numbers {
            self.click_row(album_page_press("Pick a track", 0), number, Modifiers::control());
        }
    }

    /// The names of the images and controls that the row of `number` paints.
    fn row_labels(&mut self, number: usize) -> Vec<String> {
        let bounds = self.window.input.visual.debug_bounds(row(number));
        let bounds = bounds.expect("the row is drawn");
        let painted = self.window.input.painted_elements();
        painted
            .into_iter()
            .filter(|(.., at)| bounds.contains(&at.center()))
            .map(|(_, label, _)| label)
            .collect()
    }

    /// Whether the last frame drew a heart on a row. The window's accessibility tree is
    /// active.
    fn draws_a_heart(&mut self) -> bool {
        self.window.input.read_aria().iter().any(|aria| aria["label"] == "Hearted")
    }

    /// The numbers, among the first `count`, of the rows that paint the picked
    /// fill.
    fn picked_rows(&mut self, count: usize) -> Vec<usize> {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let tint: Background = theme.accent().opacity(ThemeOpacity::TINT).into();
        let visual = &mut self.window.input.visual;
        let (quads, scale) =
            visual.update(|window, _| (window.painted_quads(), window.scale_factor()));
        (1..=count)
            .filter(|number| {
                let bounds = visual.debug_bounds(row(*number)).expect("the row is drawn");
                let bounds = bounds.scale(scale);
                quads
                    .iter()
                    .any(|quad| quad.background == tint && bounds.contains(&quad.bounds.center()))
            })
            .collect()
    }

    fn finish(self) {
        // The columns' reads close as the window drops the last hold on them.
        let Self { window, columns, .. } = self;
        drop(columns);
        window.finish();
    }
}
