//! The works a fixture's tracks perform, and who composed each.

use super::*;
use bae_records::{DbTrackWork, DbWork, DbWorkPart, DbWorkPerson};
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

/// One work of a [`LibraryFixture`]: `title`, composed by `composers`, which
/// `tracks` perform, and which may be a part of another work.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureWork {
    pub title: String,
    /// Who composed the work, in credit order.
    pub composers: Vec<String>,
    pub tracks: Vec<FixtureTrackName>,
    /// The title of the work listed before this one that this work is a part
    /// of, if any. A work's parts are in the order the fixture lists them.
    pub part_of: Option<String>,
}

impl LibraryManager {
    /// `works` as the rows their write inserts over the tracks of `albums`,
    /// added at `added`, with each composer that `people` does not hold yet
    /// added to it. A track performs its works in the order the fixture lists
    /// them.
    pub(super) fn seeded_works(
        &self,
        works: &[FixtureWork],
        albums: &[SeededAlbum],
        added: time::UtcDateTime,
        people: &mut Vec<DbPerson>,
    ) -> Result<SeededWorks, LibraryFixtureError> {
        let mut seeded = SeededWorks::default();
        // The id of each work seeded so far, by its title.
        let mut ids: Vec<(&str, String)> = Vec::new();
        for work in works {
            let musicbrainz_work_id = self.ids.new_id().to_string();
            let work_id = bae_records::identity::work_id(&musicbrainz_work_id);
            seeded.works.push(DbWork {
                id: work_id.clone(),
                title: work.title.clone(),
                disambiguation: None,
                work_type: None,
                musicbrainz_work_id,
                created_at: added,
            });
            if let Some(title) = &work.part_of {
                let parent = ids
                    .iter()
                    .find(|(seeded, _)| seeded == title)
                    .map(|(_, id)| id)
                    .ok_or_else(|| {
                        LibraryFixtureError::Invalid(format!(
                            "the work {} is a part of the work {title}, which the fixture does \
                             not list before it",
                            work.title
                        ))
                    })?;
                let position =
                    seeded.parts.iter().filter(|part| &part.parent_work_id == parent).count();
                seeded.parts.push(DbWorkPart::new(
                    parent,
                    &work_id,
                    i32::try_from(position)
                        .expect("a fixture lists far fewer works than i32 holds"),
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    added,
                ));
            }
            ids.push((&work.title, work_id.clone()));
            for (name, position) in work.composers.iter().zip(0..) {
                seeded.credits.push(DbWorkPerson::new(
                    &work_id,
                    &self.fixture_person(name, added, people),
                    position,
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    CreditedAs {
                        role: CreditRole::Kind(CreditRoleKind::Composer),
                        qualifiers: Vec::new(),
                    },
                    None,
                    added,
                ));
            }
            let namer = format!("the work {}", work.title);
            for name in &work.tracks {
                let track_id = fixture_track_id(&namer, name, albums)?;
                let position =
                    seeded.tracks.iter().filter(|link| link.track_id == track_id).count();
                seeded.tracks.push(DbTrackWork::new(
                    &track_id,
                    &work_id,
                    i32::try_from(position)
                        .expect("a fixture lists far fewer works than i32 holds"),
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    self.ids.new_id().to_string(),
                    added,
                ));
            }
        }
        Ok(seeded)
    }
}
