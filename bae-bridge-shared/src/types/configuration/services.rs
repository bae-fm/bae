mirror_enum! {
    BridgeImportDestination = bae_preferences::ImportDestination,
    from_core: pub fn,
    into_core: pub fn,
    variants: { ThisDevice, Cloud },
}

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
    from_core: pub fn,
    into_core: pub fn,
    variants: { Off, Seconds5, Seconds15, Seconds30, Seconds45, Seconds60 },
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
    from_core: pub fn,
    into_core: pub fn,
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
