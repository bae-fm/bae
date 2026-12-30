//! What MusicBrainz lists of an artist, a page at a time: the release groups
//! that credit it, the works it is related to and the relationships that
//! credit it on others' releases and recordings, and the releases and
//! recordings those name.
//!
//! MusicBrainz serves a browse or a search at most [`LIST_BATCH`] entries a
//! page. A release-group browse (`release-group?artist=`) lists only the
//! groups whose own artist credit names the artist: not the groups the artist
//! appears on only for a track, and not what a relationship says they did.
//! With `release-group-status=website-default` it also leaves out the groups
//! whose releases are all promotional, bootleg or pseudo-releases. A work
//! browse (`work?artist=`) lists each work any relationship of the artist
//! leads to, a performance or a dedication included. Relationships are read
//! from the artist's own document, which answers all of them at once, and a
//! relationship names a release or a recording without its release group.

use super::*;
use serde::Deserialize;

/// How many entries one browse or search page answers: the most MusicBrainz
/// serves.
pub(crate) const LIST_BATCH: usize = 100;

/// A release group as a list shows it.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct MbListedReleaseGroup {
    pub id: String,
    pub title: String,
    #[serde(
        rename = "first-release-date",
        default,
        deserialize_with = "crate::serde_helpers::empty_string_as_none"
    )]
    pub first_release_date: Option<String>,
    #[serde(rename = "artist-credit", default)]
    pub artist_credit: Vec<MbArtistCredit>,
    #[serde(rename = "secondary-types", default)]
    pub secondary_types: Vec<String>,
}

/// A work as a browse lists it, with its relationships to artists and works.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct MbListedWork {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub relations: Vec<MbRelation>,
}

/// A release, as a search by id answers it or a recording's releases name it.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct MbListedRelease {
    pub id: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    pub status: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::empty_string_as_none")]
    pub date: Option<String>,
    #[serde(rename = "artist-credit", default)]
    pub artist_credit: Vec<MbArtistCredit>,
    #[serde(rename = "release-group")]
    pub release_group: Option<MbListedReleaseGroup>,
}

impl MbListedRelease {
    /// Where the release comes among its album's: an official one before one that is not,
    /// then one that is not `passed_over`, then by date, an undated one last.
    pub(crate) fn rank(&self, passed_over: bool) -> (bool, bool, bool, Option<String>, String) {
        let unofficial = self.status.as_deref() != Some("Official");
        let undated = self.date.is_none();
        (unofficial, passed_over, undated, self.date.clone(), self.id.clone())
    }
}

/// What a relationship of an artist leads to.
#[derive(Debug, Clone)]
pub(crate) enum MbRoleTarget {
    ReleaseGroup(Box<MbListedReleaseGroup>),
    Release(String),
    Recording(String),
}

/// One relationship of an artist to a release group, a release or a
/// recording.
#[derive(Debug, Clone)]
pub(crate) struct MbRoleRelation {
    pub relation: MbRelation,
    pub target: MbRoleTarget,
}

#[derive(Debug, Deserialize)]
struct GroupReleasePage {
    #[serde(rename = "release-count")]
    count: usize,
    releases: Vec<MbListedRelease>,
}

#[derive(Deserialize)]
struct ReleaseGroupPage {
    #[serde(rename = "release-group-count")]
    count: usize,
    #[serde(rename = "release-groups")]
    groups: Vec<MbListedReleaseGroup>,
}

#[derive(Deserialize)]
struct WorkPage {
    #[serde(rename = "work-count")]
    count: usize,
    works: Vec<MbListedWork>,
}

/// The relationships an artist's own document answers, each target by the
/// member MusicBrainz names it with.
#[derive(Deserialize)]
struct RoleDocument {
    #[serde(default)]
    relations: Vec<RoleRelationDocument>,
}

