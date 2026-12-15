//! The JSON of an artist field's standing, which the reads that spread
//! `bae_records::records::person_standing::ArtistFieldStanding` return, as the
//! artist field it decodes to: the field's own standing, and each credit with
//! how it stands to the library and, for a new one, the library artists that
//! go by its name.

use crate::draft_rows::StoredAssignment;
use bae_import_base::ArtistField;
use bae_import_base::PeopleStanding;
use bae_import_base::PersonStanding;
use bae_import_base::StandingCredit;
use bae_import_base::SuggestedPerson;
use bae_records::ExistingPerson;
use bae_store::DbError;

/// One credit of a field with its artist's standing, as the standing fragment writes it.
#[derive(serde::Deserialize)]
struct StandingCreditJson {
    credit: StoredAssignment,
    kind: String,
    /// Written for every credit: null for a credit in the library and for a
    /// new one no library artist's name matches, else the artists that match.
    /// A credit that lacks the key is unreadable. The fragment writes no
    /// empty list.
    #[serde(deserialize_with = "Option::<Vec<SuggestedPersonJson>>::deserialize")]
    suggested: Option<Vec<SuggestedPersonJson>>,
    /// For a credit in the library: the artist it names, and the version of
    /// the artist's picture.
    library_person_id: Option<String>,
    image_version: Option<String>,
}

/// One suggested library artist, with the version of its picture.
#[derive(serde::Deserialize)]
struct SuggestedPersonJson {
    #[serde(flatten)]
    artist: ExistingPerson,
    image_version: Option<String>,
}

/// One field as the standing fragment writes it.
#[derive(serde::Deserialize)]
pub struct ArtistFieldJson {
    kind: String,
    count: Option<u32>,
    credits: Vec<StandingCreditJson>,
}

impl ArtistFieldJson {
    /// The field the fragment wrote, or what in it the fragment does not write.
    pub fn field(self) -> Result<ArtistField, DbError> {
        let unreadable = |stated: String| DbError::unreadable("an artist field's standing", stated);
        let standing = match (self.kind.as_str(), self.count) {
            ("library", None) => PeopleStanding::Library,
            ("new", None) => PeopleStanding::New,
            ("some_new", Some(count)) => PeopleStanding::SomeNew { count },
            (kind, count) => {
                return Err(unreadable(format!("a field standing {kind} of count {count:?}")))
            }
        };
        let credits = self
            .credits
            .into_iter()
            .map(|credit| {
                let standing = match (credit.kind.as_str(), credit.suggested) {
                    ("library", None) => {
                        let Some(artist) = credit.library_person_id else {
                            return Err(unreadable(
                                "an artist standing library without its artist".to_string(),
                            ));
                        };
                        PersonStanding::Library {
                            image: bae_records::person_image_ref(&artist, credit.image_version),
                        }
                    }
                    ("new", suggested) => PersonStanding::New {
                        suggested: suggested.map(|suggested| {
                            suggested
                                .into_iter()
                                .map(|stated| SuggestedPerson {
                                    image: bae_records::person_image_ref(
                                        &stated.artist.person_id,
                                        stated.image_version,
                                    ),
                                    artist: stated.artist,
                                })
                                .collect()
                        }),
                    },
                    (kind, suggested) => {
                        return Err(unreadable(format!(
                            "an artist standing {kind} {} suggestions",
                            if suggested.is_some() { "with" } else { "without" }
                        )))
                    }
                };
                Ok(StandingCredit { credited: credit.credit.credited()?, standing })
            })
            .collect::<Result<_, DbError>>()?;
        Ok(ArtistField { standing, credits })
    }
}

/// The field the fragment wrote as `json`.
pub fn artist_field_of_json(json: &str) -> Result<ArtistField, DbError> {
    let stated: ArtistFieldJson =
        serde_json::from_str(json).map_err(|source| DbError::UnreadableJson {
            what: "an artist field".to_string(),
            json: json.to_string(),
            source,
        })?;
    stated.field()
}

#[cfg(test)]
#[path = "person_standings_tests.rs"]
pub mod tests;
