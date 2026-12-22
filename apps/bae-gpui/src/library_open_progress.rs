use std::{
    borrow::Cow,
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings, text, theme::GpuiWindowTheme, BridgeError, BridgeFastValue,
    BridgeFastValueChange, BridgeMessage,
};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::FastStream;
#[cfg(debug_assertions)]
use bae_gpui_bae_kit_views::view_work_counter::{ElementWork, ViewWorkCounter};
use bae_gpui_bae_kit_views::{FastValueGlide, GlideFrames};
use bae_gpui_components::{GpuiProgress, ProgressFill};
use gpui::{px, App, AppContext, Context, Entity, IntoElement, Render, Styled, Task, Window};

const SWEEP: Duration = Duration::from_millis(1200);

pub(super) enum LibraryWork {
    Opening,
    Closing,
}

pub(super) struct LibraryOpenProgress {
    graphic: Entity<ProgressGraphic>,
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
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        root: &super::RootView<H>,
        cx: &mut Context<super::RootView<H>>,
    ) -> (Entity<Self>, ProgressRead) {
        let graphic = cx.new(|cx: &mut Context<ProgressGraphic>| {
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            ProgressGraphic {
                work,
                key: None,
                strings: root.strings.clone(),
                theme: root.theme.clone(),
                step: StepProgress::Sweeping { began: cx.background_executor().now() },
                frame: GlideFrames::default(),
            }
        });
        let view = cx.new(|cx: &mut Context<Self>| {
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            Self { graphic: graphic.clone(), theme: root.theme.clone() }
        });
        let read = source.clone();
        let weak = view.downgrade();
        let graphic = graphic.downgrade();
        let reporter = root.reporter.clone();
        let task = cx.spawn(async move |_, cx| loop {
            match read.clone().next().await {
                Ok(changes) => {
                    let Some(change) = changes.into_iter().find(|change| change.key.is_empty())
                    else {
                        let detail = "The library progress batch does not contain its key";
                        super::diagnostics::report_app_bug(
                            &reporter,
                            "Read library progress",
                            detail,
                            detail,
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
                    let Ok(new_step) =
                        graphic.update(cx, |graphic, cx| graphic.set_progress(key, fraction, cx))
                    else {
                        break;
                    };
                    if new_step && weak.update(cx, |_, cx| cx.notify()).is_err() {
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
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let label = self.graphic.read(cx).label(cx).into();
        GpuiProgress::labelled(label, self.graphic.clone(), theme, cx).w_full().max_w(px(360.))
    }
}

enum StepProgress {
    Sweeping { began: Instant },
    Counted(FastValueGlide),
}

struct ProgressGraphic {
    work: LibraryWork,
    key: Option<String>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    step: StepProgress,
    frame: GlideFrames,
}

impl ProgressGraphic {
    fn label(&self, cx: &App) -> Cow<'static, str> {
        let strings = self.strings.read(cx);
        match &self.key {
            Some(key) => strings.message(&BridgeMessage { key: key.clone(), args: Vec::new() }),
            None => match self.work {
                LibraryWork::Opening => text!(strings, Localizable, "Opening the library…"),
                LibraryWork::Closing => text!(strings, Localizable, "Closing the library…"),
            },
        }
    }

    fn set_progress(
        &mut self,
        key: Option<String>,
        fraction: Option<f32>,
        cx: &mut Context<Self>,
    ) -> bool {
        let new_step = self.key != key;
        self.key = key;
        let now = cx.background_executor().now();
        self.step = match fraction {
            Some(fraction) => {
                let mut glide = match &self.step {
                    StepProgress::Counted(glide) => glide.clone(),
                    StepProgress::Sweeping { .. } => FastValueGlide::default(),
                };
                glide.set(Some(fraction), new_step || cx.reduce_motion(), now);
                StepProgress::Counted(glide)
            }
            None => match self.step {
                StepProgress::Sweeping { began } if !new_step => StepProgress::Sweeping { began },
                _ => StepProgress::Sweeping { began: now },
            },
        };
        cx.notify();
        new_step
    }

    fn glide(&self) -> Option<&FastValueGlide> {
        match &self.step {
            StepProgress::Counted(glide) => Some(glide),
            StepProgress::Sweeping { .. } => None,
        }
    }
}

impl Render for ProgressGraphic {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let now = cx.background_executor().now();
        let reduce_motion = cx.reduce_motion();
        let theme = self.theme.read(cx).theme();
        let (progress, advancing) = match &self.step {
            StepProgress::Sweeping { began } => {
                let phase = if reduce_motion {
                    0.
                } else {
                    (now.duration_since(*began).as_secs_f32() / SWEEP.as_secs_f32()).fract()
                };
                let start = phase * 0.7;
                (ProgressFill::Sweeping(start..start + 0.3), !reduce_motion)
            }
            StepProgress::Counted(glide) => {
                let fraction = glide.sample(now, reduce_motion);
                (
                    ProgressFill::Counted(fraction.expect("a counted step supplies a fraction")),
                    glide.is_moving(now, reduce_motion),
                )
            }
        };
        let counted = match progress {
            ProgressFill::Counted(fraction) => Some(fraction),
            ProgressFill::Sweeping(_) => None,
        };
        let graphic = cx.weak_entity();
        let frame = self.frame.clone();
        // The bar redraws in fixed bounds while its sibling text stays in place.
        GpuiProgress::bar(
            "library-progress",
            self.label(cx).into(),
            progress,
            theme,
            move |bar, window, cx| {
                #[cfg(debug_assertions)]
                ViewWorkCounter::element(window, cx, "Library progress", ElementWork::Paint);
                if let Some(fraction) = counted {
                    frame.paint(
                        bar.size.width,
                        Some(fraction),
                        advancing,
                        graphic,
                        Self::glide,
                        window,
                        cx,
                    );
                } else if advancing {
                    window.request_animation_frame();
                }
            },
            cx,
        )
    }
}