#[derive(Deserialize)]
struct RoleRelationDocument {
    #[serde(flatten)]
    relation: MbRelation,
    release: Option<IdDocument>,
    release_group: Option<MbListedReleaseGroup>,
    recording: Option<IdDocument>,
}

#[derive(Deserialize)]
struct IdDocument {
    id: String,
}

#[derive(Deserialize)]
struct ReleaseSearchDocument {
    #[serde(default)]
    releases: Vec<MbListedRelease>,
}

#[derive(Deserialize)]
struct RecordingSearchDocument {
    #[serde(default)]
    recordings: Vec<SearchedRecording>,
}

#[derive(Deserialize)]
struct SearchedRecording {
    id: String,
    #[serde(rename = "artist-credit", default)]
    artist_credit: Vec<MbArtistCredit>,
    #[serde(default)]
    releases: Vec<MbListedRelease>,
}

impl SearchedRecording {
    /// The recording's id and its releases, each with a credit.
    fn into_releases(self) -> (String, Vec<MbListedRelease>) {
        let Self { id, artist_credit, mut releases } = self;
        for release in &mut releases {
            if release.artist_credit.is_empty() {
                release.artist_credit = artist_credit.clone();
            }
        }
        (id, releases)
    }
}

impl MusicBrainz {
    fn release_group_browse_url(&self, artist_id: &str, offset: usize) -> String {
        self.ws2(&format!(
            "release-group?artist={artist_id}&inc=artist-credits&release-group-status=website-default\
             &limit={LIST_BATCH}&offset={offset}&fmt=json"
        ))
    }

    fn group_releases_url(&self, release_group_id: &str, offset: usize) -> String {
        self.ws2(&format!(
            "release?release-group={release_group_id}&limit={LIST_BATCH}&offset={offset}&fmt=json"
        ))
    }

    fn work_browse_url(&self, artist_id: &str, offset: usize) -> String {
        self.ws2(&format!(
            "work?artist={artist_id}&inc=artist-rels+work-rels&limit={LIST_BATCH}&offset={offset}\
             &fmt=json"
        ))
    }

    fn listed_release_url(&self, release_id: &str) -> String {
        self.ws2(&format!("release/{release_id}?inc=release-groups+artist-credits&fmt=json"))
    }

    fn listed_work_url(&self, work_id: &str) -> String {
        self.ws2(&format!("work/{work_id}?inc=artist-rels+work-rels&fmt=json"))
    }

    fn listed_recording_url(&self, recording_id: &str) -> String {
        self.ws2(&format!(
            "recording/{recording_id}?inc=releases+release-groups+artist-credits&fmt=json"
        ))
    }

    fn role_url(&self, artist_id: &str) -> String {
        self.ws2(&format!(
            "artist/{artist_id}?inc=release-group-rels+release-rels+recording-rels+artist-credits\
             &fmt=json"
        ))
    }

    /// The search for the entries whose `field` is one of `ids`.
    fn by_id_url(&self, entity: &str, field: &str, ids: &[String]) -> String {
        let mut url =
            reqwest::Url::parse(&self.ws2(entity)).expect("MusicBrainz base URL is valid");
        url.query_pairs_mut()
            .append_pair("query", &format!("{field}:({})", ids.join(" OR ")))
            .append_pair("limit", &LIST_BATCH.to_string())
            .append_pair("fmt", "json");
        url.to_string()
    }

    /// The document at `url`, parsed. A 404 is MusicBrainz having nothing
    /// under `asked`.
    async fn list_document<T: serde::de::DeserializeOwned>(
        &self,
        label: &'static str,
        url: String,
        asked: &str,
        class: CallClass,
    ) -> Result<T, MusicBrainzError> {
        self.retried(label, class, || async {
            let body = match self.get_unkept(&url, class).await {
                Ok(body) => body,
                Err(MusicBrainzError::Provider { status: Some(404), .. }) => {
                    return Err(MusicBrainzError::NotFound(asked.to_string()));
                }
                Err(error) => return Err(error),
            };
            serde_json::from_str(&body).map_err(|error| {
                MusicBrainzError::Other(format!("Failed to parse {label}: {error}"))
            })
        })
        .await
    }

