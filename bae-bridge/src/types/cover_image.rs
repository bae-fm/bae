//! Where a cover's image comes from and what saving it selects.

use super::*;

/// A cover and the one image every slot showing it draws; the slot's size
/// picks among a remote image's copies.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCoverChoice {
    pub selection: BridgeCoverSelection,
    pub image: BridgeCoverImageSource,
}
