//! An artist credited on an album or track, as a draft or an edit holds it,
//! and how such a credit stands to the library when it is read.

use super::raw_release_edit::trim_to_option;
use bae_catalogs::credits::{ArtistCredit, SourceCredit};
use bae_records::ExistingPerson;
use serde::{Deserialize, Serialize};

/// One artist credited on an album or track.
///
/// Either a library artist a person picked in the artist field, linked by its
/// library id and, where they picked one, one of its other names; or
/// a credit: what a catalog, the files' tags, or the person's typing said. A
/// credit claims nothing about the library. Which library artist it names, if
/// any, is read against the library whenever the draft is shown (the import
/// list's artist standings), and decided for good inside the write that
/// commits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PersonAssignment {
    Picked { artist: ExistingPerson, credit_name: Option<bae_records::credits::OtherName> },
    Credit { credit: ArtistCredit },
}

/// One place in an album's or track's credit list: who is credited there, and
/// what is printed after it when another credit follows (`None`: the default
/// separator).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credited {
    pub artist: PersonAssignment,
    pub join: Option<String>,
}

impl Credited {
    /// The draft's credit for `credit`'s place: the source's credit, left to
    /// be resolved when the draft is imported.
    pub fn of_source(credit: SourceCredit) -> Self {
        Self { artist: PersonAssignment::Credit { credit: credit.credit }, join: credit.join }
    }

    /// A credit list as stored: each credit normalized, each join kept only
    /// where it states something, and the last credit's join dropped, since
    /// nothing follows it.
    pub fn normalized_list(credits: Vec<Self>) -> Vec<Self> {
        let mut credits: Vec<Self> = credits
            .into_iter()
            .map(|credited| Self {
                artist: credited.artist.normalized(),
                join: bae_types::credits::stated_join(credited.join.as_deref()),
            })
            .collect();
        bae_types::credits::drop_last_join(&mut credits, |credited| &mut credited.join);
        credits
    }

    /// A library credit as the editor holds it: its artist picked, with the
    /// credit name and join it names.
    pub fn of_library(credit: bae_records::credits::LibraryCredit) -> Self {
        Self {
            artist: PersonAssignment::Picked {
                artist: credit.artist.into(),
                credit_name: credit.credit,
            },
            join: credit.join,
        }
    }

    /// `artist`, followed by the default separator.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn plain(artist: PersonAssignment) -> Self {
        Self { artist, join: None }
    }

    /// A list of `people` that states no joins.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn plain_list(artists: impl IntoIterator<Item = PersonAssignment>) -> Vec<Self> {
        artists.into_iter().map(Self::plain).collect()
    }
}

/// A credit the person acted on: its place among the credits they saw, and
/// who it credits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditPlace {
    pub at: u32,
    pub artist: PersonAssignment,
}

impl CreditPlace {
    /// Where this credit is among `credits`: at its place, or, once an
    /// earlier edit moved it, the first that credits the same. At its place a
    /// picked artist is also found by the plain credit its field shows once
    /// the library no longer holds the artist. `None` once an earlier edit
    /// took it out.
    fn position(&self, credits: &[Credited]) -> Option<usize> {
        let same = |credited: &Credited| credited.artist.credits_as(&self.artist);
        (0..)
            .zip(credits)
            .position(|(at, credited)| {
                at == self.at && (same(credited) || credited.artist.shows_as(&self.artist))
            })
            .or_else(|| credits.iter().position(same))
    }
}

/// What the person does to one artist field. It is applied to the credits
/// stored when it is made, so an edit keeps the one made before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreditsEdit {
    /// Credit someone after the field's credits.
    Add(Credited),
    /// Credit a library artist in place of one of the field's credits.
    Replace { credit: CreditPlace, artist: ExistingPerson },
    /// Take a credit out of the field.
    Remove(CreditPlace),
}

