//! The albums, works and roles the catalogs list for one of their artists,
//! which a person's page shows with what the library holds (§2.3, "A person's
//! page"). A list is read a page at a time, each page answering where the next
//! starts, so a read goes on from where it stopped.
//!
//! MusicBrainz answers three lists. Its release-group browse gives the albums
//! whose own credit names the artist, and its work browse the works the artist
//! wrote. Its roles are the artist's relationships, which the artist's own
//! document answers at once; those that name a release or a recording are then
//! resolved, [`ROLE_BATCH`] at a time, to the release group they belong to.
//! Discogs answers one list, of the masters and releases the artist has a part
//! in, and MusicBrainz is asked which release group links each of them: a
//! master as its group's page, a release as the page of one of the group's
//! releases. So one album of both catalogs is one. A master or release that no
//! one release group links stays apart from the same album MusicBrainz lists,
//! until the library holds that album with both records.
//!
//! What the library's sections list decides what is taken: an album credited
//! to the artist, a work they hold a writing role on, and every other role
//! they hold on an album. An album the artist appears on only as a track's
//! artist is in no section, as in the library.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use bae_types::credit_role::musicbrainz::{credits, Attributes, Reading, Subject};
use bae_types::credit_role::{CreditRole, CreditedAs};

use crate::catalog::LookupCatalog;
use crate::discogs::client::{DiscogsClient, DiscogsListedRelease, DiscogsReleasesPage};
use crate::musicbrainz::{
    DiscogsPage, MbArtistCredit, MbListedRelease, MbListedReleaseGroup, MbListedWork, MbRelation,
    MbRoleRelation, MbRoleTarget, MusicBrainz, MusicBrainzError, LIST_BATCH,
};
use crate::rate_limiter::CallClass;
use crate::remote_image::ARCHIVE;
use crate::servers::CatalogServer;
use crate::{parse_year, CatalogError};
use bae_types::discogs_name::without_suffix;

/// How many releases or recordings one call resolves.
pub const ROLE_BATCH: usize = LIST_BATCH;

/// One of the lists bae reads of a catalog's artist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ArtistList {
    MusicBrainzAlbums,
    MusicBrainzWorks,
    MusicBrainzRoles,
    Discogs,
}

impl ArtistList {
    pub const ALL: [Self; 4] =
        [Self::MusicBrainzAlbums, Self::MusicBrainzWorks, Self::MusicBrainzRoles, Self::Discogs];

    /// The key a stored list is named by.
    pub fn key(self) -> &'static str {
        match self {
            Self::MusicBrainzAlbums => "musicbrainz_albums",
            Self::MusicBrainzWorks => "musicbrainz_works",
            Self::MusicBrainzRoles => "musicbrainz_roles",
            Self::Discogs => "discogs",
        }
    }

    /// The list a stored key names.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|list| list.key() == key)
    }

    /// The catalog whose artist the list is of.
    pub fn catalog(self) -> LookupCatalog {
        match self {
            Self::MusicBrainzAlbums | Self::MusicBrainzWorks | Self::MusicBrainzRoles => {
                LookupCatalog::MusicBrainz
            }
            Self::Discogs => LookupCatalog::Discogs,
        }
    }
}

/// A section of a person's page that an album is listed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlbumSection {
    Albums,
    Role(CreditRole),
}

/// One album or work a catalog lists for an artist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedItem {
    Album(ListedAlbum),
    Work(ListedWork),
}

/// An album a catalog lists for an artist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedAlbum {
    pub page: AlbumPage,
    pub title: String,
    /// The line of the artists it is credited to.
    pub credit: Option<String>,
    pub year: Option<i32>,
    pub cover_url: Option<String>,
    pub sections: Vec<AlbumSection>,
}

/// The catalog page an album is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlbumPage {
    /// A MusicBrainz release group.
    ReleaseGroup(String),
    /// A Discogs master or release, with the MusicBrainz release group that
    /// links it.
    Discogs { page: DiscogsPage, release_group: Option<String> },
}

