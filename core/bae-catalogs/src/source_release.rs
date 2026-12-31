//! One catalog release bae fetched, as bae keeps it.
//!
//! Everything an import surface reads about a release — the picker's detail,
//! the draft a pick projects, the tracklist the auto-import check reads, the records
//! a commit writes, the covers a picker offers — is extracted from the
//! release's documents once, when it is fetched, into a [`SourceRelease`].
//! What depends on the folder's audio is not extracted: which of the release's
//! mediums the audio is a rip of, and how a Discogs tracklist's index and
//! heading rows are laid out against it, are chosen when the release is read
//! against the audio (see `reading`).

use crate::album_links::AlbumLinks;
use crate::catalog::{Catalog, LookupCatalog};
use crate::credits::ArtistCredit;
use crate::medium_coverage::MediumCoverage;
use crate::musicbrainz::DiscogsPage;
use crate::records::{LookupRef, MetadataRef, ReleaseRecord};
use crate::release_metadata::ReleaseMetadata;
use crate::remote_image::{ArchiveCover, CoverEntry, RemoteCover};
use crate::search::{ImportSearchReleaseDetail, SourceFailure};
use crate::{CatalogError, LookupFailure};
use bae_types::pressing::Pressing;
use bae_types::pressing::{Medium, StatedMedia};

/// One fetched release: its facts with every supporting document's
/// contribution already resolved into them, and its full tracklist.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceRelease {
    pub release: LookupRef,
    /// The album the release's own catalog files it under: its MusicBrainz
    /// release group or its Discogs master.
    pub source_group_id: Option<String>,
    /// Album and pressing facts, the release's own first and whatever its
    /// cross-referenced release and album documents supplied where it stated
    /// nothing.
    pub metadata: ReleaseMetadata,
    /// The page on Discogs that has the values this reading took from Discogs:
    /// a Discogs release's own page, or for a MusicBrainz release the page of
    /// the Discogs release or master that gave the album a title, an artist
    /// list, a year or a first year the reading keeps. `None` when Discogs
    /// gave none.
    pub discogs_page: Option<url::Url>,
    /// What the other catalogs say this release, or its album, is — never the
    /// release's own catalog, whose record [`Self::records`] derives. Its
    /// documents' statements, and, once stored, what reading its album's
    /// MusicBrainz release group found the album to be where the documents
    /// reach no record of that catalog (see [`crate::album_links`]).
    pub other_records: Vec<ReleaseRecord>,
    pub covers: ReleaseCovers,
    /// The MusicBrainz release whose Cover Art Archive gallery a picker asks
    /// for: this release itself, or the MusicBrainz release a Discogs release
    /// is cross-referenced to.
    pub archive_release: Option<ArchiveRelease>,
    /// The MusicBrainz release groups whose documents named this release's
    /// album, in the order the album covers were read from them.
    pub archive_groups: Vec<String>,
    pub mediums: Vec<SourceMedium>,
    /// The credits the release states for itself rather than for one track.
    pub release_roles: Vec<RoleCredit>,
    pub catalog: CatalogFacts,
    /// What the release's own document writes about which pressing it is, in
    /// free text and in its order: see
    /// [`crate::search::musicbrainz_release_notes`] and
    /// `crate::search::discogs_release_notes`.
    pub notes: Vec<String>,
    /// The documents the fetch named and did not get, whose facts are
    /// missing from the ones above: supporting documents, and the release's
    /// own where an identify run read it from a Disc ID lookup's answer.
    pub unfetched: Vec<UnfetchedDocument>,
}

/// A catalog release read for a write that may name it: as it is stored,
/// and as import surfaces read it. A release is stored only in the write that
/// names it, so whoever read it holds it until then.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedRelease {
    /// What the release's own documents state, which the write that names
    /// it stores.
    pub stored: SourceRelease,
    /// `stored` with the albums kept album statements join to it (see
    /// [`crate::album_links`]), which is what every surface reads.
    pub release: SourceRelease,
}

/// One document a fetch followed a link to, or started from an answer in
/// place of, and did not get.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnfetchedDocument {
    pub document: crate::records::PayloadSource,
    pub key: String,
    pub reason: UnfetchedReason,
}

