//! How an artist field and each of its credits stand to the library: what
//! their badges say, in an import's draft and in a release editor's form.

use super::{BridgeCredited, BridgeExistingPerson, BridgeImageRef};

/// How one assigned artist stands to the library: what its badge says.
/// Mirror of `bae_import::PersonStanding`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonStanding {
    /// `image` is the library artist's picture.
    Library { image: Option<BridgeImageRef> },
    /// A new artist; `suggested` are the library artists that go by its name,
    /// which the person may pick instead, none when no library artist does.
    New { suggested: Option<Vec<BridgeSuggestedPerson>> },
}

/// One library artist a new credit suggests, with its picture. Mirror of
/// `bae_import::SuggestedPerson`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSuggestedPerson {
    pub artist: BridgeExistingPerson,
    pub image: Option<BridgeImageRef>,
}

/// How a whole artist field stands to the library. Mirror of
/// `bae_import::PeopleStanding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePeopleStanding {
    Library,
    New,
    SomeNew { count: u32 },
}

/// One artist field (an album's artists, or a track's own) as the read that
/// returned it found it: each credit with its badge, in the field's order,
/// and the whole field's badge. Mirror of `bae_import::ArtistField`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeArtistField {
    pub standing: BridgePeopleStanding,
    pub credits: Vec<BridgeStandingCredit>,
}

/// One credit of an artist field with how it stands to the library: what its
/// badge says. Mirror of `bae_import::StandingCredit`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStandingCredit {
    pub credited: BridgeCredited,
    pub standing: BridgePersonStanding,
}

#[cfg(desktop)]
impl crate::DetailValue for BridgeArtistField {
    type Core = bae_import::ArtistField;
}
