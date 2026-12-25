use super::*;

/// Sign `builder` in with `access`, saying so to `on_status` as the
/// provider's page opens. `None` is a location with no sign-in.
pub(super) async fn authenticate(
    builder: &mut coven::CovenBuilder,
    access: Option<coven::OAuthAccess>,
    on_status: &impl Fn(BootstrapStatus),
    cancel: &watch::Receiver<bool>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<(), RestoreFromCodeError> {
    let Some(access) = access else {
        return Ok(());
    };
    let mut cancel = cancel.clone();
    if *cancel.borrow() {
        return Err(RestoreFromCodeError::Cancelled);
    }
    on_status(BootstrapStatus::SigningIn { provider: access.provider() });
    tokio::select! {
        result = builder.authenticate(access) => result.map_err(|error| match coven::task::reported(diagnostics, error) {
            coven::OAuthError::Cancelled => RestoreFromCodeError::Cancelled,
            error => restore_error(coven::BootstrapError::OAuth(error)),
        }),
        _ = cancel.wait_for(|cancelled| *cancelled) => Err(RestoreFromCodeError::Cancelled),
    }
}

/// The store and sign-in either kind of code names.
pub(super) fn code_metadata(code: &str) -> Result<coven::CodeMetadata, RestoreFromCodeError> {
    coven::decode_code_info(code)
        .map(|info| info.metadata().clone())
        .map_err(|error| restore_error(coven::BootstrapError::Code(error)))
}
