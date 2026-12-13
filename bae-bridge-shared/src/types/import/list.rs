/// How many of a tab's entries a narrowed list shows, of how many it has.
/// Mirrors `bae_import::NarrowedCount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNarrowedCount {
    pub shown: u32,
    pub total: u32,
}

mirror_struct! {
    crate::BridgeNarrowedCount = bae_import::NarrowedCount,
    from_core: pub fn,
    fields: { shown, total },
}
