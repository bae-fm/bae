use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    sync::{mpsc::SyncSender, Arc},
    time::{Duration, Instant},
};

use bae_gpui_fake_core::{FakeBridgeHost, OwedAnswers};
use gpui::{
    canvas, div, fill, point, prelude::*, px, rgb, size, App, AsyncApp, Bounds, Context, Entity,
    GpuSpecs, MouseMoveEvent, PlatformInput, Render, Window, WindowBounds, WindowOptions,
};
use serde::Serialize;

use crate::trace::{Action, Change, Dispatch, Pose, RefreshRate};

const SAMPLES: u32 = 120;
const RECTANGLE_START: f32 = 24.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    Control,
    NativeDrag,
    OutputMove,
}

impl Scene {
    pub const NAMES: [&str; 3] = ["control", "native-drag", "output-move"];

    pub fn named(name: &str) -> Option<Self> {
        match name {
            "control" => Some(Self::Control),
            "native-drag" => Some(Self::NativeDrag),
            "output-move" => Some(Self::OutputMove),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Control => Self::NAMES[0],
            Self::NativeDrag => Self::NAMES[1],
            Self::OutputMove => Self::NAMES[2],
        }
    }
}

pub struct SceneScript {
    pub name: &'static str,
    pub fixture_name: &'static str,
    pub fixture: fn() -> FakeBridgeHost,
    pub initial_width: u32,
    pub initial_height: u32,
    pub steps: Vec<Step>,
    pub observe_native_change: fn(Viewport, Viewport) -> bool,
    pub final_condition: fn(Viewport, Viewport, bool) -> bool,
}

/// One input, which the recorder dispatches on the refresh callback that `slot`
/// counts to.
pub struct Step {
    pub slot: u32,
    pub revision: u64,
    pub input: PlatformInput,
}

impl Scene {
    fn script(self) -> SceneScript {
        let (observe_native_change, final_condition): (
            fn(Viewport, Viewport) -> bool,
            fn(Viewport, Viewport, bool) -> bool,
        ) = match self {
            Self::Control => (|_, _| false, |_, _, _| true),
            Self::NativeDrag => (
                |initial, current| current.width.saturating_sub(initial.width) >= 80,
                |initial, current, changed| changed && current.width == initial.width,
            ),
            Self::OutputMove => (
                |initial, current| {
                    initial
                        .output
                        .zip(current.output)
                        .is_some_and(|(before, after)| before != after)
                },
                |initial, current, changed| changed && current.output == initial.output,
            ),
        };
        SceneScript {
            name: self.name(),
            fixture_name: "one-library",
            fixture: FakeBridgeHost::device_with_a_library,
            initial_width: 640,
            initial_height: 480,
            steps: (1..=SAMPLES)
                .map(|slot| Step {
                    slot,
                    revision: u64::from(slot),
                    input: PlatformInput::MouseMove(MouseMoveEvent {
                        position: point(px(RECTANGLE_START + 3.0 * slot as f32), px(72.0)),
                        ..MouseMoveEvent::default()
                    }),
                })
                .collect(),
            observe_native_change,
            final_condition,
        }
    }
}

#[derive(Clone, Copy, Serialize)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub output: Option<u64>,
    pub refresh_ns: Option<u64>,
    pub active: bool,
    pub visible: bool,
}

impl Viewport {
    fn read(window: &Window, cx: &App) -> Self {
        let size = window.viewport_size();
        Self {
            width: f32::from(size.width).round() as u32,
            height: f32::from(size.height).round() as u32,
            scale: window.scale_factor(),
            output: window.display(cx).map(|display| display.id().into()),
            refresh_ns: window.refresh_interval(cx).map(|period| period.as_nanos() as u64),
            active: window.is_window_active(),
            visible: window.is_visible(),
        }
    }