/// Why a linked document is missing from a fetched release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnfetchedReason {
    /// Its source was asked and failed, this way.
    Failed(LookupFailure),
    /// Its catalog was not one the read asked: the person switched it off, or
    /// it is Discogs and the library held no key to ask with. A read always
    /// asks its release's own catalog.
    NotAsked,
    /// The read stopped short of it on purpose: an identification read
    /// follows only the documents ranking the release reads, and takes a
    /// release a Disc ID lookup returned from that answer rather than its own
    /// document.
    StoppedShort,
}

/// What a reading of a release went without, as far as it decides which of two
/// readings of one release is kept: the lesser is the fuller. A reading that
/// stopped short of no page comes first, then one with fewer failed pages,
/// then one with fewer pages on catalogs it did not ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Shortfall {
    stopped_short: bool,
    failed: usize,
    not_asked: usize,
}

impl Shortfall {
    /// The shortfall of a reading that went without pages for these reasons.
    pub fn of<'a>(missing: impl IntoIterator<Item = &'a UnfetchedReason>) -> Self {
        let mut shortfall = Self { stopped_short: false, failed: 0, not_asked: 0 };
        for reason in missing {
            match reason {
                UnfetchedReason::StoppedShort => shortfall.stopped_short = true,
                UnfetchedReason::Failed(_) => shortfall.failed += 1,
                UnfetchedReason::NotAsked => shortfall.not_asked += 1,
            }
        }
        shortfall
    }

    /// Whether the reading that went without this is kept over the stored one
    /// that went without `stored`. On a tie the stored one stays.
    pub fn replaces(self, stored: Self) -> bool {
        self < stored
    }
}

/// The images a release's documents offer, in the order a picker shows them.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseCovers {
    /// This pressing's own artwork, whichever catalog printed it.
    pub release: Vec<CoverEntry>,
    /// The album's artwork, which is some release of the album's and may not
    /// be this one.
    pub album: Vec<CoverEntry>,
}

/// A MusicBrainz release as the Cover Art Archive addresses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveRelease {
    pub release_id: String,
    pub group_id: Option<String>,
}

/// What only one catalog's release document states.
#[derive(Debug, Clone, PartialEq)]
pub enum CatalogFacts {
    MusicBrainz {
        /// The releases on other catalogs the document names as the same
        /// release, in relation order.
        links: Vec<MetadataRef>,
        /// What its documents state its album is on the other lookup
        /// catalog: see `crate::payloads::ReleasePayloads::album_statements`.
        album_links: crate::album_links::AlbumLinks,
    },
    Discogs {
        /// What the release's format entries say it is made of, entry by
        /// entry with each entry's quantity.
        media: StatedMedia,
    },
}

impl CatalogFacts {
    /// What a release of these facts with `mediums` states about its media:
    /// a MusicBrainz release each medium's carrier, a Discogs release its
    /// format entries.
    pub fn stated_media(&self, mediums: &[SourceMedium]) -> StatedMedia {
        match self {
            Self::MusicBrainz { .. } if mediums.is_empty() => StatedMedia::Undescribed,
            Self::MusicBrainz { .. } => {
                StatedMedia::PerMedium(mediums.iter().map(|medium| medium.medium).collect())
            }
            Self::Discogs { media, .. } => media.clone(),
        }
    }
}

/// One medium: a disc, a side pair of a record, a layer of a hybrid disc.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceMedium {
    /// The carrier this medium is, `None` where the catalog does not say one
    /// bae knows: the format MusicBrainz states for the medium, or the one a
    /// Discogs release's position prefix or format entries give it (see
    /// `crate::discogs_mediums`).
    pub medium: Option<Medium>,
    /// The disc IDs MusicBrainz has registered against this medium, each
    /// once, in its order; a Discogs medium holds none.
    pub disc_ids: Vec<String>,
    pub entries: Vec<TracklistEntry>,
}

impl SourceMedium {
    /// The medium's tracks in playing order: each sub-track of an index in the index's place,
    /// and no heading.
    pub fn tracks(&self) -> Vec<&TracklistEntry> {
        leaf_tracks(&self.entries)
    }

