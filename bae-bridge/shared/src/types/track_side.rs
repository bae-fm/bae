/// The side or disc a release's tracks sit on, which every screen, error and
/// prompt names by its heading ([`super::BridgeSideHeading`]). `Flat` has no
/// heading: the tracks of a release of one medium that is not a record or a
/// cassette.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackSide {
    Sided { side_letter: String },
    Disc { disc: u32 },
    Flat,
}

mirror_enum! {
    BridgeTrackSide = bae_types::mediums::TrackSide,
    from_core: pub fn,
    #[cfg(desktop)]
    into_core: pub fn,
    variants: { Sided { side_letter }, Disc { disc }, Flat },
}