    fn pose(self, revision: u64) -> Pose {
        Pose {
            revision,
            logical_width: self.width,
            logical_height: self.height,
            output: self.output,
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum DriverEvent {
    Ready {
        scene: &'static str,
        fixture: &'static str,
        window: u64,
        viewport: Viewport,
        gpu: Option<GpuSpecs>,
    },
    Start {
        scene: &'static str,
        at_ns: u64,
    },
    Change {
        scene: &'static str,
        slot: u32,
        at_ns: u64,
        viewport: Viewport,
    },
    Complete {
        scene: &'static str,
        completed: bool,
    },
}

pub struct SceneRun {
    scene: &'static str,
    fixture_name: &'static str,
    action: Option<Action>,
    steps: VecDeque<Step>,
    next_change: usize,
    refresh_callbacks: u32,
    observe_native_change: fn(Viewport, Viewport) -> bool,
    final_condition: fn(Viewport, Viewport, bool) -> bool,
    answers: OwedAnswers,
    events: Option<SyncSender<DriverEvent>>,
    losses: u64,
    started: Option<Started>,
    observed_native_change: bool,
    completed: bool,
    ended: bool,
}

/// The first refresh callback on which the window was active and visible.
#[derive(Clone, Copy)]
struct Started {
    at: Instant,
    viewport: Viewport,
}

pub struct SceneResult {
    pub action: Action,
    pub lost_events: u64,
    pub completed: bool,
    pub fixture_failure: Option<String>,
}

impl SceneRun {
    pub async fn open(
        scene: Scene,
        rate: RefreshRate,
        events: SyncSender<DriverEvent>,
        cx: &mut AsyncApp,
    ) -> gpui::Result<Rc<RefCell<Self>>> {
        Self::open_script(scene.script(), rate, events, cx, |window, cx, _, run| {
            window.set_window_title("bae motion recorder");
            cx.new(|_| Rectangle { revision: 0, run })
        })
        .await
    }

    pub async fn open_script<V: Render + 'static>(
        script: SceneScript,
        rate: RefreshRate,
        events: SyncSender<DriverEvent>,
        cx: &mut AsyncApp,
        root: impl FnOnce(&mut Window, &mut App, Arc<FakeBridgeHost>, Rc<RefCell<Self>>) -> Entity<V>
            + 'static,
    ) -> gpui::Result<Rc<RefCell<Self>>> {
        let fixture = Arc::new((script.fixture)());
        let action = Action {
            name: script.name.to_owned(),
            rate,
            baseline_draw: None,
            changes: script
                .steps
                .iter()
                .map(|step| Change {
                    slot: step.slot,
                    due_ns: (f64::from(step.slot) * rate.period_ns()).round() as u64,
                    dispatch: None,
                })
                .collect(),
        };
        let run = Rc::new(RefCell::new(Self {
            scene: script.name,
            fixture_name: script.fixture_name,
            action: Some(action),
            steps: script.steps.into(),
            next_change: 0,
            refresh_callbacks: 0,
            observe_native_change: script.observe_native_change,
            final_condition: script.final_condition,
            answers: fixture.line.clone(),
            events: Some(events),
            losses: 0,
            started: None,
            observed_native_change: false,
            completed: false,
            ended: false,
        }));
        let run_in_window = Rc::clone(&run);
        let options = cx.update(|cx| WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(script.initial_width as f32), px(script.initial_height as f32)),
                cx,
            ))),
            ..WindowOptions::default()
        });
        let window = cx
            .open_window(options, move |window, cx| root(window, cx, fixture, run_in_window))
            .await?;
        window.update(cx, |_, window, cx| {
            window.set_app_id("fm.bae.motion");
            window.activate_window();
            arm(window, window.window_handle(), Rc::clone(&run));
            let deadline = cx.background_executor().timer(Duration::from_secs(15));
            let run = Rc::clone(&run);
            cx.spawn(async move |_, cx| {
                deadline.await;
                cx.update(|cx| run.borrow_mut().end(false, cx));
            })
            .detach();
        })?;
        Ok(run)
    }

    fn emit(&mut self, event: DriverEvent) {
        if let Some(events) = &self.events {
            if events.try_send(event).is_err() {
                self.losses += 1;
            }
        }
    }

    fn end(&mut self, completed: bool, cx: &App) {
        if self.ended {
            return;
        }
        self.completed = completed;
        self.ended = true;
        cx.quit();
    }

    pub fn take_result(&mut self) -> SceneResult {
        let scene = self.scene;
        let completed = self.completed;
        self.emit(DriverEvent::Complete { scene, completed });
        drop(self.events.take());
        SceneResult {
            action: self.action.take().expect("scene result taken twice"),
            lost_events: self.losses,
            completed,
            fixture_failure: self.answers.check_for_failure().err(),
        }
    }
}