    /// The side letter each of its rows' positions names, in row order:
    /// `A` of `A1`, none for a position that names none.
    pub(crate) fn side_letters(&self) -> Vec<Option<u8>> {
        self.entries
            .iter()
            .map(|entry| entry.position.as_deref().and_then(crate::release_values::side_letter))
            .collect()
    }

    /// The medium as bae holds one: its carrier, and its sides as
    /// [`crate::release_values::medium_sides`] counts them.
    fn held(&self) -> bae_types::mediums::ReleaseMedium {
        let sides = crate::release_values::medium_sides(self.medium, &self.side_letters()).count;
        bae_types::mediums::ReleaseMedium { carrier: self.medium, sides }
    }
}

/// One row of a tracklist, as its catalog lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct TracklistEntry {
    pub kind: EntryKind,
    /// The position the catalog prints: `A1`, `1-2`, `3`. Unstated where the
    /// catalog prints none.
    pub position: Option<String>,
    /// The title the catalog gives the row. A MusicBrainz track with no
    /// usable title keeps none, and reading it fails.
    pub title: Option<String>,
    pub duration_ms: Option<u64>,
    /// Display credits in the catalog's order.
    pub credits: Vec<DisplayCredit>,
    /// Credits in a role, at their positions among the row's relations or
    /// credits.
    pub roles: Vec<RoleCredit>,
    /// The works a MusicBrainz recording performs, at their positions among
    /// its relations.
    pub works: Vec<PerformedWork>,
    /// A Discogs index's sub-tracks.
    pub children: Vec<TracklistEntry>,
}

/// The tracks among `entries` and among their indexes' sub-tracks, in order.
pub(crate) fn leaf_tracks(entries: &[TracklistEntry]) -> Vec<&TracklistEntry> {
    entries
        .iter()
        .flat_map(|entry| {
            if entry.kind == EntryKind::Index && !entry.children.is_empty() {
                leaf_tracks(&entry.children)
            } else if entry.kind == EntryKind::Track {
                vec![entry]
            } else {
                Vec::new()
            }
        })
        .collect()
}

/// What kind of row a tracklist entry is. Only Discogs lists anything other
/// than tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Track,
    /// A title over the sub-track rows that follow it.
    Heading,
    /// A title holding its sub-tracks as children.
    Index,
}

impl EntryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Track => "track",
            Self::Heading => "heading",
            Self::Index => "index",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "track" => Some(Self::Track),
            "heading" => Some(Self::Heading),
            "index" => Some(Self::Index),
            _ => None,
        }
    }
}

/// One display credit. `artist` is absent where the catalog printed a name
/// with no artist behind it; the printed name still heads the picker's row.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayCredit {
    pub position: i32,
    pub credited_name: String,
    pub artist: Option<ArtistCredit>,
    /// What the catalog prints after the credit when another follows.
    pub join: Option<String>,
}

/// A track's own credits as its display credits state them, place by place:
/// a credit naming an artist as that artist, a printed name with no artist
/// behind it as a credit of that name. The last credit's join is not kept.
pub fn stated_credits(credits: &[DisplayCredit]) -> Vec<crate::credits::SourceCredit> {
    let mut stated: Vec<crate::credits::SourceCredit> = credits
        .iter()
        .filter_map(|credit| {
            let artist = match &credit.artist {
                Some(artist) => artist.clone(),
                None if credit.credited_name.trim().is_empty() => return None,
                None => ArtistCredit::named(credit.credited_name.trim()),
            };
            Some(crate::credits::SourceCredit { credit: artist, join: credit.join.clone() })
        })
        .collect();
    bae_types::credits::drop_last_join(&mut stated, |credit| &mut credit.join);
    stated
}

/// One credit of an artist in a role, and what the artist did.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleCredit {
    pub position: i32,
    pub artist: ArtistCredit,
    pub role: bae_types::credit_role::CreditedAs,
}

/// One work a recording performs, at its position among the recording's
/// relations.
#[derive(Debug, Clone, PartialEq)]
pub struct PerformedWork {
    pub position: i32,
    pub work: SourceWork,
}

