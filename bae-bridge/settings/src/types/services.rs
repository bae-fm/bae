use super::*;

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

/// Where a catalog is asked. Mirrors `bae_catalogs::servers::CatalogServer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalogServer {
    /// bae's mirror of the catalog.
    Mirror,
    /// The catalog's own service.
    Official,
}

/// How this library asks one catalog, as Import settings shows it: a menu of
/// servers in a build with mirrors, a switch in a build without them.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLookupCatalogSetting {
    pub catalog: BridgeLookupCatalog,
    /// The server it is asked at, or none where it is switched off, which only
    /// a build with no mirrors does.
    pub server: Option<BridgeCatalogServer>,
    /// Whether its switch can be moved: it cannot when the catalog is the only
    /// one still asked, which core refuses to switch off. A missing key never
    /// holds a switch.
    pub can_switch: bool,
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
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeServerStatus {
    Disabled,
    Running { url: String },
    Error { error: BridgeServerError },
}

/// Why an embedded server is not running.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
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

mirror_enum! {
    #[cfg(desktop)]
    BridgeServerStatus = bae_app_desktop::ServerStatus,
    from_core: pub(crate) fn,
    variants: {
        Disabled,
        Running { url },
        Error { error: (BridgeServerError) },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeServerError = bae_app_desktop::ServerError,
    from_core: pub(crate) fn,
    variants: {
        InvalidConfig { detail },
        CredentialUnavailable { detail },
        PortInUse { detail },
        BindFailed { detail },
        ServerFailed { detail },
    },
}