fn arm(window: &Window, handle: gpui::AnyWindowHandle, run: Rc<RefCell<SceneRun>>) {
    window.on_next_frame(move |window, cx| {
        let frame_time = Instant::now();
        let now = window.motion_elapsed(frame_time).expect("active capture");
        let viewport = Viewport::read(window, cx);
        let mut state = run.borrow_mut();
        let scene = state.scene;
        if state.ended {
            return;
        }
        if state.started.is_none() && viewport.active && viewport.visible {
            state.started = Some(Started { at: frame_time, viewport });
            let fixture = state.fixture_name;
            state.emit(DriverEvent::Ready {
                scene,
                fixture,
                window: handle.window_id().as_u64(),
                viewport,
                gpu: window.gpu_specs(),
            });
            state.emit(DriverEvent::Start { scene, at_ns: now });
        }

        if let Some(started) = state.started {
            state.refresh_callbacks += u32::from(frame_time > started.at);
            state.observed_native_change |=
                (state.observe_native_change)(started.viewport, viewport);
            if let Some(step) = state.steps.front() {
                if state.refresh_callbacks >= step.slot {
                    let step = state.steps.pop_front().expect("ready step");
                    let index = state.next_change;
                    let dispatch_ns =
                        window.motion_elapsed(Instant::now()).expect("active capture");
                    let change =
                        &mut state.action.as_mut().expect("active scene action").changes[index];
                    let due = started.at + Duration::from_nanos(change.due_ns);
                    change.dispatch = Some(Dispatch {
                        at_ns: dispatch_ns,
                        pose: viewport.pose(step.revision),
                        request: window
                            .motion_request()
                            .expect("an input dispatches in a frame request"),
                        draw: None,
                    });
                    change.due_ns =
                        window.motion_elapsed(due).expect("scene start follows capture start");
                    state.next_change += 1;
                    drop(state);
                    window.dispatch_event(step.input, cx);
                    run.borrow_mut().emit(DriverEvent::Change {
                        scene,
                        slot: step.slot,
                        at_ns: dispatch_ns,
                        viewport,
                    });
                    arm(window, handle, run);
                    return;
                }
            } else {
                let completed = (state.final_condition)(
                    started.viewport,
                    viewport,
                    state.observed_native_change,
                );
                state.end(completed, cx);
                return;
            }
        }
        drop(state);
        arm(window, handle, run);
    });
}

struct Rectangle {
    revision: u64,
    run: Rc<RefCell<SceneRun>>,
}

impl Render for Rectangle {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let revision = self.revision;
        let run = Rc::clone(&self.run);
        div()
            .size_full()
            .bg(rgb(0x19191c))
            .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, cx| {
                let x = f32::from(event.position.x);
                let revision = ((x - RECTANGLE_START) / 3.0).round() as u64;
                let expected = run
                    .borrow()
                    .action
                    .as_ref()
                    .expect("active scene action")
                    .changes
                    .iter()
                    .rev()
                    .find(|change| change.dispatch.is_some())
                    .map(|change| u64::from(change.slot));
                if Some(revision) == expected && this.revision != revision {
                    this.revision = revision;
                    cx.notify();
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| {
                        window.paint_quad(fill(
                            Bounds::new(
                                bounds.origin
                                    + point(px(RECTANGLE_START + 3.0 * revision as f32), px(48.0)),
                                size(px(36.0), px(36.0)),
                            ),
                            rgb(0x82c8ff),
                        ));
                        let pose = Viewport::read(window, cx).pose(revision);
                        window.record_motion_pose(
                            pose.revision,
                            pose.logical_width,
                            pose.logical_height,
                            pose.output,
                        );
                    },
                )
                .size_full(),
            )
    }
}
