use bae_gpui_bae_kit::{
    BridgeBootstrapStep, BridgeClosingProgress, BridgeOpenProgress, BridgeSetupProgress, BridgeStorageSetupProgress,
    SetupLine,
};

/// A step a long call runs, as a progress line shows it: its name, and how much of it is done,
/// none while there is nothing to count.
pub trait ProgressStep: Clone + PartialEq + 'static {
    /// The `Core` table key of the step's title: two steps with the same key have the same title,
    /// however their counts differ.
    fn key(&self) -> &str;
    fn fraction(&self) -> Option<f64>;
}

impl ProgressStep for BridgeOpenProgress {
    fn key(&self) -> &str {
        &self.key
    }

    fn fraction(&self) -> Option<f64> {
        self.fraction
    }
}

impl ProgressStep for BridgeClosingProgress {
    fn key(&self) -> &str {
        &self.key
    }

    /// A close's steps count nothing.
    fn fraction(&self) -> Option<f64> {
        None
    }
}

impl ProgressStep for BridgeStorageSetupProgress {
    fn key(&self) -> &str {
        &self.key
    }

    fn fraction(&self) -> Option<f64> {
        self.fraction
    }
}

impl ProgressStep for BridgeBootstrapStep {
    fn key(&self) -> &str {
        match self {
            Self::Opening { progress } => &progress.key,
            Self::Loading { progress } => &progress.key,
        }
    }

    fn fraction(&self) -> Option<f64> {
        match self {
            Self::Opening { progress } => progress.fraction,
            Self::Loading { progress } => progress.fraction,
        }
    }
}

impl ProgressStep for BridgeSetupProgress {
    fn key(&self) -> &str {
        &self.key
    }

    fn fraction(&self) -> Option<f64> {
        self.fraction
    }
}

impl ProgressStep for SetupLine {
    fn key(&self) -> &str {
        match self {
            Self::Step(progress) => progress.key(),
            Self::Storage(progress) => progress.key(),
        }
    }

    fn fraction(&self) -> Option<f64> {
        match self {
            Self::Step(progress) => progress.fraction(),
            Self::Storage(progress) => progress.fraction(),
        }
    }
}