impl AlbumPage {
    /// The catalog's id of the album: a release group's, or Discogs'
    /// `master:123` or `release:456`.
    pub fn key(&self) -> String {
        match self {
            Self::ReleaseGroup(id) => id.clone(),
            Self::Discogs { page: DiscogsPage::Master(id), .. } => format!("master:{id}"),
            Self::Discogs { page: DiscogsPage::Release(id), .. } => format!("release:{id}"),
        }
    }

    /// The MusicBrainz release group the album is, or that links its page.
    pub fn release_group(&self) -> Option<&str> {
        match self {
            Self::ReleaseGroup(id) => Some(id),
            Self::Discogs { release_group, .. } => release_group.as_deref(),
        }
    }
}

/// A work a catalog lists for an artist who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedWork {
    /// The MusicBrainz work.
    pub id: String,
    pub title: String,
    /// The line of its writers.
    pub credit: Option<String>,
    /// The MusicBrainz work this work is a part of.
    pub part_of: Option<String>,
}

/// What a MusicBrainz relationship names in place of a release group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoleTargetKind {
    Release,
    Recording,
}

/// One role on a release or a recording whose release group is still to be
/// read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedRole {
    pub kind: RoleTargetKind,
    pub id: String,
    pub role: CreditRole,
}

/// What one call of a list answered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListRead {
    pub items: Vec<ListedItem>,
    /// Roles to resolve, which only the MusicBrainz roles list has.
    pub unresolved: Vec<UnresolvedRole>,
    pub next: ListNext,
    pub entries: ListEntries,
}

/// How much of a list the calls from its start through one have answered. An
/// entry that the catalog answered counts, also one that is no item.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListEntries {
    /// How many entries the list has: for the MusicBrainz roles list, the
    /// releases and recordings left to resolve after its first call.
    pub total: u32,
    /// How many of them the calls have answered.
    pub fetched: u32,
}

/// Where the next call of a list reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ListNext {
    /// The catalog has answered the whole list.
    #[default]
    Done,
    /// From this position.
    From(u32),
    /// From the start again: the catalog no longer has what an earlier call
    /// read on from.
    Start,
}

/// The list `list` of the artist `artist_key` from `from`, a position that
/// [`ListNext::From`] gave, or 0 for the list's start. An artist the catalog's
/// own service doesn't have lists nothing. One that a mirror doesn't have
/// fails the call as absent: the mirror's data is up to a month old, so the
/// artist can be too new for it. A server that no longer has the artist at a
/// later position, as after a merge, is read from the start again, so that a
/// part of a list is never taken for the whole.
pub(crate) async fn read_list(
    musicbrainz: &MusicBrainz,
    discogs: Option<&DiscogsClient>,
    list: ArtistList,
    artist_key: &str,
    from: u32,
    class: CallClass,
) -> Result<ListRead, CatalogError> {
    let (server, read) = match list {
        ArtistList::MusicBrainzAlbums => (
            musicbrainz.server(),
            albums(musicbrainz, artist_key, from, class).await.map_err(CatalogError::from),
        ),
        ArtistList::MusicBrainzWorks => (
            musicbrainz.server(),
            works(musicbrainz, artist_key, from, class).await.map_err(CatalogError::from),
        ),
        ArtistList::MusicBrainzRoles => (
            musicbrainz.server(),
            roles(musicbrainz, artist_key, class).await.map_err(CatalogError::from),
        ),
        ArtistList::Discogs => {
            let discogs = discogs.ok_or(CatalogError::DiscogsNotConfigured)?;
            (
                discogs.server(),
                discogs_releases(musicbrainz, discogs, artist_key, from, class).await,
            )
        }
    };
    match read {
        Err(error) if error.is_absent() => {
            let next = match (from, server) {
                (0, CatalogServer::Official) => ListNext::Done,
                (0, CatalogServer::Mirror) => return Err(error),
                _ => ListNext::Start,
            };
            Ok(ListRead { next, ..ListRead::default() })
        }
        read => read,
    }
}

