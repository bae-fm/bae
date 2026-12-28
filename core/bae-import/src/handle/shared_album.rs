//! Linking a candidate to the album its lookup's offered pressings are of,
//! when the person cannot tell which of them their copy is.

use super::*;
use bae_catalogs::rate_limiter::CallClass;

impl ImportServiceHandle {
    /// Link the candidate to the album the pressings its stored lookup offers
    /// are of, its pressing unknown, and apply what those pressings agree on
    /// to its draft (see `crate::shared_album`).
    ///
    /// The pressings are read as far as identification reads them, which
    /// stored them, so no catalog is asked. One is read from its catalogs now
    /// when identification could not store it, when a page of it failed then,
    /// or when the person has since switched on a catalog it left out. The
    /// other catalogs' pages that identification leaves out can add two
    /// things: an album year, which the draft then keeps its own of, and an
    /// album artist's id on that catalog. The Disc IDs and the audio's origin
    /// are the ones identification stored too, so no file is opened.
    ///
    /// Dropping the caller does not end the work. The service's stop gives up
    /// a catalog read still under way, and the link then stores nothing and
    /// fails with [`crate::ImportError::Stopped`]. Like a pick, it ends
    /// whatever identification the candidate had going and announces the
    /// change.
    pub async fn link_candidate_shared_album(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            let revision = this.link_candidate_shared_album_write(candidate_key.clone()).await?;
            this.identification_ended(&candidate_key).await;
            this.announce_metadata_changed(candidate_key);
            Ok(revision)
        })
        .await
    }

    async fn link_candidate_shared_album_write(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let tables = self.services.tables.clone();
        let (candidate, stored, shared) = self
            .metadata_write_base_read_by(&candidate_key, |content_hash| async move {
                tables.load_candidate_preparation_with_shared_album(&content_hash).await
            })
            .await?;
        let content_hash = candidate.files.content_hash();
        let crate::tables::preparations::StoredPreparation {
            preparation: current,
            lookup_choices,
            ..
        } = stored;
        if !current.file_edits.is_at_revision(candidate.file_edit_revision) {
            return Err(crate::ImportError::Internal {
                detail: format!("{candidate_key} has no state for its files as they stand"),
            });
        }
        if current.identification.is_none() {
            return Err(crate::ImportError::Internal {
                detail: format!(
                    "{candidate_key} has no lookup whose pressings to link the album of"
                ),
            });
        }
        // The candidate's own text, which names the year of its pressing.
        let text =
            bae_identify::CandidateText::of_stored(current.signals.as_ref(), &lookup_choices);
        let shared = shared.ok_or_else(|| crate::ImportError::Internal {
            detail: format!("{candidate_key}'s lookup did not find several pressings of one album"),
        })?;
        let signals = current.signals.as_ref().ok_or_else(|| crate::ImportError::Internal {
            detail: format!("{candidate_key}'s lookup stored no signals"),
        })?;
        let audio = crate::audio_layout::identified_audio(&candidate.files, signals)?;
        // What picking each row would read, top-ranked first. A release that
        // fails to load, or cannot be read onto the folder's audio, fails the
        // whole, leaving the candidate as it was.
        let (class, work) = CallClass::AWAITED.in_work(|| self.services.catalogs.new_work());
        // Boxed, as each release read is, to keep this future's poll frames
        // small.
        let reads = Box::pin(async {
            let mut offered = Vec::with_capacity(shared.leads.len());
            let mut records = Vec::with_capacity(shared.leads.len());
            let mut releases = Vec::with_capacity(shared.leads.len());
            for lead in &shared.leads {
                let prepared = self
                    .unless_stopped(self.release_reads.release(
                        lead,
                        bae_catalogs::payloads::ReadDepth::Identification,
                        class,
                    ))
                    .await??;
                let release = &prepared.release;
                records.push(bae_catalogs::search::MetadataResult::of_release(release));
                let values = match release.read(&audio) {
                    Ok(values) => values,
                    Err(refusal) => {
                        return Err(crate::ImportError::of_reading_refusal(
                            &self.services.records,
                            release,
                            refusal,
                        )
                        .await)
                    }
                };
                offered.push(crate::shared_album::OfferedReading::of(release, &values));
                releases.push(prepared.stored);
            }
            Ok::<_, crate::ImportError>((offered, records, releases))
        });
        let link = crate::tables::album_link_waits::AlbumLinkWaitId::new(&*self.services.ids);
        let (offered, records, releases) =
            Box::pin(self.release_reads.during_album_link(link, &candidate_key, work, reads))
                .await?;
        let draft = crate::shared_album::shared_draft(
            &current.metadata.draft,
            &crate::audio_layout::audio_units(&candidate.files),
            &offered,
            bae_identify::row_facts::folder_pressing_year(&text, &records),
            &mut || self.services.ids.new_id().to_string(),
        );
        let _commit = self.services.folder_state_commit.lock("link the album").await;
        self.services
            .tables
            .apply_shared_album(
                &crate::CandidateAsRead {
                    content_hash,
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: current.metadata_revision,
                },
                &candidate_key,
                &shared.link,
                draft,
                releases,
            )
            .await
    }
}

#[cfg(test)]
#[path = "shared_album_tests.rs"]
mod tests;