/// A MusicBrainz work as one reference to it states it: every reference
/// carries its whole sub-graph, and reading the release expands each work
/// once.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceWork {
    pub musicbrainz_work_id: String,
    pub title: String,
    pub disambiguation: Option<String>,
    pub work_type: Option<String>,
    /// Credits and part relations, in relation order.
    pub events: Vec<SourceWorkEvent>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SourceWorkEvent {
    Credit { artist: ArtistCredit, role: bae_types::credit_role::CreditedAs },
    Part { direction: PartDirection, work: SourceWork },
}

/// Which way a MusicBrainz "parts" relation points from the work stating it:
/// `Forward` names a part of the work, `Backward` the work it is part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartDirection {
    Forward,
    Backward,
}

#[cfg(any(test, feature = "test-utils"))]
impl SourceRelease {
    /// An imaginary release `release` names, titled and credited with
    /// nothing else stated.
    pub fn for_test(release: LookupRef) -> Self {
        let catalog = match release.catalog() {
            LookupCatalog::MusicBrainz => CatalogFacts::MusicBrainz {
                links: Vec::new(),
                album_links: crate::album_links::AlbumLinks::Read(Vec::new()),
            },
            LookupCatalog::Discogs => CatalogFacts::Discogs { media: StatedMedia::Undescribed },
        };
        let discogs_page = release.discogs_release_page();
        Self {
            release,
            source_group_id: None,
            metadata: ReleaseMetadata {
                album: crate::release_metadata::AlbumMetadata {
                    title: "Album Title".to_string(),
                    artists: Vec::new(),
                    year: None,
                    first_year: None,
                },
                pressing: Pressing::blank(),
            },
            discogs_page,
            other_records: Vec::new(),
            covers: ReleaseCovers { release: Vec::new(), album: Vec::new() },
            archive_release: None,
            archive_groups: Vec::new(),
            mediums: Vec::new(),
            release_roles: Vec::new(),
            catalog,
            notes: Vec::new(),
            unfetched: Vec::new(),
        }
    }
}

impl SourceRelease {
    /// The release these facts describe.
    pub fn release(&self) -> &LookupRef {
        &self.release
    }

    /// What this reading went without.
    pub fn shortfall(&self) -> Shortfall {
        Shortfall::of(self.unfetched.iter().map(|document| &document.reason))
    }

    /// The catalog of a page this reading asked for and did not get, where asking again
    /// may get it: the catalog did not answer, or was busy.
    pub fn may_read_more_from(&self) -> Option<Catalog> {
        self.failed_pages()
            .find(|failed| crate::person_sources::may_answer_later(&failed.failure))
            .map(|failed| failed.source)
    }

    /// The depth this release was read to: complete where the read stopped
    /// short of no page.
    pub fn depth(&self) -> crate::payloads::ReadDepth {
        if self.unfetched.iter().any(|document| document.reason == UnfetchedReason::StoppedShort) {
            crate::payloads::ReadDepth::Identification
        } else {
            crate::payloads::ReadDepth::Complete
        }
    }

    /// How the first MusicBrainz page this reading asked for and did not get
    /// failed: a lookup by address, a release or a release group.
    pub fn musicbrainz_failure(&self) -> Option<LookupFailure> {
        self.failed_pages()
            .find(|failed| failed.source == Catalog::MusicBrainz)
            .map(|failed| failed.failure)
    }

    /// The failure that left this release's album unknown: that of a page
    /// this reading asked for and did not get, where its documents name no
    /// album without it (see [`crate::album_links::AlbumLinks::Unread`]).
    pub fn album_failure(&self) -> Option<SourceFailure> {
        match self.album_links() {
            AlbumLinks::Unread => self.failed_pages().next(),
            AlbumLinks::NotAsked | AlbumLinks::Read(_) => None,
        }
    }