/// The albums the releases or recordings of `targets` are on, each listed in
/// the sections of the roles held on them. `targets` names at most
/// [`ROLE_BATCH`] ids of one kind. A recording is on the album of its earliest
/// official release, one that is no compilation where there is one. A target
/// that no search answers is looked up by itself, and one that is on no album
/// is logged.
pub(crate) async fn resolve_roles(
    musicbrainz: &MusicBrainz,
    kind: RoleTargetKind,
    targets: &BTreeMap<String, Vec<CreditRole>>,
    class: CallClass,
) -> Result<Vec<ListedItem>, CatalogError> {
    let ids: Vec<String> = targets.keys().cloned().collect();
    let found: BTreeMap<String, MbListedRelease> = match kind {
        RoleTargetKind::Release => releases_of(musicbrainz, &ids, class).await?,
        RoleTargetKind::Recording => recording_albums(musicbrainz, &ids, class).await?,
    };
    let mut albums: BTreeMap<String, ListedAlbum> = BTreeMap::new();
    for (target, roles) in targets {
        let album = found
            .get(target)
            .and_then(|release| release.release_group.as_ref().map(|group| (release, group)));
        let Some((release, group)) = album else {
            tracing::warn!("MusicBrainz names no album of the {kind:?} {target}");
            continue;
        };
        let year = parse_year(release.date.as_deref());
        let album = albums
            .entry(group.id.clone())
            .or_insert_with(|| album_of(group, year, &release.artist_credit));
        album.year = earliest(album.year, year);
        for role in roles {
            add_section(album, AlbumSection::Role(role.clone()));
        }
    }
    Ok(albums.into_values().map(ListedItem::Album).collect())
}

/// The releases of `ids` by id, one that a search doesn't answer looked up by
/// itself; one MusicBrainz no longer has is left out.
async fn releases_of(
    musicbrainz: &MusicBrainz,
    ids: &[String],
    class: CallClass,
) -> Result<BTreeMap<String, MbListedRelease>, CatalogError> {
    let mut releases = BTreeMap::new();
    for batch in ids.chunks(LIST_BATCH) {
        for release in musicbrainz.releases_by_id(batch, class).await? {
            releases.insert(release.id.clone(), release);
        }
    }
    for id in ids {
        if !releases.contains_key(id) {
            if let Some(release) = musicbrainz.listed_release(id, class).await? {
                releases.insert(id.clone(), release);
            }
        }
    }
    Ok(releases)
}

/// The release each recording of `ids` is listed on, one that a search doesn't
/// answer looked up by itself.
async fn recording_albums(
    musicbrainz: &MusicBrainz,
    ids: &[String],
    class: CallClass,
) -> Result<BTreeMap<String, MbListedRelease>, CatalogError> {
    let mut answered = BTreeSet::new();
    let mut albums = BTreeMap::new();
    for (id, releases) in musicbrainz.recording_releases_by_id(ids, class).await? {
        answered.insert(id.clone());
        if let Some(release) = first_album(releases) {
            albums.insert(id, release);
        }
    }
    for id in ids {
        if !answered.contains(id) {
            let releases = musicbrainz.listed_recording(id, class).await?.unwrap_or_default();
            if let Some(release) = first_album(releases) {
                albums.insert(id.clone(), release);
            }
        }
    }
    Ok(albums)
}

/// The release of `releases` whose album a recording is listed on.
fn first_album(releases: Vec<MbListedRelease>) -> Option<MbListedRelease> {
    releases.into_iter().filter(|release| release.release_group.is_some()).min_by_key(|release| {
        let compilation = release
            .release_group
            .as_ref()
            .is_some_and(|group| group.secondary_types.iter().any(|kind| kind == "Compilation"));
        release.rank(compilation)
    })
}

/// The earlier of two years, one that is unknown after every year.
fn earliest(left: Option<i32>, right: Option<i32>) -> Option<i32> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (year, None) | (None, year) => year,
    }
}

