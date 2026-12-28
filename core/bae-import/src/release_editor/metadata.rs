//! A user's metadata edit of a release: the rows it leaves the release, and
//! the write a surface asks for directly.

use super::*;
use bae_records::{DbRelease, DbTrack};

impl ReleaseEditor {
    /// Apply a user-supplied edit of an existing release's typed metadata,
    /// MCP's `release_metadata_update`. What the pressing is stays as the
    /// library holds it ([`Self::change_release_pressing_fact`]).
    ///
    /// MCP hands over a wire edit built field-for-field, so the edit is
    /// normalized and validated here as the desktop editor's form is when it
    /// shapes ([`RawReleaseEdit::shape`]): a blank album title or
    /// an artist-less album is rejected, and surrounding whitespace is
    /// trimmed.
    ///
    /// Writes only the rows `release_metadata_rows` describes, without the
    /// pressing's facts; see it for the row-level contract. The edit reads
    /// the release, its album and its tracks in one statement, and its write
    /// runs that statement again: a release changed in between is refused as
    /// [`ReleaseEditError::ChangedDuringEdit`], writing nothing.
    ///
    /// Before the write, the edit fetches what the sources give each person
    /// it creates who links a catalog record, and the write stores it (§2.3,
    /// "A person's data"). A picture that can't be fetched fails the edit.
    pub async fn apply_release_metadata_user_edit(
        &self,
        release_id: &str,
        edit: &ReleaseMetadataEdit,
    ) -> Result<(), ReleaseEditError> {
        let missing = || ReleaseEditError::release_missing(release_id);
        let read = self.records.find_release_to_edit(release_id).await?.ok_or_else(missing)?;
        let edit = edit.clone().normalized();
        edit.validate()?;
        let edit = ReleaseUserEdit { metadata: edit, facts: read.release.pressing.facts.clone() };
        let metadata = self.release_metadata_rows(
            read.album.clone(),
            read.release.clone(),
            &read.tracks,
            &edit,
        )?;
        let fills = self
            .new_people_fills(
                &metadata.credits,
                &metadata.picked,
                bae_records::GonePicked::Refuse,
                bae_catalogs::rate_limiter::CallClass::REQUESTED,
            )
            .await?;
        self.records.update_release_metadata_user_edit(metadata, read, fills).await.map_err(
            |error| {
                use bae_records::ReleaseEditRefusal as R;
                ReleaseEditError::of_write(error, &|refusal| match refusal {
                    R::Stale => {
                        ReleaseEditError::ChangedDuringEdit { release_id: release_id.to_string() }
                    }
                    R::Gone => missing(),
                    R::AlbumGone { album_id } => ReleaseEditError::AlbumMissing { album_id },
                    R::PeopleChanged => ReleaseEditError::PeopleChanged,
                    R::Identity(refusal) => ReleaseEditError::Identity(refusal),
                })
            },
        )
    }

    /// Make one choice of what a library release's pressing is, such as one
    /// medium's count or one Discogs detail more or fewer, on the facts the
    /// library holds as the write runs.
    pub async fn change_release_pressing_fact(
        &self,
        release_id: &str,
        edit: PressingFactEdit,
    ) -> Result<(), ReleaseEditError> {
        let held = self
            .records
            .change_release_pressing_facts(release_id, move |facts| edit.apply(facts))
            .await?;
        if !held {
            return Err(ReleaseEditError::release_missing(release_id));
        }
        Ok(())
    }

