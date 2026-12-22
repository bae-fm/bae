use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeFastValue, BridgeMessage,
};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::FastStream;
use gpui::{
    canvas, fill, point, px, size, AppContext, Bounds, Context, Entity, IntoElement, ParentElement,
    Render, Styled, Task, TextAlign, TextRun, Window,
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
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            ProgressGraphic {
                strings: root.strings.clone(),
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
                        continue;
                    };
                    let (key, count) = match change.value {
                        Some(BridgeFastValue::OpenProgress { progress }) => {
                            let count = progress
                                .fraction
                                .map(|fraction| (progress.done, progress.total, fraction as f32));
                            (Some(progress.key), count)
                        }
                        Some(BridgeFastValue::ClosingStep { progress }) => {
                            (Some(progress.key), None)
                        }
                        _ => (None, None),
                    };
                    let Ok(new_step) = weak.update(cx, |view, cx| {
                        if view.key == key {
                            return false;
                        }
                        view.key = key;
                        cx.notify();
                        true
                    }) else {
                        break;
                    };
                    if graphic
                        .update(cx, |graphic, cx| {
                            graphic.set_progress(count, new_step, cx);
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
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .w_full()
            .max_w(px(360.))
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(label)
            .child(self.graphic.clone())
    }
}

enum StepProgress {
    Sweeping { began: Instant },
    Counted { done: u64, total: u64, began: Instant, from: f32, to: f32 },
}

impl StepProgress {
    fn fraction(&self, now: Instant) -> f32 {
        match self {
            Self::Sweeping { .. } => 0.,
            Self::Counted { began, from, to, .. } => {
                let phase =
                    (now.duration_since(*began).as_secs_f32() / GLIDE.as_secs_f32()).min(1.);
                from + (to - from) * phase
            }
        }
    }
}

struct ProgressGraphic {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    step: StepProgress,
}

impl ProgressGraphic {
    fn set_progress(
        &mut self,
        count: Option<(u64, u64, f32)>,
        new_step: bool,
        cx: &mut Context<Self>,
    ) {
        let now = Instant::now();
        self.step = match count {
            Some((done, total, fraction)) => StepProgress::Counted {
                done,
                total,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let style = GpuiThemeTextStyle::DETAIL;
        let line_height = style.line_height.unwrap_or(style.size);
        let (label, start, end, moving) = match &self.step {
            StepProgress::Sweeping { began } => {
                let phase = if reduce_motion {
                    0.
                } else {
                    (now.duration_since(*began).as_secs_f32() / SWEEP.as_secs_f32()).fract()
                };
                (None, phase * 0.7, phase * 0.7 + 0.3, !reduce_motion)
            }
            StepProgress::Counted { done, total, began, from, to } => {
                let label = text!(strings, Core, "ui.gpui.library_progress.count", *done, *total);
                let run = TextRun {
                    len: label.len(),
                    font: style.font(),
                    color: theme.color(GpuiThemeColor::TEXT_SECONDARY).into(),
                    ..TextRun::default()
                };
                let line = window.text_system().shape_line(
                    label.into_owned().into(),
                    style.size,
                    &[run],
                    None,
                );
                let fraction = if reduce_motion { *to } else { self.step.fraction(now) };
                (
                    Some(line),
                    0.,
                    fraction,
                    !reduce_motion && from != to && now.duration_since(*began) < GLIDE,
                )
            }
        };
        let track = theme.color(GpuiThemeColor::INSET_PANEL);
        let accent = theme.accent();
        // The bar and its count paint into the same bounds throughout a step.
        // GPUI exposes scene animation for SVG sprites, with canvas paint for quads and text.
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let bar = Bounds::new(bounds.origin, size(bounds.size.width, ThemeSpace::COMPACT));
                let radius = ThemeSpace::COMPACT / 2.;
                window.paint_quad(fill(bar, track).corner_radii(radius));
                let fill_bounds = Bounds::new(
                    bar.origin + point(bar.size.width * start, px(0.)),
                    size(bar.size.width * (end - start), bar.size.height),
                );
                if end > start {
                    window.paint_quad(fill(fill_bounds, accent).corner_radii(radius));
                }
                if let Some(line) = label {
                    let origin = point(bounds.origin.x, bar.bottom() + ThemeSpace::COMPACT);
                    if let Err(error) = line.paint(
                        origin,
                        line_height,
                        TextAlign::Right,
                        Some(bounds.size.width),
                        window,
                        cx,
                    ) {
                        super::diagnostics::log_failure(
                            "Draw the library progress count",
                            error.as_ref(),
                        );
                    }
                }
                if moving {
                    window.request_animation_frame();
                }
            },
        )
        .w_full()
        .h(ThemeSpace::COMPACT * 2. + line_height)
    }
}
