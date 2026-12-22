use std::sync::Arc;

use bae_gpui_bae_kit::{text, BridgeFastValueChange, BridgeMessage};
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_store::{FastStream, LibraryProgress};
use bae_gpui_bae_kit_views::GpuiSpinner;
use bae_gpui_components::{GpuiProgressContainer, ProgressFill, ProgressLook, ProgressStep};
use gpui::{AppContext, Context, Entity, IntoElement};

pub(super) enum LibraryWork {
    Opening,
    Closing,
    FinishingRemovals,
}

pub(super) struct LibraryOpenProgress;

impl LibraryOpenProgress {
    pub(super) fn follow<H: LibraryHost>(
        work: LibraryWork,
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        root: &super::RootView<H>,
        cx: &mut Context<super::RootView<H>>,
    ) -> (Entity<GpuiProgressContainer>, LibraryProgress) {
        let on_error = |error, _: &mut gpui::App| {
            super::diagnostics::log_failure("Read library progress", &error);
        };
        let progress = match work {
            LibraryWork::Opening => LibraryProgress::opening(source, on_error, cx),
            LibraryWork::Closing => LibraryProgress::closing(source, on_error, cx),
            LibraryWork::FinishingRemovals => LibraryProgress::setup(source, on_error, cx),
        };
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
                        LibraryWork::FinishingRemovals => {
                            text!(strings, Core, "core.library.setup_step.finishing_removals")
                        }
                    };
                    GpuiSpinner::new(label, theme.read(cx).theme()).into_any_element()
                },
                cx,
            )
        });
        GpuiProgressContainer::follow(
            &view,
            progress.steps(),
            Vec::new(),
            |step| ProgressStep {
                message: BridgeMessage { key: step.key.clone(), args: Vec::new() },
                fill: step.fraction.map_or(ProgressFill::Indeterminate, |fraction| {
                    ProgressFill::Counted(fraction as f32)
                }),
            },
            cx,
        );
        (view, progress)
    }
}