fn add_section(album: &mut ListedAlbum, section: AlbumSection) {
    if !album.sections.contains(&section) {
        album.sections.push(section);
    }
}

/// The line MusicBrainz prints for `credit`; none where it names nobody.
fn credit_line(credit: &[MbArtistCredit]) -> Option<String> {
    let line: String = credit
        .iter()
        .flat_map(|credit| [credit.name.as_str(), credit.joinphrase.as_deref().unwrap_or_default()])
        .collect();
    let line = line.trim();
    (!line.is_empty()).then(|| line.to_string())
}

/// The release group `group` as an album of no section yet.
fn album_of(
    group: &MbListedReleaseGroup,
    year: Option<i32>,
    credit: &[MbArtistCredit],
) -> ListedAlbum {
    ListedAlbum {
        page: AlbumPage::ReleaseGroup(group.id.clone()),
        title: group.title.clone(),
        credit: credit_line(credit),
        year,
        cover_url: Some(format!("{ARCHIVE}/release-group/{}/front-500", group.id)),
        sections: Vec::new(),
    }
}

/// Where a browse reads on from, after answering `answered` entries from
/// `from` of `count`. A page with no entry before the count is an answer bae
/// cannot take for the list's end.
fn browsed_to(from: u32, answered: usize, count: usize) -> Result<ListNext, MusicBrainzError> {
    let next = from.saturating_add(u32::try_from(answered).unwrap_or(u32::MAX));
    if next as usize >= count {
        Ok(ListNext::Done)
    } else if answered == 0 {
        Err(MusicBrainzError::Other(format!("MusicBrainz answered no entry at {from} of {count}")))
    } else {
        Ok(ListNext::From(next))
    }
}

/// The entries of a browse that answered `answered` of `count` from `from`.
fn browsed_entries(from: u32, answered: usize, count: usize) -> ListEntries {
    let answered = u32::try_from(answered).unwrap_or(u32::MAX);
    ListEntries {
        total: u32::try_from(count).unwrap_or(u32::MAX),
        fetched: from.saturating_add(answered),
    }
}

async fn albums(
    musicbrainz: &MusicBrainz,
    artist_key: &str,
    from: u32,
    class: CallClass,
) -> Result<ListRead, MusicBrainzError> {
    let (groups, count) =
        musicbrainz.browse_release_groups(artist_key, from as usize, class).await?;
    let next = browsed_to(from, groups.len(), count)?;
    let entries = browsed_entries(from, groups.len(), count);
    let items = groups
        .iter()
        .map(|group| {
            let year = parse_year(group.first_release_date.as_deref());
            let mut album = album_of(group, year, &group.artist_credit);
            album.sections.push(AlbumSection::Albums);
            ListedItem::Album(album)
        })
        .collect();
    Ok(ListRead { items, unresolved: Vec::new(), next, entries })
}

/// The roles `relation` states on `subject`, without the writing roles: a
/// writing role is what the Works section lists.
fn relation_roles(subject: Subject, relation: &MbRelation) -> Vec<CreditRole> {
    stated_roles(subject, relation).into_iter().filter(|role| !is_writing(role)).collect()
}

fn stated_roles(subject: Subject, relation: &MbRelation) -> Vec<CreditRole> {
    let Some(relation_type) = relation.relation_type.as_deref() else {
        return Vec::new();
    };
    let attributes = Attributes {
        names: &relation.attributes,
        ids: &relation.attribute_ids,
        credits: &relation.attribute_credits,
        values: &relation.attribute_values,
    };
    let stated: Vec<CreditedAs> = match credits(subject, relation_type, attributes) {
        Reading::Credits(stated) => stated,
        Reading::Unlisted(stated) => vec![stated],
        Reading::NotACredit => Vec::new(),
    };
    stated.into_iter().map(|credited| credited.role).collect()
}

fn is_writing(role: &CreditRole) -> bool {
    matches!(role, CreditRole::Kind(kind) if kind.is_writing())
}

