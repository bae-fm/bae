use super::super::*;

/// A receiver playback can be cast to, wherever bae names one: in the
/// picker's list, as the one playback is on, and as the one whose link was
/// lost. Mirrors `bae_playback::renderer::CastReceiver`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCastReceiver {
    /// Opaque id passed back to `cast_to`.
    pub id: String,
    /// Display name shown in the picker and the cast surfaces.
    pub name: String,
    /// Which protocol the receiver speaks, so the row can carry a flavor hint.
    pub kind: BridgeRendererKind,
    /// The model the receiver states of itself; `None` when it states none.
    pub model: Option<String>,
    /// The host the receiver was found at, as text.
    pub address: String,
    /// Whether the receiver takes a volume set. When it does not, the apps
    /// offer no volume control and say the volume is set on the receiver.
    pub takes_volume: bool,
}

/// The protocol flavor of a receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRendererKind {
    Cast,
    Dlna,
    AirPlay,
}

mirror_enum! {
    BridgeRendererKind = bae_playback::renderer::RendererKind,
    from_core: pub(crate) fn,
    variants: { Cast, Dlna, AirPlay },
}

mirror_struct! {
    BridgeCastReceiver = bae_playback::renderer::CastReceiver,
    from_core: pub(crate) fn,
    fields: { id, name, kind: (BridgeRendererKind), model, address, takes_volume },
}

/// A place that lists the receivers bae finds, and so asks it to browse.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeBrowsingFor {
    Picker,
    SettingsPage,
}

mirror_enum! {
    #[cfg(feature = "cast")]
    BridgeBrowsingFor = bae_playback::renderer::BrowsingFor,
    into_core: pub(crate) fn,
    variants: { Picker, SettingsPage },
}

/// Fields entered for an S3 store; provider credentials remain in coven custody.
#[derive(Clone, uniffi::Record)]
pub struct BridgeSaveSyncConfig {
    pub bucket: String,
    pub region: String,
    pub endpoint: Option<String>,
    pub access_key: String,
    pub secret_key: String,
    pub profile: Option<BridgeS3Profile>,
}

impl BridgeSaveSyncConfig {
    pub(crate) fn into_core(self) -> Result<bae_sync_status::S3ConfigData, BridgeError> {
        Ok(bae_sync_status::S3ConfigData {
            bucket: self.bucket,
            region: self.region,
            endpoint: self.endpoint,
            access_key: self.access_key,
            secret_key: self.secret_key,
            profile: self.profile.map(BridgeS3Profile::into_core),
        })
    }
}
