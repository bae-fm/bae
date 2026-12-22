use std::sync::Arc;

use bae_gpui_bae_kit::{text, BridgeError, BridgeFastValue, BridgeFastValueChange, BridgeMessage};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::FastStream;
use bae_gpui_bae_kit_views::GpuiSpinner;
use bae_gpui_components::{GpuiProgressContainer, ProgressFill, ProgressLook, ProgressStep};
use gpui::{AppContext, Context, Entity, IntoElement, Task};

pub(super) enum LibraryWork {
    Opening,
    Closing,
}

pub(super) struct LibraryOpenProgress;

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
    ) -> (Entity<GpuiProgressContainer>, ProgressRead) {
        let theme = root.theme.clone();
        let view = cx.new(|cx| {
            GpuiProgressContainer::new(
                root.strings.clone(),
                theme.clone(),
                ProgressLook::Stage,
                move |strings, cx| {
                    let label = match work {
                        LibraryWork::Opening => text!(strings, Localizable, "Opening the library…"),
                        LibraryWork::Closing => text!(strings, Localizable, "Closing the library…"),
                    };
                    GpuiSpinner::new(label, theme.read(cx).theme()).into_any_element()
                },
                cx,
            )
        });
        let read = source.clone();
        let weak = view.downgrade();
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
                    let step = match change.value {
                        Some(BridgeFastValue::OpenProgress { progress }) => Some(ProgressStep {
                            message: BridgeMessage { key: progress.key, args: Vec::new() },
                            fill: progress
                                .fraction
                                .map_or(ProgressFill::Indeterminate, |fraction| {
                                    ProgressFill::Counted(fraction as f32)
                                }),
                        }),
                        Some(BridgeFastValue::ClosingStep { progress }) => {
                            Some(ProgressStep::closing(&progress))
                        }
                        _ => None,
                    };
                    if weak.update(cx, |view, cx| view.show(step, false, cx)).is_err() {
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
