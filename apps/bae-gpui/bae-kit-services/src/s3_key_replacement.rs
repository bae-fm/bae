use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeAccessKeyOutcome, BridgeCancellation, BridgeError};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::Context;

pub trait S3KeyCalls: Send + Sync + 'static {
    fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = Result<BridgeAccessKeyOutcome, BridgeError>> + Send;
}

#[derive(Debug, PartialEq, Eq)]
pub enum S3KeyFailure {
    Refused,
    Failed(BridgeError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum S3KeyLine {
    Saved { old_key: Option<String> },
    Failed(BridgeError),
}

#[derive(Default)]
pub struct S3KeyFields {
    pub access_key: String,
    pub secret_key: String,
    pub failure: Option<S3KeyFailure>,
}

struct Checking {
    request: u64,
    cancel: Arc<BridgeCancellation>,
    fields: S3KeyFields,
}

impl Drop for Checking {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

enum Sheet {
    Fields(S3KeyFields),
    Checking(Checking),
}

#[derive(Default)]
pub struct S3KeyReplacement {
    sheet: Option<Sheet>,
    request: u64,
    line: Option<S3KeyLine>,
}

impl S3KeyReplacement {
    pub fn is_open(&self) -> bool {
        self.sheet.is_some()
    }

    pub fn fields(&self) -> Option<&S3KeyFields> {
        match &self.sheet {
            Some(Sheet::Fields(fields)) => Some(fields),
            _ => None,
        }
    }

    pub fn is_checking(&self) -> bool {
        matches!(self.sheet, Some(Sheet::Checking(_)))
    }

    pub fn line(&self) -> Option<&S3KeyLine> {
        self.line.as_ref()
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        if self.sheet.is_none() {
            self.sheet = Some(Sheet::Fields(S3KeyFields::default()));
            cx.notify();
        }
    }

    pub fn save(
        &mut self,
        access_key: String,
        secret_key: String,
        calls: Arc<impl S3KeyCalls>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.sheet, Some(Sheet::Fields(_)))
            || access_key.is_empty()
            || secret_key.is_empty()
        {
            return;
        }
        self.request += 1;
        let request = self.request;
        let cancel = BridgeCancellation::new();
        let check = calls.use_access_key(access_key.clone(), secret_key.clone(), cancel.clone());
        self.sheet = Some(Sheet::Checking(Checking {
            request,
            cancel,
            fields: S3KeyFields { access_key, secret_key, failure: None },
        }));
        let mut command = unanswered.command();
        // Cancel stops the provider check. The command still reports a result if the check passed.
        cx.spawn(async move |owner, cx| {
            let outcome = match command.run(check).await {
                Ok(outcome) => outcome,
                Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {
                    BridgeAccessKeyOutcome::Cancelled
                }
                Err(error) => BridgeAccessKeyOutcome::Failed { error },
            };
            owner.update_unless_released(cx, |model, cx| model.finish(request, outcome, cx));
            drop(command);
        })
        .detach();
        cx.notify();
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.sheet.take().is_some() {
            cx.notify();
        }
    }

    pub fn dismiss_line(&mut self, cx: &mut Context<Self>) {
        if self.line.take().is_some() {
            cx.notify();
        }
    }

    fn finish(&mut self, request: u64, outcome: BridgeAccessKeyOutcome, cx: &mut Context<Self>) {
        let waiting =
            matches!(&self.sheet, Some(Sheet::Checking(check)) if check.request == request);
        match outcome {
            BridgeAccessKeyOutcome::Saved { replaced } => {
                self.line = Some(S3KeyLine::Saved { old_key: replaced });
                if waiting {
                    self.sheet = None;
                }
            }
            BridgeAccessKeyOutcome::Refused if waiting => self.show_fields(S3KeyFailure::Refused),
            BridgeAccessKeyOutcome::Failed { error } if waiting => {
                self.show_fields(S3KeyFailure::Failed(error))
            }
            BridgeAccessKeyOutcome::Failed { error } => self.line = Some(S3KeyLine::Failed(error)),
            BridgeAccessKeyOutcome::Cancelled if waiting => self.sheet = None,
            BridgeAccessKeyOutcome::Refused | BridgeAccessKeyOutcome::Cancelled => return,
        }
        cx.notify();
    }

    fn show_fields(&mut self, failure: S3KeyFailure) {
        let Some(Sheet::Checking(mut check)) = self.sheet.take() else {
            unreachable!("The sheet was checking the key");
        };
        let mut fields = std::mem::take(&mut check.fields);
        fields.failure = Some(failure);
        self.sheet = Some(Sheet::Fields(fields));
    }
}
