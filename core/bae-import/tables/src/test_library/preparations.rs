//! What a test writes of a release's preparation: the person's pane edits
//! and file decisions, drafts and links applied from a source, and stored
//! lookups and the verdicts they conclude.

use super::*;

/// Reads the draft of `candidate` from its file tags, in which its first audio
/// file, last changed at `modified_at_ns`, embeds a front picture, and makes
/// that picture the cover. Returns the picture.
pub async fn read_embedded_cover(
    db: &Store,
    candidate: &FolderCandidate,
    modified_at_ns: i64,
) -> bae_import_base::file_tag_snapshot::EmbeddedPictureFact {
    use bae_import_base::file_tag_snapshot::{
        EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot,
        FileTags, TagReading,
    };
    let tables = crate::ImportTables::new(db.clone());
    let hash = candidate.files.content_hash();
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft;
    let picture = EmbeddedPictureFact::test_jpeg(vec![1, 2, 3, 4]);
    let front = FilePictureFact {
        hash: picture.hash.clone(),
        picture_type: bae_catalogs::remote_image::CoverImageType::Front,
    };
    let mut files: Vec<FileTagFact> = candidate
        .files
        .audio()
        .map(|audio| FileTagFact {
            pictures: Vec::new(),
            observation: FileObservation::scanned(audio),
            tags: TagReading::Stated(FileTags::untagged()),
        })
        .collect();
    files[0].pictures.push(front);
    files[0].observation.modified_at_ns = modified_at_ns;
    let snapshot = FileTagSnapshot { files, pictures: vec![picture.clone()] };
    tables
        .apply_file_metadata(
            &candidate.key(),
            &as_read(&tables, &hash).await,
            &snapshot,
            &draft,
            Some(&bae_import_base::cover_art::PreparedCover::Embedded(picture.hash.clone())),
            &coven::UuidIds,
        )
        .await
        .unwrap();
    picture
}

impl Library {
    /// The pane's controls over the release at `display_path`.
    pub fn pane(&self, display_path: &str) -> crate::import_state::tests::PaneControls {
        crate::import_state::tests::PaneControls::of(&self.db, &self.candidate(display_path))
    }

    /// The person typing `value` into the release's album field `field`.
    pub fn typed(
        &self,
        display_path: &str,
        field: bae_import_base::CandidateEditField,
        value: &str,
    ) -> Write {
        let pane = self.pane(display_path);
        let hash = self.hash(display_path);
        let value = value.to_string();
        Write::step(async move {
            pane.type_field(&hash, field, &value).await.unwrap();
        })
    }

    /// The person typing `title` into the release's album title.
    pub fn draft(&self, display_path: &str, title: &str) -> Write {
        self.typed(display_path, bae_import_base::CandidateEditField::AlbumTitle, title)
    }

    /// The person's file decisions about the release at `display_path`
    /// saved, which moves its files to their next revision, clears its
    /// lookup and keeps its draft.
    pub fn file_decision(&self, display_path: &str) -> Write {
        let preparations = self.preparations();
        let tables = self.tables();
        let candidate = self.candidate(display_path);
        Write::step(async move {
            let hash = candidate.files.content_hash();
            let read = as_read(&tables, &hash).await;
            let draft = tables
                .load_candidate_preparation(&hash)
                .await
                .unwrap()
                .and_then(crate::CandidatePreparationRead::stored)
                .expect("the candidate has a stored preparation")
                .metadata
                .draft;
            preparations
                .store_file_decisions(
                    &read,
                    &candidate.key(),
                    &bae_import_base::folder_scanner::CandidateFileEdits::default(),
                    &[(candidate.key(), candidate.files.clone())],
                    draft,
                )
                .await
                .unwrap();
        })
    }

    /// The person's decisions `edits` about the files of `candidate` saved, with
    /// a blank draft over the tracks that they leave.
    pub fn files_decided(
        &self,
        candidate: &FolderCandidate,
        edits: bae_import_base::folder_scanner::CandidateFileEdits,
    ) -> Write {
        let preparations = self.preparations();
        let tables = self.tables();
        let (key, mut settled) = (candidate.key(), candidate.files.clone());
        settled.apply_candidate_file_edits(&edits).unwrap();
        let draft = bae_import_base::pane::blank_candidate_draft(&settled);
        Write::step(async move {
            let read = as_read(&tables, &settled.content_hash()).await;
            preparations
                .store_file_decisions(&read, &key, &edits, &[(key.clone(), settled)], draft)
                .await
                .unwrap();
        })
    }

    /// The person crediting the release's album to `credits`, in order.
    pub fn credit(&self, display_path: &str, credits: Vec<bae_import_base::Credited>) -> Write {
        let pane = self.pane(display_path);
        let hash = self.hash(display_path);
        Write::step(async move {
            pane.set_album_people(&hash, &credits).await.unwrap();
        })
    }