    /// Each page this reading asked for whose source failed, with how.
    fn failed_pages(&self) -> impl Iterator<Item = SourceFailure> + '_ {
        self.unfetched.iter().filter_map(|missing| match &missing.reason {
            UnfetchedReason::Failed(failure) => {
                Some(SourceFailure { source: missing.document.catalog(), failure: failure.clone() })
            }
            UnfetchedReason::NotAsked | UnfetchedReason::StoppedShort => None,
        })
    }

    /// Whether reading this release again at `depth`, asking the catalogs
    /// `asked` names, could add what its fetch missed: a document whose source
    /// failed, one on a catalog the fetch did not ask that is asked now, or —
    /// for a complete read — a document an identification read stopped short
    /// of. Anything else missing is what the catalogs answered, and asking
    /// again answers the same.
    pub fn fetch_could_add(
        &self,
        depth: crate::payloads::ReadDepth,
        asked: &[LookupCatalog],
    ) -> bool {
        self.unfetched.iter().any(|document| match document.reason {
            UnfetchedReason::Failed(_) => true,
            UnfetchedReason::NotAsked => {
                document.document.asked_catalog().is_some_and(|catalog| asked.contains(&catalog))
            }
            UnfetchedReason::StoppedShort => match depth {
                crate::payloads::ReadDepth::Identification => false,
                crate::payloads::ReadDepth::Complete => true,
            },
        })
    }

    /// Every catalog identity known for this release at pressing or album
    /// level: its own first, then what the other catalogs say, in catalog
    /// order.
    pub fn records(&self) -> Vec<ReleaseRecord> {
        release_records(&self.release, self.source_group_id.clone(), self.other_records.clone())
    }

    /// Each of the release's mediums as bae holds one, in release order: its
    /// carrier and its sides, which name its sides and discs before any of
    /// them is read onto audio.
    pub fn held_mediums(&self) -> Vec<bae_types::mediums::ReleaseMedium> {
        self.mediums.iter().map(SourceMedium::held).collect()
    }

    /// The mediums the coverage names, in release order.
    pub(crate) fn covered_mediums<'a>(
        &'a self,
        coverage: &'a MediumCoverage,
    ) -> impl Iterator<Item = &'a SourceMedium> + 'a {
        self.mediums
            .iter()
            .enumerate()
            .filter(move |(position, _)| coverage.covers(*position))
            .map(|(_, medium)| medium)
    }

    /// The rows of the covered mediums, in tracklist order.
    pub(crate) fn covered_entries(&self, coverage: &MediumCoverage) -> Vec<TracklistEntry> {
        self.covered_mediums(coverage).flat_map(|medium| medium.entries.iter().cloned()).collect()
    }

    /// The one picture a card of this release shows, of the Cover Art
    /// Archive's ([`crate::remote_image::card_cover`]).
    pub(crate) fn card_cover(&self) -> Option<ArchiveCover> {
        let covers: Vec<ArchiveCover> = self
            .covers
            .release
            .iter()
            .chain(&self.covers.album)
            .filter_map(CoverEntry::archive)
            .collect();
        crate::remote_image::card_cover(covers.iter())
    }

    /// The Discogs releases and masters whose pictures the release's documents
    /// do not state, its own before its album's.
    fn unlisted_discogs_pages(&self) -> impl Iterator<Item = &DiscogsPage> {
        self.covers.release.iter().chain(&self.covers.album).filter_map(|entry| match entry {
            CoverEntry::UnlistedDiscogs(page) => Some(page),
            CoverEntry::Picture(_) => None,
        })
    }

    /// On-demand picker artwork: the Discogs images the release stored, and
    /// what the Cover Art Archive holds for the MusicBrainz release and the
    /// release groups its album was read from.
    async fn gallery_covers(
        &self,
        http: &bae_util::http::Http,
    ) -> Result<Vec<RemoteCover>, CatalogError> {
        let mut covers = Vec::new();
        for entry in self.covers.release.iter().chain(&self.covers.album) {
            if let Some(cover) = entry.picture() {
                if cover.source.catalog() != Catalog::MusicBrainz {
                    crate::remote_image::push_unique_cover(&mut covers, cover.clone());
                }
            }
        }
        if let Some(archive) = &self.archive_release {
            let mut gallery = crate::remote_image::musicbrainz_gallery(
                http,
                &archive.release_id,
                archive.group_id.as_deref(),
            )
            .await?;
            match self.release.catalog() {
                LookupCatalog::MusicBrainz => {
                    gallery.extend(covers);
                    covers = gallery;
                }
                LookupCatalog::Discogs => covers.extend(gallery),
            }
        }
        let covered_group =
            self.archive_release.as_ref().and_then(|archive| archive.group_id.as_deref());
        for group in &self.archive_groups {
            if covered_group == Some(group.as_str()) {
                continue;
            }
            for cover in crate::remote_image::musicbrainz_group_gallery(http, group).await? {
                crate::remote_image::push_unique_cover(&mut covers, cover);
            }
        }
        Ok(covers)
    }

    /// What this release states about its media.
    pub fn stated_media(&self) -> StatedMedia {
        self.catalog.stated_media(&self.mediums)
    }

    /// The releases on other catalogs this release is linked to as the same
    /// release: those a MusicBrainz release's own document names, and for a
    /// Discogs release, whose document names none, the MusicBrainz release
    /// that links its page.
    pub fn links(&self) -> Vec<MetadataRef> {
        match &self.catalog {
            CatalogFacts::MusicBrainz { links, .. } => links.clone(),
            CatalogFacts::Discogs { .. } => self
                .other_records
                .iter()
                .filter(|record| record.catalog() == Catalog::MusicBrainz)
                .filter_map(ReleaseRecord::release_ref)
                .cloned()
                .collect(),
        }
    }

    /// What its documents state its album is on the other lookup catalog:
    /// `NotAsked` for a Discogs release, whose documents state none.
    pub fn album_links(&self) -> crate::album_links::AlbumLinks {
        match &self.catalog {
            CatalogFacts::MusicBrainz { album_links, .. } => album_links.clone(),
            CatalogFacts::Discogs { .. } => crate::album_links::AlbumLinks::NotAsked,
        }
    }

    /// The album's credits, printed as the catalog prints them.
    pub(crate) fn artist_line(&self) -> Option<bae_types::credits::CreditLine> {
        let artists = &self.metadata.album.artists;
        (!artists.is_empty()).then(|| crate::credits::SourceCredit::line(artists))
    }

    /// The pressing this release describes.
    pub fn pressing(&self) -> &Pressing {
        &self.metadata.pressing
    }

    /// What the picker shows of this release as the primary of a pick: its
    /// album and pressing facts and the cover options. It shows no tracklist:
    /// picking a release applies it, and the draft it writes is what the pane
    /// shows.
    ///
    /// `partners` are the pick's other claimed releases, because the cover
    /// options the detail carries are the pick's, not this release's alone.
    pub fn detail(&self, partners: &[SourceRelease]) -> ImportSearchReleaseDetail {
        let pressing = self.pressing().clone();
        ImportSearchReleaseDetail {
            release_id: self.release.key().to_string(),
            source: self.release.catalog(),
            source_group_id: self.source_group_id.clone(),
            title: self.metadata.album.title.clone(),
            artist: self.artist_line(),
            year: pressing.typed.year,
            labels: pressing.typed.labels,
            barcodes: pressing.typed.barcodes,
            facts: pressing.facts,
            media: self.stated_media(),
            links: self.links(),
            cover_art: pick_covers(self, partners),
        }
    }
}

