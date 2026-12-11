use super::super::*;

/// How long a side or disc pause waits before the next side starts on its
/// own — exactly the choices Settings offer. `Off` waits for Play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSidePauseCountdown {
    Off,
    Seconds5,
    Seconds15,
    Seconds30,
    Seconds45,
    Seconds60,
}

mirror_enum! {
    BridgeSidePauseCountdown = bae_preferences::SidePauseCountdown,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Off, Seconds5, Seconds15, Seconds30, Seconds45, Seconds60 },
}

/// How playback evens out loudness — exactly the choices Settings offer, as
/// Off, Per track and Per album.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLoudness {
    /// Every track plays as stored.
    Off,
    /// Each track plays at the same loudness as every other track.
    Track,
    /// Each album plays at the same loudness as every other album, and its
    /// tracks keep their loudness relative to each other.
    Album,
}

mirror_enum! {
    BridgeLoudness = bae_preferences::ReplayGainMode,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Off, Track, Album },
}

/// How much of a release the album page's head shows under the artist and
/// year: the Detail setting in Appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumHeadDetail {
    /// The title, the artist and the year only.
    Less,
    /// The release's edition line and copy line as well.
    More,
}

mirror_enum! {
    BridgeAlbumHeadDetail = bae_preferences::AlbumHeadDetail,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Less, More },
}

/// What bae converts a track to for a Cast or UPnP device that can't be
/// served it as stored — exactly the choices Settings offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCastTranscodeFormat {
    /// MP3 at 320 kbps.
    Mp3,
    /// Uncompressed PCM at the track's stored depth: lossless.
    Wav,
}

mirror_enum! {
    BridgeCastTranscodeFormat = bae_preferences::CastTranscodeFormat,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Mp3, Wav },
}

/// Where an import goes. Mirrors `bae_preferences::ImportDestination`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeImportDestination {
    /// The files stay on this device and are never uploaded.
    ThisDevice,
    /// The files are uploaded, so every device can play them.
    Cloud,
}

/// Whether Find online asks one catalog, and when it does not, why not. Mirrors
/// `bae_preferences::SourceAvailability`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourceAvailability {
    /// Asked. Its switch is on.
    On,
    /// Switched off. Its switch is off, and turning it back on is all it takes
    /// for a source that needs no credential.
    Off,
    /// Switched on, but the source needs a credential this library does not
    /// hold, so it cannot be asked until one is supplied. Its switch renders
    /// on, and the surface offers where to supply the credential.
    NotConfigured,
}

/// One catalog bae asks and whether this library asks it — one switch, as a
/// surface draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLookupCatalogSetting {
    pub catalog: BridgeLookupCatalog,
    pub availability: BridgeSourceAvailability,
    /// Whether this switch can be moved at all. Core's answer: it cannot when
    /// the catalog is the only one still being asked, which core refuses to
    /// leave nothing behind. A missing credential never holds a switch. A
    /// surface greys the switch out on this rather than working the case out
    /// for itself, so it is disabled on exactly the writes core would turn
    /// down.
    pub can_change: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStoreKeyState {
    Available,
    Locked,
}

impl From<coven::StoreKeyState> for BridgeStoreKeyState {
    fn from(value: coven::StoreKeyState) -> Self {
        match value {
            coven::StoreKeyState::Available => Self::Available,
            coven::StoreKeyState::Locked => Self::Locked,
        }
    }
}

/// What the app shows for an embedded server: off, reachable at a URL, or
/// stopped with the reason it failed.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeServerStatus {
    Disabled,
    Running { url: String },
    Error { error: BridgeServerError },
}

/// Why an embedded server is not running.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeServerError {
    InvalidConfig { detail: String },
    CredentialUnavailable { detail: String },
    PortInUse { detail: String },
    BindFailed { detail: String },
    ServerFailed { detail: String },
}

/// Where the Subsonic server listens, as the person chose it. A network is
/// kept as its interface, so the server follows it to a new address.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSubsonicNetwork {
    /// This machine only.
    ThisMachine,
    /// One network, by its interface's BSD name, such as `en0`.
    Interface { interface: String },
    /// Every network the machine is on.
    Every,
}

mirror_enum! {
    BridgeSubsonicNetwork = bae_preferences::SubsonicNetwork,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { ThisMachine, Interface(interface), Every },
}

