use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeErrorCategory, BridgeFastValue, BridgeMessage,
};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::FastStream;
use gpui::{
    canvas, fill, point, px, size, AppContext, Bounds, Context, Entity, IntoElement, ParentElement,
    Render, Styled, Task, Window,
};

const GLIDE: Duration = Duration::from_millis(250);
const SWEEP: Duration = Duration::from_millis(1200);

pub(super) enum LibraryWork {
    Opening,
    Closing,
}

pub(super) struct LibraryOpenProgress {
    work: LibraryWork,
    key: Option<String>,
    graphic: Entity<ProgressGraphic>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

pub(super) struct ProgressRead {
    cancel: Box<dyn Fn()>,
    _task: Task<()>,
}

impl Drop for ProgressRead {
    fn drop(&mut self) {
        (self.cancel)();
    }
}

impl LibraryOpenProgress {
    pub(super) fn follow<H: LibraryHost>(
        work: LibraryWork,
        source: Arc<impl FastStream>,
        root: &super::RootView<H>,
        cx: &mut Context<super::RootView<H>>,
    ) -> (Entity<Self>, ProgressRead) {
        let graphic = cx.new(|cx: &mut Context<ProgressGraphic>| {
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            ProgressGraphic {
                theme: root.theme.clone(),
                step: StepProgress::Sweeping { began: Instant::now() },
            }
        });
        let view = cx.new(|cx: &mut Context<Self>| {
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            Self {
                work,
                key: None,
                graphic: graphic.clone(),
                strings: root.strings.clone(),
                theme: root.theme.clone(),
            }
        });
        let read = source.clone();
        let weak = view.downgrade();
        let graphic = graphic.downgrade();
        let task = cx.spawn(async move |_, cx| loop {
            match read.clone().next().await {
                Ok(changes) => {
                    let Some(change) = changes.into_iter().find(|change| change.key.is_empty())
                    else {
                        let error = BridgeError::diagnostic(
                            BridgeErrorCategory::Internal,
                            "The library progress batch does not contain its key",
                        );
                        bae_gpui_bae_kit::diagnostics::report_error(
                            "Read library progress",
                            &error,
                        );
                        break;
                    };
                    let (key, fraction) = match change.value {
                        Some(BridgeFastValue::OpenProgress { progress }) => {
                            (Some(progress.key), progress.fraction.map(|fraction| fraction as f32))
                        }
                        Some(BridgeFastValue::ClosingStep { progress }) => {
                            (Some(progress.key), None)
                        }
                        _ => (None, None),
                    };
                    let Ok(new_step) = weak.update(cx, |view, cx| {
                        let new_step = view.key != key;
                        if new_step {
                            view.key = key;
                            cx.notify();
                        }
                        new_step
                    }) else {
                        break;
                    };
                    if graphic
                        .update(cx, |graphic, cx| {
                            graphic.set_progress(fraction, new_step, cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
                Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => break,
                Err(error) => {
                    super::diagnostics::log_failure("Read library progress", &error);
                    break;
                }
            }
        });
        (view, ProgressRead { cancel: Box::new(move || source.cancel()), _task: task })
    }
}

impl Render for LibraryOpenProgress {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let label = match &self.key {
            Some(key) => strings.message(&BridgeMessage { key: key.clone(), args: Vec::new() }),
            None => match self.work {
                LibraryWork::Opening => text!(strings, Localizable, "Opening the library…"),
                LibraryWork::Closing => text!(strings, Localizable, "Closing the library…"),
            },
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .max_w(px(360.))
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(label)
            .child(self.graphic.clone())
    }
}

enum StepProgress {
    Sweeping { began: Instant },
    Counted { began: Instant, from: f32, to: f32 },
}

impl StepProgress {
    fn fraction(&self, now: Instant) -> f32 {
        match self {
            Self::Sweeping { .. } => 0.,
            Self::Counted { began, from, to } => {
                let phase =
                    (now.duration_since(*began).as_secs_f32() / GLIDE.as_secs_f32()).min(1.);
                from + (to - from) * phase
            }
        }
    }
}

struct ProgressGraphic {
    theme: Entity<GpuiWindowTheme>,
    step: StepProgress,
}

impl ProgressGraphic {
    fn set_progress(&mut self, fraction: Option<f32>, new_step: bool, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.step = match fraction {
            Some(fraction) => StepProgress::Counted {
                began: now,
                from: if new_step { fraction } else { self.step.fraction(now) },
                to: fraction,
            },
            None => StepProgress::Sweeping { began: now },
        };
        cx.notify();
    }
}

impl Render for ProgressGraphic {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let theme = self.theme.read(cx).theme();
        let (start, end, moving) = match &self.step {
            StepProgress::Sweeping { began } => {
                let phase = if reduce_motion {
                    0.
                } else {
                    (now.duration_since(*began).as_secs_f32() / SWEEP.as_secs_f32()).fract()
                };
                (phase * 0.7, phase * 0.7 + 0.3, !reduce_motion)
            }
            StepProgress::Counted { began, from, to } => {
                let fraction = if reduce_motion { *to } else { self.step.fraction(now) };
                (0., fraction, !reduce_motion && from != to && now.duration_since(*began) < GLIDE)
            }
        };
        let track = theme.color(GpuiThemeColor::HAIRLINE);
        let accent = theme.accent();
        // The bar redraws in fixed bounds while its sibling text stays in place.
        canvas(
            |_, _, _| (),
            move |bar, (), window, _| {
                let radius = ThemeSpace::COMPACT / 2.;
                window.paint_quad(fill(bar, track).corner_radii(radius));
                let fill_bounds = Bounds::new(
                    bar.origin + point(bar.size.width * start, px(0.)),
                    size(bar.size.width * (end - start), bar.size.height),
                );
                if end > start {
                    window.paint_quad(fill(fill_bounds, accent).corner_radii(radius));
                }
                if moving {
                    window.request_animation_frame();
                }
            },
        )
        .w_full()
        .h(ThemeSpace::COMPACT)
    }
}