impl CreditsEdit {
    pub fn apply(self, credits: &mut Vec<Credited>) {
        match self {
            Self::Add(credited) => credits.push(credited),
            Self::Replace { credit, artist } => {
                let picked = PersonAssignment::Picked { artist, credit_name: None };
                match credit.position(credits) {
                    Some(at) => credits[at].artist = picked,
                    // The replaced credit is gone, and the person still asked
                    // to credit this artist.
                    None => {
                        tracing::warn!(
                            "the field lacks the credit to replace, so the picked artist \
                             is added: {credit:?}"
                        );
                        credits.push(Credited { artist: picked, join: None });
                    }
                }
            }
            // A credit that is gone already is what the person asked for.
            Self::Remove(credit) => match credit.position(credits) {
                Some(at) => {
                    credits.remove(at);
                }
                None => tracing::warn!("the field lacks the credit to remove: {credit:?}"),
            },
        }
    }
}

/// The line `credits` print (see [`bae_types::credits::CreditLine`]).
pub fn credited_line(credits: &[Credited]) -> bae_types::credits::CreditLine {
    bae_types::credits::CreditLine::from_stored(
        credits.iter().map(|credited| (credited.artist.printed(), credited.join.as_deref())),
    )
}

/// Whether a track inherits its album artists or has its own ordered credits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackPersonAssignments {
    AlbumPeople,
    Explicit(Vec<Credited>),
}

impl TrackPersonAssignments {
    /// Each credit normalized and the joins kept as stored (see
    /// [`Credited::normalized_list`]). A track with no credits of its own
    /// left takes its album's artists.
    pub fn normalize(&mut self) {
        if let Self::Explicit(assignments) = self {
            let normalized = Credited::normalized_list(std::mem::take(assignments));
            *self =
                if normalized.is_empty() { Self::AlbumPeople } else { Self::Explicit(normalized) };
        }
    }
}

/// How one assigned artist stands to the library — what its badge says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonStanding {
    /// The artist is in the library: picked there, or credited to one there.
    /// `image` is the artist's picture, none when it has none.
    Library { image: Option<bae_records::ImageRef> },
    /// Committing creates the artist, even where library artists go by its
    /// name: only a catalog id names a library artist for a credit.
    /// `suggested` are the library artists that go by its name, which the
    /// person may pick instead; none when no library artist does.
    New { suggested: Option<Vec<SuggestedPerson>> },
}

/// One artist field (an album's artists, or a track's own) as the read that
/// returns the field's rows finds it: each credit with how it stands to the
/// library, in the field's order, and how the whole field stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistField {
    pub standing: PeopleStanding,
    pub credits: Vec<StandingCredit>,
}

/// One library artist a new credit suggests, with its picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestedPerson {
    pub artist: ExistingPerson,
    pub image: Option<bae_records::ImageRef>,
}

/// One credit of an artist field, with how it stands to the library: what its
/// badge says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingCredit {
    pub credited: Credited,
    pub standing: PersonStanding,
}

/// How a whole artist field — an album's artists, or a track's — stands to
/// the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeopleStanding {
    /// Every artist is in the library.
    Library,
    /// The field's one artist is new to it.
    New,
    /// `count` of the field's artists are new, whether or not the rest are in
    /// the library.
    SomeNew { count: u32 },
}

