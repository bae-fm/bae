#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFormerDeviceState {
    Removed,
    Replaced,
}

mirror_enum! { BridgeFormerDeviceState = bae_store::FormerDeviceState,
    from_core: pub fn, variants: { Removed, Replaced },
}