    /// The release groups that credit the artist, from `offset`, with how
    /// many there are.
    pub(crate) async fn browse_release_groups(
        &self,
        artist_id: &str,
        offset: usize,
        class: CallClass,
    ) -> Result<(Vec<MbListedReleaseGroup>, usize), MusicBrainzError> {
        let url = self.release_group_browse_url(artist_id, offset);
        let page: ReleaseGroupPage =
            self.list_document("MusicBrainz release-group browse", url, artist_id, class).await?;
        Ok((page.groups, page.count))
    }

    /// The releases of the release group, from `offset`, with how many there are.
    pub(crate) async fn browse_group_releases(
        &self,
        release_group_id: &str,
        offset: usize,
        class: CallClass,
    ) -> Result<(Vec<MbListedRelease>, usize), MusicBrainzError> {
        let url = self.group_releases_url(release_group_id, offset);
        let page: GroupReleasePage =
            self.list_document("MusicBrainz release browse", url, release_group_id, class).await?;
        Ok((page.releases, page.count))
    }

    /// The works the artist's relationships lead to, from `offset`, with how
    /// many there are.
    pub(crate) async fn browse_works(
        &self,
        artist_id: &str,
        offset: usize,
        class: CallClass,
    ) -> Result<(Vec<MbListedWork>, usize), MusicBrainzError> {
        let url = self.work_browse_url(artist_id, offset);
        let page: WorkPage =
            self.list_document("MusicBrainz work browse", url, artist_id, class).await?;
        Ok((page.works, page.count))
    }

    /// Each relationship of the artist to a release group, a release or a
    /// recording.
    pub(crate) async fn role_relations(
        &self,
        artist_id: &str,
        class: CallClass,
    ) -> Result<Vec<MbRoleRelation>, MusicBrainzError> {
        let document: RoleDocument = self
            .list_document("MusicBrainz artist roles", self.role_url(artist_id), artist_id, class)
            .await?;
        Ok(document
            .relations
            .into_iter()
            .filter_map(|relation| {
                let RoleRelationDocument { relation, release, release_group, recording } = relation;
                let target = if let Some(group) = release_group {
                    MbRoleTarget::ReleaseGroup(Box::new(group))
                } else if let Some(release) = release {
                    MbRoleTarget::Release(release.id)
                } else {
                    MbRoleTarget::Recording(recording?.id)
                };
                Some(MbRoleRelation { relation, target })
            })
            .collect())
    }

    /// The releases of `ids`, at most [`LIST_BATCH`] of them.
    pub(crate) async fn releases_by_id(
        &self,
        ids: &[String],
        class: CallClass,
    ) -> Result<Vec<MbListedRelease>, MusicBrainzError> {
        let url = self.by_id_url("release", "reid", ids);
        let document: ReleaseSearchDocument =
            self.list_document("MusicBrainz release search", url, "the releases", class).await?;
        Ok(document.releases)
    }

    /// The releases each recording of `ids` is on, at most [`LIST_BATCH`]
    /// recordings. A release that states no artist credit of its own takes its
    /// recording's.
    pub(crate) async fn recording_releases_by_id(
        &self,
        ids: &[String],
        class: CallClass,
    ) -> Result<Vec<(String, Vec<MbListedRelease>)>, MusicBrainzError> {
        let url = self.by_id_url("recording", "rid", ids);
        let document: RecordingSearchDocument = self
            .list_document("MusicBrainz recording search", url, "the recordings", class)
            .await?;
        Ok(document.recordings.into_iter().map(SearchedRecording::into_releases).collect())
    }