pub fn catalog_rank(catalog: Catalog) -> usize {
    catalog.rank()
}

/// The covers a pick downloads, in the order it tries them: the Cover Art
/// Archive's of [`claimed_covers`], so no Discogs picture is among them, and
/// none holds back the front of a release group.
pub fn pick_covers(primary: &SourceRelease, partners: &[SourceRelease]) -> Vec<ArchiveCover> {
    claimed_covers(primary, partners, |entry| entry.archive().is_some())
        .iter()
        .filter_map(CoverEntry::archive)
        .collect()
}

/// The pictures a pick's releases state, which a cover picker offers, Discogs'
/// among them, in the order of [`claimed_covers`].
pub fn picker_covers(primary: &SourceRelease, partners: &[SourceRelease]) -> Vec<RemoteCover> {
    claimed_covers(primary, partners, |_| true)
        .iter()
        .filter_map(CoverEntry::picture)
        .cloned()
        .collect()
}

/// The entries of a pick's covers that `takes` takes, in their order.
///
/// A pick claims a primary release and, where it names one, that release on
/// each other catalog, and it is picked whole — so its artwork is every
/// claimed release's artwork, not the primary's alone. Every claimed
/// release's own images come first, the primary's first among them, because
/// a pressing's own cover is the one this import wants; each Discogs master's
/// follow in the same order, each of them being some release of the album's
/// and possibly not this one; and the front of a MusicBrainz release group,
/// which may hold nothing, is tried only when nothing before it is stated. An
/// image reachable twice — the release an editor cross-linked to the primary
/// also claimed as a partner, two partners under one master — is listed once.
fn claimed_covers(
    primary: &SourceRelease,
    partners: &[SourceRelease],
    takes: impl Fn(&CoverEntry) -> bool,
) -> Vec<CoverEntry> {
    let claimed = || std::iter::once(primary).chain(partners);
    let mut covers = Vec::new();
    for release in claimed() {
        for entry in release.covers.release.iter().filter(|entry| takes(entry)) {
            crate::remote_image::push_unique_entry(&mut covers, entry.clone());
        }
    }
    let album = || claimed().flat_map(|release| &release.covers.album).filter(|entry| takes(entry));
    for entry in album().filter(|entry| !entry.is_release_group_front()) {
        crate::remote_image::push_unique_entry(&mut covers, entry.clone());
    }
    if !crate::remote_image::states_a_picture(&covers) {
        for entry in album().filter(|entry| entry.is_release_group_front()) {
            crate::remote_image::push_unique_entry(&mut covers, entry.clone());
        }
    }
    covers
}