    /// The rows `edit` leaves `release`, filed under `album`, with: album title
    /// and artists, release pressing fields, and per-track titles and
    /// artists. A picked
    /// library artist is linked as itself; every other credit is resolved by the
    /// artist rule (`bae_records::records::person_resolution`) inside the commit that writes the
    /// album/release/track rows and replaces the `album_people` /
    /// `track_people` junctions.
    ///
    /// Track edits align positionally with the release's existing tracks (the
    /// edit can't add or remove tracks — `tracks.len()` must equal the
    /// release's track count). Album artists and per-track artists are
    /// positional lists — the order in `album_person_assignments` and each
    /// track's explicit assignments becomes the `position` column on the
    /// `album_people` / `track_people` rows.
    ///
    /// The stored catalog release, the release records, and where the draft was
    /// read are deliberately not touched. Identity is orthogonal to metadata;
    /// what the source said stays put.
    ///
    /// Ungated on purpose: a release reseeded from sparse file tags carries a
    /// blank-but-editable title and artist, which the user fills in the editor.
    /// A *user's* edit is held to [`ReleaseMetadataEdit::validate`] —
    /// it arrives through [`Self::apply_release_metadata_user_edit`].
    pub(super) fn release_metadata_rows(
        &self,
        album: DbAlbum,
        release: DbRelease,
        existing_tracks: &[DbTrack],
        edit: &ReleaseUserEdit,
    ) -> Result<bae_records::ReleaseMetadataRows, ReleaseEditError> {
        use bae_records::{DbAlbumPerson, DbTrackPerson};

        if existing_tracks.len() != edit.metadata.tracks.len() {
            return Err(ReleaseEditError::TrackCountChanged {
                release_tracks: existing_tracks.len(),
                edit_tracks: edit.metadata.tracks.len(),
            });
        }

        let now = bae_store::utc_now(self.clock.as_ref());
        let mut credits: Vec<DbPerson> = Vec::new();
        let mut picked: Vec<String> = Vec::new();
        let mut credit_of = |assignment: &PersonAssignment| {
            let credit = assignment.write_row(self.ids.as_ref(), now);
            let id = credit.id.clone();
            if matches!(assignment, PersonAssignment::Picked { .. }) {
                picked.push(id.clone());
            }
            credits.push(credit);
            id
        };

        let album_credit_ids: Vec<String> = edit
            .metadata
            .album_person_assignments
            .iter()
            .map(|credited| credit_of(&credited.artist))
            .collect();
        if album_credit_ids.is_empty() {
            return Err(ReleaseEditError::NoAlbumArtist { release_id: release.id });
        }

        let updated_album = DbAlbum {
            title: edit.metadata.album_title.clone(),
            year: edit.metadata.album_year,
            is_compilation: PersonAssignment::credit_a_compilation(
                &edit.metadata.album_person_assignments,
            ),
            ..album
        };

        let updated_release = DbRelease { pressing: edit.pressing(), ..release };

        let track_updates: Vec<(String, DbTrack)> = existing_tracks
            .iter()
            .zip(edit.metadata.tracks.iter())
            .map(|(existing, t)| {
                let updated = DbTrack { title: t.title.clone(), ..existing.clone() };
                (existing.id.clone(), updated)
            })
            .collect();

        let album_people: Vec<DbAlbumPerson> = album_credit_ids
            .iter()
            .zip(&edit.metadata.album_person_assignments)
            .zip(0..)
            .map(|((person_id, credited), position)| DbAlbumPerson {
                credit: credited.artist.link_credit(),
                join_phrase: credited.join.clone(),
                ..DbAlbumPerson::new(self.ids.as_ref(), &updated_album.id, person_id, position, now)
            })
            .collect();

        let mut track_people: Vec<DbTrackPerson> = Vec::new();
        for (existing, track) in existing_tracks.iter().zip(edit.metadata.tracks.iter()) {
            let TrackPersonAssignments::Explicit(assignments) = &track.person_assignments else {
                continue;
            };
            for (credited, position) in assignments.iter().zip(0..) {
                track_people.push(DbTrackPerson {
                    credit: credited.artist.link_credit(),
                    join_phrase: credited.join.clone(),
                    ..DbTrackPerson::new(
                        self.ids.as_ref(),
                        &existing.id,
                        &credit_of(&credited.artist),
                        position,
                        now,
                    )
                });
            }
        }

        Ok(bae_records::ReleaseMetadataRows {
            album: updated_album,
            release: updated_release,
            track_updates,
            credits,
            picked,
            album_people,
            track_people,
        })
    }

    /// [`Self::release_metadata_rows`], for a test that writes the rows
    /// itself.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn release_metadata_rows_for_test(
        &self,
        album: DbAlbum,
        release: DbRelease,
        existing_tracks: &[DbTrack],
        edit: &ReleaseUserEdit,
    ) -> Result<bae_records::ReleaseMetadataRows, ReleaseEditError> {
        self.release_metadata_rows(album, release, existing_tracks, edit)
    }
}