    /// The release `release_id`, looked up by itself; none where MusicBrainz
    /// has none.
    pub(crate) async fn listed_release(
        &self,
        release_id: &str,
        class: CallClass,
    ) -> Result<Option<MbListedRelease>, MusicBrainzError> {
        let url = self.listed_release_url(release_id);
        match self.list_document("MusicBrainz listed release", url, release_id, class).await {
            Ok(release) => Ok(Some(release)),
            Err(MusicBrainzError::NotFound(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The work `work_id`, with the artists and the works it relates to.
    pub(crate) async fn listed_work(
        &self,
        work_id: &str,
        class: CallClass,
    ) -> Result<MbWork, MusicBrainzError> {
        let url = self.listed_work_url(work_id);
        self.list_document("MusicBrainz listed work", url, work_id, class).await
    }

    /// The releases the recording `recording_id` is on, looked up by itself;
    /// none where MusicBrainz has no such recording. A release that states no
    /// artist credit of its own takes its recording's.
    pub(crate) async fn listed_recording(
        &self,
        recording_id: &str,
        class: CallClass,
    ) -> Result<Option<Vec<MbListedRelease>>, MusicBrainzError> {
        let url = self.listed_recording_url(recording_id);
        let recording = self
            .list_document::<SearchedRecording>(
                "MusicBrainz listed recording",
                url,
                recording_id,
                class,
            )
            .await;
        match recording {
            Ok(recording) => Ok(Some(recording.into_releases().1)),
            Err(MusicBrainzError::NotFound(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// MusicBrainz answers the release groups of `artist_id` from `offset`
    /// with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_release_group_page(&self, artist_id: &str, offset: usize, raw_json: String) {
        self.seed_response(&self.release_group_browse_url(artist_id, offset), 200, raw_json);
    }

    /// MusicBrainz answers the works of `artist_id` from `offset` with
    /// `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_work_page(&self, artist_id: &str, offset: usize, raw_json: String) {
        self.seed_response(&self.work_browse_url(artist_id, offset), 200, raw_json);
    }

    /// MusicBrainz answers the releases of `release_group_id` with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_group_releases(&self, release_group_id: &str, offset: usize, raw_json: String) {
        self.seed_response(&self.group_releases_url(release_group_id, offset), 200, raw_json);
    }

    /// MusicBrainz answers the relationships of `artist_id` with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_role_relations(&self, artist_id: &str, raw_json: String) {
        self.seed_response(&self.role_url(artist_id), 200, raw_json);
    }

    /// MusicBrainz answers the lookup of `page` alone with a link from each
    /// of `ids`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_discogs_page_links(&self, page: &DiscogsPage, ids: &[&str]) {
        let url = self.discogs_lookup_url(&asked_pages(std::slice::from_ref(page)));
        let relations: Vec<_> = ids.iter().map(|id| page.relation_json(id)).collect();
        let document = serde_json::json!({ "resource": page.resource(), "relations": relations });
        self.seed_response(&url, 200, document.to_string());
    }

    /// MusicBrainz answers the lookup of the release `release_id` with
    /// `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_listed_release(&self, release_id: &str, raw_json: String) {
        self.seed_response(&self.listed_release_url(release_id), 200, raw_json);
    }

    /// MusicBrainz answers the lookup of the work `work_id` with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_listed_work(&self, work_id: &str, raw_json: String) {
        self.seed_response(&self.listed_work_url(work_id), 200, raw_json);
    }

    /// MusicBrainz answers the search for the releases `ids` with `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_releases_by_id(&self, ids: &[String], raw_json: String) {
        self.seed_response(&self.by_id_url("release", "reid", ids), 200, raw_json);
    }

    /// MusicBrainz answers the search for the recordings `ids` with
    /// `raw_json`.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn seed_recordings_by_id(&self, ids: &[String], raw_json: String) {
        self.seed_response(&self.by_id_url("recording", "rid", ids), 200, raw_json);
    }
}
