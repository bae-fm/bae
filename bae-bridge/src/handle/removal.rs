use super::*;

/// How a removal, or finishing the recorded ones, ended.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeLibraryRemoval {
    Removed,
    /// The library left its store, but this device's files for it remain.
    Unfinished {
        removal: BridgeUnfinishedRemoval,
    },
}

/// A recorded removal that never finished, with why. When `files_remain`,
/// the store is gone and `BridgeHost::finish_removals` deletes this device's
/// files for it; until then `BridgeHost::unfinished_removal` reports it,
/// across restarts. Otherwise the removal stopped before the store was
/// deleted: the library is still here and can be removed again.
#[derive(Clone, uniffi::Record)]
pub struct BridgeUnfinishedRemoval {
    pub error: BridgeError,
    pub files_remain: bool,
    /// Whether finishing the removals again can succeed, so an app offers
    /// *Retry*: files remain, and core says that trying again can get past
    /// `error`, or the keychain refused to delete the saved restore code.
    pub can_retry: bool,
}

/// What the person should know before removing a library from this device.
/// Both can hold at once.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeBeforeRemoval {
    /// The removal would discard edits or files this device hasn't sent.
    pub holds_unsent: bool,
    /// The name of the computer that keeps the library, when it last did not
    /// answer: this device then leaves the library without telling it, and
    /// stays in the library's list of devices.
    pub computer_away: Option<String>,
}

impl BridgeBeforeRemoval {
    pub(crate) fn from_core(before: bae_app_base::BeforeRemoval) -> Self {
        let bae_app_base::BeforeRemoval { unsent, computer_away } = before;
        Self { holds_unsent: !unsent.is_empty(), computer_away }
    }
}

impl BridgeLibraryRemoval {
    /// How a removal ended: done, stopped after the store was deleted with
    /// this device's files left, or failed with nothing deleted.
    pub(crate) fn from_core(
        removal: Result<(), bae_app_base::LibraryRemovalError>,
    ) -> Result<Self, BridgeError> {
        use bae_app_base::LibraryRemovalError as E;
        match removal {
            Ok(()) => Ok(Self::Removed),
            Err(error @ (E::Unfinished(_) | E::Deleting(_))) => Ok(Self::Unfinished {
                removal: BridgeUnfinishedRemoval::new(
                    BridgeError::categorized(error.category(), &error),
                    true,
                ),
            }),
            Err(
                error @ (E::Stop(_) | E::Count(_) | E::Record(_) | E::Store(_) | E::Closing { .. }),
            ) => Err(BridgeError::categorized(error.category(), &error)),
        }
    }

    /// How finishing the recorded removals ended: a failure of any kind
    /// leaves their files to delete.
    pub(crate) fn from_finishing(finished: Result<(), BridgeError>) -> Self {
        match finished {
            Ok(()) => Self::Removed,
            Err(error) => Self::Unfinished { removal: BridgeUnfinishedRemoval::new(error, true) },
        }
    }
}

impl BridgeUnfinishedRemoval {
    pub(crate) fn new(error: BridgeError, files_remain: bool) -> Self {
        // The person can allow what the keychain refused, and no other call
        // finishes the removal.
        let keychain_refused = matches!(
            &error,
            BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Keyring,
                ..
            }
        );
        let can_retry = files_remain
            && (keychain_refused || bae_bridge_shared::bridge_error_retry_can_help(&error));
        Self { error, files_remain, can_retry }
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl AppHandle {
    /// Stop services and leave the store before deleting its local files,
    /// discarding what this device hasn't uploaded. Each step it runs is
    /// written to `closing`'s stream, when the app shows the removal.
    pub async fn remove_library(
        self: std::sync::Arc<Self>,
        closing: Option<std::sync::Arc<crate::BridgeLibraryClosing>>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        let steps = crate::screens::ClosingFeed::new(closing).steps();
        self.runtime
            .clone()
            .run_to_completion(self.clone(), "remove library", move || async move {
                let removal = self.host.remove_open_library(&self.root, &steps).await;
                if matches!(
                    removal,
                    Ok(())
                        | Err(bae_app_base::LibraryRemovalError::Unfinished(_)
                            | bae_app_base::LibraryRemovalError::Deleting(_))
                ) {
                    self.session.removed();
                }
                BridgeLibraryRemoval::from_core(removal)
            })
            .await
    }
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