/// The Discogs releases and masters one pick's releases claim whose pictures
/// are not stated, each once, which a cover picker asks discogs.com about.
pub fn unlisted_discogs_pages(
    primary: &SourceRelease,
    partners: &[SourceRelease],
) -> Vec<DiscogsPage> {
    let mut pages: Vec<DiscogsPage> = Vec::new();
    for release in std::iter::once(primary).chain(partners) {
        for page in release.unlisted_discogs_pages() {
            if !pages.contains(page) {
                pages.push(page.clone());
            }
        }
    }
    pages
}

/// The complete galleries behind [`picker_covers`], for the picker: the same
/// claimed releases, each asked what the Cover Art Archive holds for it.
pub(crate) async fn pick_gallery_covers(
    http: &bae_util::http::Http,
    primary: &SourceRelease,
    partners: &[SourceRelease],
) -> Result<Vec<RemoteCover>, CatalogError> {
    let mut covers = Vec::new();
    for release in std::iter::once(primary).chain(partners) {
        for cover in release.gallery_covers(http).await? {
            crate::remote_image::push_unique_cover(&mut covers, cover);
        }
    }
    Ok(covers)
}

/// Every catalog identity of `release`, filed under `source_group_id`: its own
/// record first, then `others`, what the other catalogs say, in catalog
/// order.
pub fn release_records(
    release: &crate::records::LookupRef,
    source_group_id: Option<String>,
    mut others: Vec<ReleaseRecord>,
) -> Vec<ReleaseRecord> {
    others.sort_by_key(|record| catalog_rank(record.catalog()));
    let mut records = vec![ReleaseRecord::of_lookup(release, source_group_id)];
    records.extend(others);
    records
}

/// The records the releases one pick claims describe together.
///
/// `claimed` is each claimed release's [`SourceRelease::records`], its own
/// record first: the primary's first — the release the draft is read from —
/// then each partner's.
///
/// The primary's facts are read first, so what they say about another catalog
/// stands unless that catalog is one the person themselves claimed — a
/// claimed release's own record outranks what an editor cross-linked to it.
/// The primary's own record is the list's first, the applied one; the rest
/// follow in the order surfaces list catalogs.
pub fn claimed_records(claimed: &[Vec<ReleaseRecord>]) -> Vec<ReleaseRecord> {
    let own_catalog = |release: &Vec<ReleaseRecord>| release.first().map(ReleaseRecord::catalog);
    let mut records: Vec<ReleaseRecord> = Vec::new();
    for release in claimed {
        for record in release.iter().cloned() {
            let claimed_by_the_person = Some(record.catalog()) == own_catalog(release);
            match records.iter_mut().find(|existing| existing.catalog() == record.catalog()) {
                Some(existing) if claimed_by_the_person => *existing = record,
                Some(_) => {}
                None => records.push(record),
            }
        }
    }
    let applied = claimed.first().and_then(own_catalog);
    records
        .sort_by_key(|record| (Some(record.catalog()) != applied, catalog_rank(record.catalog())));
    records
}

#[cfg(test)]
#[path = "source_release_tests.rs"]
mod tests;
