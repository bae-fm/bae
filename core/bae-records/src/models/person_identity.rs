//! Which library artist a credit names, as the rule every write of an
//! artist credit decides by reads it (see `records::person_resolution`):
//! a library artist as a write names it, and what the library holds for one
//! credit.

use super::*;
use serde::{Deserialize, Serialize};

/// One artist already in the library, with the fields an editor needs to show
/// and distinguish the selection. Candidate storage persists only `person_id`;
/// loading the candidate resolves the rest from the canonical artist row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingPerson {
    pub person_id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub musicbrainz_artist_id: Option<String>,
    pub discogs_artist_id: Option<String>,
}

impl From<DbPerson> for ExistingPerson {
    fn from(artist: DbPerson) -> Self {
        Self {
            person_id: artist.id,
            name: artist.name,
            sort_name: artist.sort_name,
            musicbrainz_artist_id: artist.musicbrainz_artist_id,
            discogs_artist_id: artist.discogs_artist_id,
        }
    }
}
