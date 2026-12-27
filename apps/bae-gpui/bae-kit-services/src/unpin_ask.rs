use std::future::Future;

use bae_gpui_bae_kit::BridgeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpinAnswer {
    Confirm { dont_show_again: bool },
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpinStep {
    StopAsking,
    Unpin,
}

pub struct UnpinAsk;

impl UnpinAsk {
    pub const WITHOUT_ASKING: &'static [UnpinStep] = &[UnpinStep::Unpin];

    pub fn steps(answer: UnpinAnswer) -> &'static [UnpinStep] {
        match answer {
            UnpinAnswer::Confirm { dont_show_again: true } => {
                &[UnpinStep::StopAsking, UnpinStep::Unpin]
            }
            UnpinAnswer::Confirm { dont_show_again: false } => Self::WITHOUT_ASKING,
            UnpinAnswer::Cancel => &[],
        }
    }

    pub async fn run<Save, Unpin, Unpinned>(
        steps: &[UnpinStep],
        mut stop_asking: impl FnMut() -> Save,
        mut unpin: impl FnMut() -> Unpin,
    ) -> Result<Option<Unpinned>, BridgeError>
    where
        Save: Future<Output = Result<(), BridgeError>>,
        Unpin: Future<Output = Result<Unpinned, BridgeError>>,
    {
        let mut unpinned = None;
        for step in steps {
            match step {
                UnpinStep::StopAsking => stop_asking().await?,
                UnpinStep::Unpin => unpinned = Some(unpin().await?),
            }
        }
        Ok(unpinned)
    }
}