    /// The person crediting the release's album to `artist` alone.
    pub fn credited_to(&self, display_path: &str, artist: &str) -> Write {
        self.credit(
            display_path,
            vec![bae_import_base::Credited::plain(crate::import_state::tests::credit_named(
                artist,
            ))],
        )
    }

    /// The release's draft and its source replaced, as applying a source
    /// replaces them.
    pub fn metadata(
        &self,
        display_path: &str,
        draft: bae_import_base::RawReleaseEdit,
        provenance: Option<bae_import_base::MetadataProvenance>,
    ) -> Write {
        self.metadata_carrying(display_path, draft, provenance, Vec::new())
    }

    /// [`Library::metadata`], the write carrying `releases` to store the one
    /// its source names.
    pub(crate) fn metadata_carrying(
        &self,
        display_path: &str,
        draft: bae_import_base::RawReleaseEdit,
        provenance: Option<bae_import_base::MetadataProvenance>,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Write {
        let preparations = self.preparations();
        let hash = self.hash(display_path);
        let key = self.key(display_path);
        Write::step(async move {
            preparations
                .replace_metadata(&hash, &key, &draft, provenance.as_ref(), &releases)
                .await
                .unwrap();
        })
    }

    /// A draft of the release at `display_path` that would import: titled as
    /// its folder, credited to one artist, its track titled.
    pub fn valid_draft(&self, display_path: &str) -> Write {
        let title = display_path.rsplit('/').next().unwrap_or(display_path);
        self.metadata(
            display_path,
            crate::import_state::tests::metadata_draft(title, "Artist"),
            None,
        )
    }

    /// The release's draft replaced by a blank one read from `provenance`:
    /// its files' tags that say nothing, or no source with `None`, as
    /// clearing the draft leaves it.
    pub fn blank_answer(
        &self,
        display_path: &str,
        provenance: Option<bae_import_base::MetadataProvenance>,
    ) -> Write {
        let mut draft = crate::import_state::tests::metadata_draft("", "");
        for track in &mut draft.tracks {
            track.title.clear();
        }
        self.metadata(display_path, draft, provenance)
    }

    /// The release at `display_path` linked to `link`, or to nothing.
    pub fn link(&self, display_path: &str, link: Option<bae_import_base::ReleaseLink>) -> Write {
        self.link_carrying(display_path, link, Vec::new())
    }

    /// [`Library::link`], the write carrying `releases` to store the ones the
    /// link names.
    pub(crate) fn link_carrying(
        &self,
        display_path: &str,
        link: Option<bae_import_base::ReleaseLink>,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Write {
        let preparations = self.preparations();
        let hash = self.hash(display_path);
        Write::step(async move {
            preparations.replace_link(&hash, link.as_ref(), &releases).await.unwrap();
        })
    }

    /// The release at `display_path` linked to an album, its pressing
    /// unknown.
    pub fn linked(&self, display_path: &str) -> Write {
        self.link(
            display_path,
            Some(bae_import_base::ReleaseLink::Album(
                bae_identify::AlbumLink::new([bae_catalogs::records::MetadataRef::new(
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    format!("group-{display_path}"),
                )
                .unwrap()])
                .expect("one album of one catalog"),
            )),
        )
    }

    /// The lookup of the release at `display_path` stored as concluding
    /// `verdict`.
    pub fn concluded(&self, display_path: &str, verdict: TerminalVerdict) -> Write {
        self.concluded_at(display_path, verdict, 0)
    }

    /// The lookup of the release at `display_path`, run over its files'
    /// decisions at `revision`, stored as concluding `verdict`.
    pub fn concluded_at(
        &self,
        display_path: &str,
        verdict: TerminalVerdict,
        revision: u64,
    ) -> Write {
        self.concluded_storing(display_path, verdict, revision, Vec::new())
    }

    /// [`Library::concluded`], the write carrying `releases` to store the
    /// ones its matches name.
    pub fn concluded_carrying(
        &self,
        display_path: &str,
        verdict: TerminalVerdict,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Write {
        self.concluded_storing(display_path, verdict, 0, releases)
    }

    /// The lookup of the release at `display_path`, run over its files'
    /// decisions at `revision`, stored as concluding `verdict` with
    /// `releases` carried.
    fn concluded_storing(
        &self,
        display_path: &str,
        verdict: TerminalVerdict,
        revision: u64,
        releases: Vec<bae_catalogs::source_release::SourceRelease>,
    ) -> Write {
        let preparations = self.preparations();
        let row = NewImportCandidateVerdict {
            content_hash: self.hash(display_path),
            file_edit_revision: revision,
            candidate_key: self.key(display_path),
            verdict,
            signals: crate::import_state::tests::settled_signals(),
            pick: None,
            releases,
            pictures: AnswerPictures::Read,
        };
        Write::step(async move {
            assert!(
                preparations.store_verdict(&row, &coven::UuidIds).await.unwrap(),
                "the verdict lands"
            );
        })
    }

    /// A stored verdict of `kind` over a folder of `track_count` tracks,
    /// finding nothing.
    pub fn verdict(&self, display_path: &str, kind: &str, track_count: Option<u32>) -> Write {
        self.concluded(display_path, verdict_of(kind, track_count))
    }

    /// A found verdict over eleven tracks, whose releases agreement kept make
    /// `pressings` pressings, each listing `source_tracks`.
    pub fn found(
        &self,
        display_path: &str,
        pressings: u32,
        source_tracks: (Option<&str>, Option<i64>),
    ) -> Write {
        self.concluded(
            display_path,
            found_verdict(
                11,
                (0..pressings).map(|pressing| (found_release(pressing, source_tracks), pressing)),
            ),
        )
    }

    /// The person keeping their own draft over what the stored verdict
    /// offered.
    pub fn kept_own_draft(&self, display_path: &str) -> Write {
        let preparations = self.preparations();
        let tables = self.tables();
        let key = self.key(display_path);
        let hash = self.hash(display_path);
        Write::step(async move {
            let read = as_read(&tables, &hash).await;
            preparations.keep_own_draft(&key, &read).await.unwrap();
        })
    }
}

/// A verdict of `kind` over a folder of `track_count` tracks, finding
/// nothing.
pub fn verdict_of(kind: &str, track_count: Option<u32>) -> TerminalVerdict {
    let tracks = || track_count.expect("this verdict counts the folder's tracks");
    match kind {
        "not_found" => TerminalVerdict::NotFoundAnywhere { ledger: None },
        "manual_only" => TerminalVerdict::ManualOnly { track_count: tracks(), ledger: None },
        "failed" => TerminalVerdict::Failed {
            failures: vec![bae_identify::IdentifyFailure::Catalog(
                bae_catalogs::search::SourceFailure {
                    source: bae_catalogs::catalog::Catalog::MusicBrainz,
                    failure: bae_catalogs::LookupFailure::Network,
                },
            )],
            findings: bae_identify::Findings::default(),
            track_count: tracks(),
            ledger: None,
        },
        "error" => TerminalVerdict::Error {
            failure: bae_catalogs::InternalFailure { detail: "bae broke".to_string() },
        },
        "found" => found_verdict(tracks(), std::iter::empty()),
        other => panic!("no verdict is called {other}"),
    }
}

/// A found verdict over a folder of `track_count` tracks, offering each of
/// `offered` in its pressing row.
pub fn found_verdict(
    track_count: u32,
    offered: impl IntoIterator<Item = (MetadataResult, u32)>,
) -> TerminalVerdict {
    let (matches, pressings) = offered.into_iter().unzip();
    TerminalVerdict::Found {
        findings: bae_identify::Findings { matches, pressings, ..Default::default() },
        track_count,
        ledger: None,
    }
}

/// What a found verdict found, to change.
pub fn findings_of(verdict: &mut TerminalVerdict) -> &mut bae_identify::Findings {
    match verdict {
        TerminalVerdict::Found { findings, .. } | TerminalVerdict::Failed { findings, .. } => {
            findings
        }
        other => panic!("{other:?} found nothing"),
    }
}

/// The release `mb-{n}` a lookup found, listing `source_tracks`: its kind
/// (`listed`, `unreadable`, `nothing`) and count.
pub fn found_release(n: u32, source_tracks: (Option<&str>, Option<i64>)) -> MetadataResult {
    let source_tracks = match source_tracks {
        (Some("listed"), Some(count)) => Some(SourceTracks::Listed { count: count as u32 }),
        (Some("unreadable"), None) => Some(SourceTracks::Unreadable),
        (Some("nothing"), None) => Some(SourceTracks::Nothing),
        (None, None) => None,
        other => panic!("no release lists its tracks as {other:?}"),
    };
    MetadataResult {
        source: LookupCatalog::MusicBrainz,
        release_id: format!("mb-{n}"),
        title: "Album".to_string(),
        artist: None,
        year: None,
        labels: Vec::new(),
        area: None,
        status: None,
        packaging: None,
        discogs_details: Vec::new(),
        barcodes: Vec::new(),
        media: bae_types::pressing::StatedMedia::Undescribed,
        links: Vec::new(),
        cover_art: None,
        source_group_id: None,
        album_links: bae_catalogs::album_links::AlbumLinks::NotAsked,
        source_tracks,
        document_failure: None,
        album_first_year: None,
        track_titles: Vec::new(),
        notes: Vec::new(),
    }
}
