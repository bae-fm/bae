use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeBootstrapStep, BridgeError, BridgeFastValue, BridgeFastValueChange};
use gpui::App;

use crate::{FastStream, LatestFeed, LatestStream};

#[derive(Clone, PartialEq)]
pub struct ProgressStep {
    pub key: String,
    pub fraction: Option<f64>,
}

pub struct LibraryProgress {
    steps: LatestStream<ProgressStep>,
    _feed: LatestFeed<ProgressStep>,
}

impl LibraryProgress {
    fn follow(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        step: fn(BridgeFastValue) -> Option<ProgressStep>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let (steps, feed) = LatestStream::feed(
            source,
            move |change| (change.key, change.value.and_then(step)),
            on_error,
            cx,
        );
        Self { steps, _feed: feed }
    }

    pub fn opening(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        Self::follow(
            source,
            |value| match value {
                BridgeFastValue::OpenProgress { progress } => {
                    Some(ProgressStep { key: progress.key, fraction: progress.fraction })
                }
                _ => None,
            },
            on_error,
            cx,
        )
    }

    pub fn closing(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        Self::follow(
            source,
            |value| match value {
                BridgeFastValue::ClosingStep { progress } => {
                    Some(ProgressStep { key: progress.key, fraction: None })
                }
                _ => None,
            },
            on_error,
            cx,
        )
    }

    pub fn setup(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        Self::follow(
            source,
            |value| match value {
                BridgeFastValue::SetupProgress { progress } => {
                    Some(ProgressStep { key: progress.key, fraction: progress.fraction })
                }
                _ => None,
            },
            on_error,
            cx,
        )
    }

    pub fn bootstrap(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        Self::follow(
            source,
            |value| match value {
                BridgeFastValue::BootstrapStep {
                    step: BridgeBootstrapStep::Opening { progress },
                } => Some(ProgressStep { key: progress.key, fraction: progress.fraction }),
                BridgeFastValue::BootstrapStep {
                    step: BridgeBootstrapStep::Loading { progress },
                } => Some(ProgressStep { key: progress.key, fraction: progress.fraction }),
                _ => None,
            },
            on_error,
            cx,
        )
    }

    pub fn steps(&self) -> &LatestStream<ProgressStep> {
        &self.steps
    }
}