async fn works(
    musicbrainz: &MusicBrainz,
    artist_key: &str,
    from: u32,
    class: CallClass,
) -> Result<ListRead, MusicBrainzError> {
    let (works, count) = musicbrainz.browse_works(artist_key, from as usize, class).await?;
    let next = browsed_to(from, works.len(), count)?;
    let entries = browsed_entries(from, works.len(), count);
    let items =
        works.iter().filter_map(|work| work_of(work, artist_key)).map(ListedItem::Work).collect();
    Ok(ListRead { items, unresolved: Vec::new(), next, entries })
}

/// `work` as a work of the Works section; none where the artist holds no
/// writing role on it.
fn work_of(work: &MbListedWork, artist_key: &str) -> Option<ListedWork> {
    let mut writers: Vec<&str> = Vec::new();
    let mut written = false;
    let mut part_of = None;
    for relation in &work.relations {
        if let Some(artist) = relation.artist.as_ref() {
            if !stated_roles(Subject::Work, relation).iter().any(is_writing) {
                continue;
            }
            written |= artist.id.as_deref() == Some(artist_key);
            if let Some(name) = artist.name.as_deref() {
                if !writers.contains(&name) {
                    writers.push(name);
                }
            }
        } else if relation.relation_type.as_deref() == Some("parts")
            && relation.direction.as_deref() == Some("backward")
        {
            part_of = relation.work.as_ref().map(|parent| parent.id.clone());
        }
    }
    written.then(|| ListedWork {
        id: work.id.clone(),
        title: work.title.clone(),
        credit: (!writers.is_empty()).then(|| writers.join(", ")),
        part_of,
    })
}

async fn roles(
    musicbrainz: &MusicBrainz,
    artist_key: &str,
    class: CallClass,
) -> Result<ListRead, MusicBrainzError> {
    let relations = musicbrainz.role_relations(artist_key, class).await?;
    let mut albums: BTreeMap<String, ListedAlbum> = BTreeMap::new();
    let mut unresolved: Vec<UnresolvedRole> = Vec::new();
    for MbRoleRelation { relation, target } in relations {
        let (subject, kind, id) = match target {
            MbRoleTarget::ReleaseGroup(group) => {
                for role in relation_roles(Subject::Release, &relation) {
                    let album = albums.entry(group.id.clone()).or_insert_with(|| {
                        let year = parse_year(group.first_release_date.as_deref());
                        album_of(&group, year, &group.artist_credit)
                    });
                    add_section(album, AlbumSection::Role(role));
                }
                continue;
            }
            MbRoleTarget::Release(id) => (Subject::Release, RoleTargetKind::Release, id),
            MbRoleTarget::Recording(id) => (Subject::Recording, RoleTargetKind::Recording, id),
        };
        for role in relation_roles(subject, &relation) {
            let role = UnresolvedRole { kind, id: id.clone(), role };
            if !unresolved.contains(&role) {
                unresolved.push(role);
            }
        }
    }
    let items = albums.into_values().map(ListedItem::Album).collect();
    let targets: BTreeSet<(RoleTargetKind, &str)> =
        unresolved.iter().map(|role| (role.kind, role.id.as_str())).collect();
    let total = u32::try_from(targets.len()).unwrap_or(u32::MAX);
    let entries = ListEntries { total, fetched: 0 };
    Ok(ListRead { items, unresolved, next: ListNext::Done, entries })
}

/// The sections Discogs' `role` lists an entry in: Albums for the artist's
/// own, none for an appearance that states no role, and else the sections of
/// the roles the words state.
fn discogs_sections(role: &str) -> Vec<AlbumSection> {
    match role {
        "Main" => vec![AlbumSection::Albums],
        "Appearance" | "TrackAppearance" | "UnofficialRelease" | "" => Vec::new(),
        words => bae_types::credit_role::discogs::credits(words)
            .into_iter()
            .map(|credited| credited.role)
            .filter(|role| !is_writing(role))
            .map(AlbumSection::Role)
            .collect(),
    }
}