impl PersonAssignment {
    /// A credit known only by name: what a person types.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn named(name: impl Into<String>) -> Self {
        Self::Credit { credit: ArtistCredit::named(name) }
    }

    /// A library artist, printed by its own name.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn picked(artist: ExistingPerson) -> Self {
        Self::Picked { artist, credit_name: None }
    }

    /// What this credit prints: a picked artist's chosen credit name, else
    /// its name; a credit's printed name, else its name.
    pub fn printed(&self) -> &str {
        match self {
            Self::Picked { artist, credit_name } => credit_name
                .as_ref()
                .map_or(artist.name.as_str(), |credit_name| credit_name.name.as_str()),
            Self::Credit { credit } => credit.printed(),
        }
    }

    /// The credit name a write's link for this credit names, before the
    /// write resolves its artist: a picked artist's chosen one; for a credit,
    /// the name it prints, which the write keeps only where it is not the
    /// resolved artist's own (see `bae_records::records::person_names::settle_other_name`).
    pub fn link_credit(&self) -> Option<bae_records::credits::OtherName> {
        match self {
            Self::Picked { credit_name, .. } => credit_name.clone(),
            Self::Credit { credit } => Some(bae_records::credits::OtherName::of(credit.printed())),
        }
    }

    /// The artist row this assignment stands for in a write: a picked library
    /// artist as itself, by its own id; a credit as a fresh row carrying what
    /// it says, which the write resolves to a library artist when it commits.
    pub fn write_row(
        &self,
        ids: &dyn coven::IdSource,
        now: time::UtcDateTime,
    ) -> bae_records::DbPerson {
        match self {
            Self::Picked { artist, .. } => bae_records::DbPerson {
                id: artist.person_id.clone(),
                name: artist.name.clone(),
                sort_name: artist.sort_name.clone(),
                discogs_artist_id: artist.discogs_artist_id.clone(),
                musicbrainz_artist_id: artist.musicbrainz_artist_id.clone(),
                created_at: now,
            },
            Self::Credit { credit } => bae_records::DbPerson::of_credit(credit, ids, now),
        }
    }

    /// Whether both credit the same: one library artist, whatever name, sort
    /// name or catalog ids each has of it, or one plain credit's name.
    fn credits_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Picked { artist, .. }, Self::Picked { artist: other, .. }) => {
                artist.person_id == other.person_id
            }
            (Self::Credit { credit }, Self::Credit { credit: other }) => credit.name == other.name,
            (Self::Picked { .. }, Self::Credit { .. })
            | (Self::Credit { .. }, Self::Picked { .. }) => false,
        }
    }

    /// Whether `shown` is the plain credit a field shows for this picked
    /// artist once the library no longer holds them: a credit of the name
    /// picked.
    fn shows_as(&self, shown: &Self) -> bool {
        matches!(
            (self, shown),
            (Self::Picked { artist, .. }, Self::Credit { credit }) if artist.name == credit.name
        )
    }

    pub(super) fn normalized(self) -> Self {
        match self {
            Self::Picked { artist, credit_name } => Self::Picked { artist, credit_name },
            Self::Credit { credit } => {
                let name = credit.name.trim().to_string();
                Self::Credit {
                    credit: ArtistCredit {
                        sort_name: credit.sort_name.and_then(|value| trim_to_option(&value)),
                        musicbrainz_artist_id: credit
                            .musicbrainz_artist_id
                            .and_then(|value| trim_to_option(&value)),
                        discogs_artist_id: credit
                            .discogs_artist_id
                            .and_then(|value| trim_to_option(&value)),
                        credited_as: credit
                            .credited_as
                            .and_then(|value| trim_to_option(&value))
                            .filter(|printed| *printed != name),
                        name,
                    },
                }
            }
        }
    }

    /// The name the artist is shown by — what the desktop import list's
    /// filter tests a row's credits against, what identification searches,
    /// and what decides a compilation.
    pub fn name(&self) -> &str {
        match self {
            Self::Picked { artist, .. } => &artist.name,
            Self::Credit { credit } => &credit.name,
        }
    }

    /// Whether an album credited to `album_people` is a compilation: its one
    /// credit is the various-artists artist. Every write of an album's credits
    /// derives the flag from them, so it never outlives an edit of them.
    pub fn credit_a_compilation(album_people: &[Credited]) -> bool {
        matches!(
            album_people,
            [only] if bae_types::text_match::is_various_artists(only.artist.name())
        )
    }

    pub(crate) fn is_blank(&self) -> bool {
        match self {
            Self::Picked { artist, .. } => {
                artist.person_id.trim().is_empty() || artist.name.trim().is_empty()
            }
            Self::Credit { credit } => credit.name.trim().is_empty(),
        }
    }
}

#[cfg(test)]
#[path = "person_assignment_tests.rs"]
mod tests;
