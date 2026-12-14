//! Checking a raw release edit form, with no library open.

/// Normalize and validate a raw form into a wire edit: `Valid` carries the
/// savable payload, `Invalid` the reason it can't be saved. Stateless
/// type-translation wrapper around [`bae_import::RawReleaseEdit::shape`].
#[uniffi::export]
pub fn shape_release_edit(
    raw: bae_bridge_shared::BridgeRawReleaseEdit,
) -> crate::BridgeShapeResult {
    let core_raw = raw.into_core();
    match core_raw.shape() {
        Ok(edit) => {
            crate::BridgeShapeResult::Valid { edit: crate::BridgeReleaseUserEdit::from_core(edit) }
        }
        Err(e) => crate::BridgeShapeResult::Invalid {
            reason: bae_bridge_shared::BridgeValidationReason::from_core(e),
        },
    }
}