/// What the Subsonic server is doing.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSubsonicStatus {
    /// Switched off.
    Off,
    /// Serving, at these addresses.
    Running { addresses: Vec<BridgeServedAddress> },
    /// Switched on and not serving, for these reasons.
    NotRunning { causes: Vec<BridgeSubsonicNotRunning>, tone: BridgeNotRunningTone },
}

/// How much a server that is switched on and not running needs the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeNotRunningTone {
    /// Something they can set stands in the way.
    Warning,
    /// The server could not start for a reason of its own.
    Danger,
}

#[cfg(desktop)]
mirror_enum! {
    BridgeNotRunningTone = bae_app_desktop::NotRunningTone,
    from_core: pub(crate) fn,
    variants: { Warning, Danger },
}

/// An address a Subsonic app connects to.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeServedAddress {
    /// With its port, no path: `http://192.168.1.20:4533`.
    pub url: String,
    /// The BSD name of the interface it is on; none for this machine itself.
    pub interface: Option<String>,
}

/// One reason the Subsonic server is switched on and not serving.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSubsonicNotRunning {
    MissingUsername,
    MissingPassword,
    PortOutOfRange,
    PortTaken,
    /// The network chosen has no address: it is not connected.
    NetworkGone {
        interface: String,
    },
    /// Anything else, as the system told it.
    Failed {
        detail: String,
    },
}

/// A network to choose to listen on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNetworkChoice {
    /// The interface's BSD name.
    pub interface: String,
    /// Its IPv4 address; none when it is the network chosen and has none now.
    pub address: Option<String>,
}

/// The Subsonic server besides what the person set: what it is doing, the
/// networks to choose from, and whether a password is saved.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSubsonicView {
    pub status: BridgeSubsonicStatus,
    pub networks: Vec<BridgeNetworkChoice>,
    pub password_saved: bool,
}

#[cfg(desktop)]
mirror_struct! {
    BridgeServedAddress = bae_app_desktop::ServedAddress,
    from_core: pub(crate) fn,
    fields: { url, interface },
}

#[cfg(desktop)]
mirror_enum! {
    BridgeSubsonicNotRunning = bae_app_desktop::NotRunning,
    from_core: pub(crate) fn,
    variants: {
        MissingUsername,
        MissingPassword,
        PortOutOfRange,
        PortTaken,
        NetworkGone { interface },
        Failed { detail },
    },
}

#[cfg(desktop)]
mirror_enum! {
    BridgeSubsonicStatus = bae_app_desktop::SubsonicStatus,
    from_core: pub(crate) fn,
    variants: {
        Off,
        Running { addresses: (each BridgeServedAddress) },
        NotRunning { causes: (each BridgeSubsonicNotRunning), tone: (BridgeNotRunningTone) },
    },
}

#[cfg(desktop)]
impl BridgeNetworkChoice {
    pub(crate) fn from_core(choice: bae_app_desktop::NetworkChoice) -> Self {
        let bae_app_desktop::NetworkChoice { interface, address } = choice;
        Self { interface, address: address.map(|address| address.to_string()) }
    }
}

#[cfg(desktop)]
mirror_struct! {
    BridgeSubsonicView = bae_app_desktop::SubsonicView,
    from_core: pub(crate) fn,
    fields: {
        status: (BridgeSubsonicStatus),
        networks: (each BridgeNetworkChoice),
        password_saved,
    },
}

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

/// A row of the Play on picker and the Playback settings: a receiver, with
/// whether playback is cast to it. The list is in display order, the cast-to
/// receiver first, then the rest by name, tagged by `kind`; the picker doesn't
/// segregate by protocol. Mirrors `bae_playback::renderer::ListedReceiver`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeListedCastReceiver {
    pub receiver: BridgeCastReceiver,
    /// Whether playback is cast to this receiver.
    pub is_casting: bool,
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

mirror_struct! {
    #[cfg(feature = "cast")]
    BridgeListedCastReceiver = bae_playback::renderer::ListedReceiver,
    from_core: pub(crate) fn,
    fields: { receiver: (BridgeCastReceiver), is_casting },
}

/// A place that lists the receivers bae finds, and so asks it to browse.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeBrowsingFor {
    Picker,
    SettingsPage,
}

mirror_enum! {
    #[cfg(feature = "cast")]
    BridgeBrowsingFor = bae_cast::BrowsingFor,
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