/// `listed` as an album of its sections; none where it is in none.
fn discogs_album(listed: DiscogsListedRelease) -> Option<(DiscogsPage, ListedAlbum)> {
    let sections = discogs_sections(&listed.role);
    let page = match listed.master {
        true => DiscogsPage::Master(listed.id),
        false => DiscogsPage::Release(listed.id),
    };
    (!sections.is_empty()).then(|| {
        let album = ListedAlbum {
            page: AlbumPage::Discogs { page: page.clone(), release_group: None },
            title: listed.title,
            credit: listed.artist.map(|artist| without_suffix(&artist)),
            year: listed.year.and_then(|year| i32::try_from(year).ok()),
            // No list shows a picture of Discogs'.
            cover_url: None,
            sections,
        };
        (page, album)
    })
}

async fn discogs_releases(
    musicbrainz: &MusicBrainz,
    discogs: &DiscogsClient,
    artist_key: &str,
    from: u32,
    class: CallClass,
) -> Result<ListRead, CatalogError> {
    let page = from.max(1);
    let DiscogsReleasesPage { releases: listed, pages, entries } =
        discogs.artist_releases(artist_key, page, class).await?;
    let mut albums: BTreeMap<String, (DiscogsPage, ListedAlbum)> = BTreeMap::new();
    for (discogs_page, album) in listed.into_iter().filter_map(discogs_album) {
        match albums.get_mut(&album.page.key()) {
            Some((_, held)) => {
                for section in album.sections {
                    add_section(held, section);
                }
            }
            None => {
                albums.insert(album.page.key(), (discogs_page, album));
            }
        }
    }
    let groups = linking_groups(musicbrainz, albums.values().map(|(page, _)| page), class).await?;
    let items = albums
        .into_values()
        .map(|(discogs_page, mut album)| {
            let release_group = groups.get(&discogs_page).cloned();
            album.page = AlbumPage::Discogs { page: discogs_page, release_group };
            ListedItem::Album(album)
        })
        .collect();
    let next = if page < pages { ListNext::From(page + 1) } else { ListNext::Done };
    Ok(ListRead { items, unresolved: Vec::new(), next, entries })
}

/// The MusicBrainz release group of each of `pages` that exactly one links: a
/// master's page its groups link, a release's page the releases of its group
/// link. A page that groups of two albums link is none's.
async fn linking_groups<'a>(
    musicbrainz: &MusicBrainz,
    pages: impl Iterator<Item = &'a DiscogsPage>,
    class: CallClass,
) -> Result<HashMap<DiscogsPage, String>, CatalogError> {
    let pages: Vec<DiscogsPage> = pages.cloned().collect();
    if pages.is_empty() {
        return Ok(HashMap::new());
    }
    let linked = musicbrainz.lookup_discogs_pages(&pages, class).await?;
    let release_ids: BTreeSet<&String> = linked
        .iter()
        .filter(|(page, _)| matches!(page, DiscogsPage::Release(_)))
        .flat_map(|(_, ids)| ids)
        .collect();
    let release_ids: Vec<String> = release_ids.into_iter().cloned().collect();
    let releases = match release_ids.is_empty() {
        true => BTreeMap::new(),
        false => releases_of(musicbrainz, &release_ids, class).await?,
    };
    Ok(linked
        .into_iter()
        .filter_map(|(page, ids)| {
            let groups: BTreeSet<String> = match page {
                DiscogsPage::Master(_) => ids.into_iter().collect(),
                DiscogsPage::Release(_) => ids
                    .iter()
                    .filter_map(|id| releases.get(id)?.release_group.as_ref())
                    .map(|group| group.id.clone())
                    .collect(),
            };
            let mut groups = groups.into_iter();
            match (groups.next(), groups.next()) {
                (Some(group), None) => Some((page, group)),
                _ => None,
            }
        })
        .collect())
}

#[cfg(test)]
#[path = "artist_lists_tests.rs"]
mod tests;
