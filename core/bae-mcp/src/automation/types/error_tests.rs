use super::*;

#[test]
fn internal_ui_diagnostics_remain_internal() {
    let error = AutomationError::from(bae_diagnostics::UiError::diagnostic(
        bae_diagnostics::UiErrorCategory::Internal,
        "admission invariant",
    ));
    assert!(matches!(
        error,
        AutomationError::Internal(detail) if detail == "admission invariant"
    ));
}
