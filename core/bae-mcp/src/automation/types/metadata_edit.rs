use super::*;

/// A candidate draft's form, as automation reads it: every value as stored,
/// and why an import refuses the form, where it does. Mirrors
/// `bae_import::RawReleaseEdit`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationCandidateEdit {
    pub album_title: String,
    pub album_person_assignments: Vec<AutomationCredited>,
    /// As typed; empty is unset.
    pub album_year: String,
    /// Each label row and barcode row has the id a change names it by.
    pub pressing: bae_import::RawPressingEdit,
    pub tracks: Vec<AutomationTrackUserEdit>,
    /// Why an import refuses the form; null when the form shapes.
    pub error: Option<String>,
}

/// A change of a library release's typed metadata. Mirrors
/// `bae_import::ReleaseMetadataEdit`; what the pressing is changes one choice
/// at a time, through `release_pressing_fact_set`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AutomationReleaseMetadataEdit {
    pub album_title: String,
    pub album_person_assignments: Vec<AutomationCredited>,
    pub album_year: Option<i32>,
    pub pressing: AutomationTypedPressing,
    pub tracks: Vec<AutomationTrackUserEdit>,
}

/// Mirrors `bae_types::pressing::TypedPressing`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AutomationTypedPressing {
    pub year: Option<i32>,
    #[schemars(schema_with = "labels_schema")]
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    /// Every barcode the pressing is printed with, in order.
    pub barcodes: Vec<String>,
}

/// One track's editable fields: its title and artists. Its medium, side and
/// number are the source's and not edited.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AutomationTrackUserEdit {
    pub title: String,
    pub person_assignments: AutomationTrackPersonAssignments,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationPersonAssignment {
    /// A library artist, printed by `credit_name` (one of its other printed
    /// names) where one is given, else by its own name.
    Picked {
        artist: AutomationExistingPerson,
        credit_name: Option<AutomationOtherName>,
    },
    Credit {
        credit: AutomationArtistCredit,
    },
}

/// One place in a credit list: who is credited, and what is printed after it
/// when another credit follows (`None`: ", ").
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AutomationCredited {
    pub artist: AutomationPersonAssignment,
    pub join: Option<String>,
}

/// One of an artist's other names: its folded key and the name.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AutomationOtherName {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AutomationExistingPerson {
    pub person_id: String,
    pub name: String,
    pub sort_name: Option<String>,
    pub musicbrainz_artist_id: Option<String>,
    pub discogs_artist_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub(crate) struct AutomationArtistCredit {
    pub name: String,
    pub sort_name: Option<String>,
    pub musicbrainz_artist_id: Option<String>,
    pub discogs_artist_id: Option<String>,
    /// The name the source printed for the artist, where it is another.
    pub credited_as: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationTrackPersonAssignments {
    AlbumPeople,
    Explicit { assignments: Vec<AutomationCredited> },
}
