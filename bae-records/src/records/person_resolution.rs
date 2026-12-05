//! Which library artist an artist credit names — the one rule every write of
//! an artist credit decides by: an import committing its release, and a
//! metadata edit saving its artists. Each runs it inside the transaction that
//! writes the links, so it decides against the library as committed at that
//! moment and nothing another write lands in between can make it wrong.
//!
//! The rule, in order:
//!
//! 1. **A catalog id is decisive.** A credit carrying a MusicBrainz or Discogs
//!    id is the artist holding that id, as the write so far leaves the
//!    library: a library artist followed through any merge, or a new artist
//!    an earlier credit of the same write makes. One id is one artist:
//!    several library artists holding it are merged in the write, into the
//!    smallest id. Where the credit's
//!    two ids disagree — they name two different library artists, or the
//!    artist one names holds another id of the other catalog — the
//!    MusicBrainz id decides: the Discogs id is dropped from the credit and
//!    given to nothing. Where they name a new artist of the write's and
//!    another artist, and no id either holds contradicts the credit or the
//!    other, the new one is the other. MusicBrainz' and Discogs' Various
//!    Artists entries are one artist: a credit naming one by its id alone,
//!    which no artist holds, goes by both, so it is the artist holding the
//!    other's id as this rule decides for a credit carrying both.
//! 2. **Otherwise a new artist, one for each printed name in the write.** A
//!    credit no catalog id places never names a library artist by its name,
//!    even where library artists go by it. Credits of one write that print
//!    the same name, whose catalog ids do not contradict each other, are one
//!    new artist.
//!
//! A credit linked to an existing artist fills in that artist's missing catalog
//! ids and sort name. The artist keeps its own id: row ids are never rewritten,
//! so an artist first created from a name alone keeps the independent id it was
//! created with after a later write gives it a catalog id. Only a *new*
//! artist a catalog names takes the id [`crate::identity::person_id`]
//! derives from that catalog entry, from the ids it holds once the write has
//! decided every credit (`catalog_match`).
//!
//! A read that asks which artist a credit names against the committed
//! library, with no write around it, applies the rule as SQL
//! ([`super::credit_rule::CreditAnswers`]); the tests check that a write of the
//! credit alone decides as that SQL says.

use super::catalog_match::*;
use super::credit_candidates::{candidates_on, IdHolders, LookedUpCredit};
use super::*;
use bae_catalogs::person_fill::PersonRecords;

/// Why a write's credits cannot be written as the library stands. Nothing of
/// the write landed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdentityRefusal {
    /// An artist the person picked left the library after they picked it.
    #[error("artist '{0}' no longer exists")]
    PersonGone(String),
}

/// Why a write that decides which library artist each credit and which
/// library label each release label names did not commit.
pub type IdentityWriteError = WriteError<IdentityRefusal>;

impl From<IdentityRefusal> for IdentityWriteError {
    fn from(refusal: IdentityRefusal) -> Self {
        Self::Refused(refusal)
    }
}

impl Records {
    /// Resolve `credits` and write the rows the resolution inserts and fills
    /// in, in one transaction: the artist step of an import or edit, without
    /// the release around it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_or_create_people(
        &self,
        credits: &[DbPerson],
    ) -> Result<Vec<String>, IdentityWriteError> {
        let credits = credits.to_vec();
        self.store
            .write(move |sql| {
                let resolved = PersonCredits { credits: &credits, picked: &[] }
                    .resolve_on(&sql, GonePicked::Refuse)?;
                resolved.write_on(&sql)?;
                Ok(resolved.ids)
            })
            .await
    }
}

/// The resolved artist of every credit an import or edit writes, in input
/// order, with the rows the same write inserts or fills in.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPeople {
    /// The library id each input credit resolved to, positionally.
    pub ids: Vec<String>,
    /// New artists to insert, each with its final id.
    pub inserts: Vec<DbPerson>,
    /// Existing artists whose empty catalog ids and sort names this write
    /// fills in, as it leaves them.
    pub external_id_updates: Vec<DbPerson>,
    /// The existing artists, among those of `external_id_updates` and the
    /// survivors of `merges`, that this write gives a MusicBrainz or Discogs
    /// id they lacked, as the write leaves them: a lookup of their data
    /// follows, as for an artist who links a catalog record.
    pub gained_records: Vec<DbPerson>,
    /// Library artists holding one catalog id, each merged into the artist
    /// with the smallest id.
    pub merges: Vec<PersonIdMerge>,
    /// The picked credits whose artist the library no longer holds, which
    /// the write decided as credits of their rows, by the id each came in
    /// with.
    pub unpicked: Vec<String>,
}

/// A library artist this write merges into another because both hold one
/// catalog id.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonIdMerge {
    pub survivor: String,
    /// The absorbed artist as this write leaves it, whose ids and sort name
    /// the survivor takes where it has none.
    pub absorbed: DbPerson,
}

impl ResolvedPeople {
    /// The artists this write fills with their sources' data (§2.3, "A
    /// person's data"): the new ones that link a record, and the existing
    /// ones that gain one.
    pub fn people_to_fill(&self) -> impl Iterator<Item = &DbPerson> {
        let links_record = |person: &&DbPerson| !super::person_fill::records_of(person).is_empty();
        self.inserts.iter().filter(links_record).chain(&self.gained_records)
    }

    /// Insert the new artists and fill in the linked ones, before any link
    /// that points at them is written.
    pub fn write_on(&self, tx: &WriteContext<'_>) -> Result<(), DbError> {
        for artist in &self.inserts {
            insert_person_row(tx, artist)?;
        }
        for artist in &self.external_id_updates {
            update_person_external_ids_row(
                tx,
                &artist.id,
                artist.discogs_artist_id.as_deref(),
                artist.musicbrainz_artist_id.as_deref(),
                artist.sort_name.as_deref(),
            )?;
        }
        for merge in &self.merges {
            super::identity_merges::merge_person_on(
                tx,
                &super::identity_merges::PersonMerge {
                    survivor: &merge.survivor,
                    absorbed: &merge.absorbed.id,
                    discogs_artist_id: merge.absorbed.discogs_artist_id.as_deref(),
                    musicbrainz_artist_id: merge.absorbed.musicbrainz_artist_id.as_deref(),
                    sort_name: merge.absorbed.sort_name.as_deref(),
                },
            )?;
        }
        Ok(())
    }

    /// The resolved id of every input credit, keyed by the id it came in with.
    pub fn id_map(&self, credits: &[DbPerson]) -> HashMap<String, String> {
        credits.iter().zip(&self.ids).map(|(credit, id)| (credit.id.clone(), id.clone())).collect()
    }

    #[cfg(desktop)]
    /// The write's album and track links, which name `credits` by the ids
    /// they came in with, each linking the artist its credit resolved to.
    /// A link to an unpicked credit prints what it printed when picked.
    pub(crate) fn relinked_credit_links(
        &self,
        credits: &[DbPerson],
        album_people: &[DbAlbumPerson],
        track_people: &[DbTrackPerson],
    ) -> (Vec<DbAlbumPerson>, Vec<DbTrackPerson>) {
        let person_ids = self.id_map(credits);
        (
            relink_album_people(
                &self.unpicked_printed(credits, album_people, |link| {
                    (&link.person_id, &mut link.credit)
                }),
                &person_ids,
            ),
            relink_track_people(
                &self.unpicked_printed(credits, track_people, |link| {
                    (&link.person_id, &mut link.credit)
                }),
                &person_ids,
            ),
        )
    }

    #[cfg(desktop)]
    /// `links`, each one that names an unpicked credit printing what it
    /// printed when picked: its credit name, else the name the credit's row
    /// in `credits` holds. `parts` gives a link's credit id and credit name.
    fn unpicked_printed<L: Clone>(
        &self,
        credits: &[DbPerson],
        links: &[L],
        parts: impl Fn(&mut L) -> (&String, &mut Option<crate::credits::CreditName>),
    ) -> Vec<L> {
        links
            .iter()
            .map(|link| {
                let mut link = link.clone();
                let (credit_id, credit_name) = parts(&mut link);
                if self.unpicked.contains(credit_id) {
                    let row = credits.iter().find(|credit| credit.id == *credit_id).unwrap_or_else(
                        || panic!("a link names {credit_id}, which no credit of the write is"),
                    );
                    credit_name.get_or_insert_with(|| crate::credits::CreditName::of(&row.name));
                }
                link
            })
            .collect()
    }
}

/// The artist credits one write links, as its links name them. A credit whose
/// id is in `picked` is a library artist a person chose; every other credit is
/// what a source or a person said, resolved by `resolve_people_on` when the
/// write commits.
#[derive(Debug, Default, Clone, Copy)]
pub struct PersonCredits<'a> {
    pub credits: &'a [DbPerson],
    pub picked: &'a [String],
}

impl PersonCredits<'_> {
    /// The credits resolved, a picked artist the library no longer holds as
    /// `gone` says.
    pub fn resolve_on<Q: bae_store::WriterRead>(
        &self,
        sql: &Q,
        gone: GonePicked,
    ) -> Result<ResolvedPeople, IdentityWriteError> {
        let picked: HashSet<String> = self.picked.iter().cloned().collect();
        resolve_people_on(sql, self.credits, &picked, gone)
    }
}

/// What resolving a picked credit does when the library no longer holds its
/// artist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GonePicked {
    /// Refuse the write as [`IdentityRefusal::PersonGone`].
    Refuse,
    /// Decide the credit as a credit of the values its row holds, as a typed
    /// name is decided; the credit is then one of
    /// [`ResolvedPeople::unpicked`]. A new artist it makes takes the row's
    /// id, the id of the artist the library no longer holds.
    AsCredit,
}

/// Resolve every credit an import or edit writes. `picked` names the credits
/// that are library artists a person chose: each resolves to itself while
/// the library holds it, and `gone` says what one it no longer holds does.
/// Every other credit goes through the rule in the module doc,
/// against the committed library and against the rows this same write already
/// decided — so two credits of one release naming one new artist insert it
/// once, and a credit meeting an artist another credit of this write just
/// filled in sees the filled-in ids.
///
/// Within one write a credit that no id places meets the new artists this
/// write already decided on, so two credits printing one name become one new
/// artist.
pub(crate) fn resolve_people_on<Q: bae_store::WriterRead>(
    sql: &Q,
    credits: &[DbPerson],
    picked: &HashSet<String>,
    gone: GonePicked,
) -> Result<ResolvedPeople, IdentityWriteError> {
    #[expect(
        clippy::read_aggregate,
        reason = "sizes the list of ids for the credits it resolves; no screen shows the count"
    )]
    let mut ids = Vec::with_capacity(credits.len());
    let mut inserts: Vec<DbPerson> = Vec::new();
    let mut external_id_updates: Vec<DbPerson> = Vec::new();
    let mut merges: Vec<PersonIdMerge> = Vec::new();
    let mut unpicked = Vec::new();
    // The catalog ids each existing artist held before this write, by id.
    let mut held_ids: HashMap<String, PersonRecords> = HashMap::new();

    let looked_up = credits
        .iter()
        .map(|credit| LookedUpCredit {
            credit,
            picked: picked.contains(&credit.id),
            various: with_both_various_artists_ids(credit),
        })
        .collect();
    for (credit, candidates) in credits.iter().zip(candidates_on(sql, looked_up)?) {
        if picked.contains(&credit.id) {
            if candidates.picked_held {
                ids.push(credit.id.clone());
                continue;
            }
            if gone == GonePicked::Refuse {
                return Err(IdentityRefusal::PersonGone(credit.id.clone()).into());
            }
            unpicked.push(credit.id.clone());
        }

        let so_far = WriteSoFar { inserts: &inserts, staged: &external_id_updates };
        let (credit, matched) =
            settled_catalog_match(candidates.by_ids, candidates.various, credit, so_far);
        let resolved_id = match matched {
            Some(CatalogFound { holder, folded }) => {
                let id = match holder {
                    Holder::Library(held) => {
                        let id = held.row.id.clone();
                        for absorbed in held.absorbed {
                            merge_into(&mut merges, &mut ids, &id, absorbed);
                        }
                        held_ids
                            .entry(id.clone())
                            .or_insert_with(|| super::person_fill::records_of(&held.own));
                        let mut linked = held.row;
                        if let Some(folded) = &folded {
                            linked.fill_missing(folded);
                        }
                        linked.fill_missing(&credit);
                        stage_person_update(&mut external_id_updates, linked);
                        id
                    }
                    Holder::New(pending) => {
                        #[expect(
                            clippy::read_pick,
                            reason = "kept finding: finds the new artist the catalog step names among the artists this write makes"
                        )]
                        let new = inserts
                            .iter_mut()
                            .find(|new| new.id == pending.id)
                            .expect("the catalog step names an artist this write makes");
                        if let Some(folded) = &folded {
                            new.fill_missing(folded);
                        }
                        new.fill_missing(&credit);
                        pending.id
                    }
                };
                if let Some(folded) = folded {
                    remove_pending_people(&mut inserts, &mut ids, &[folded], &id);
                }
                id
            }
            None => resolve_as_new(&credit, &mut inserts),
        };
        ids.push(resolved_id);
    }

    identify_new_rows(&mut inserts, &mut ids);

    let gained_records = gained_records(&external_id_updates, &merges, &held_ids);
    Ok(ResolvedPeople { ids, inserts, external_id_updates, gained_records, merges, unpicked })
}

/// The artists of `updates` that the write leaves with a MusicBrainz or
/// Discogs id they did not hold in `held_ids`, as the write leaves them: with
/// the ids of the artists `merges` fold into them.
fn gained_records(
    updates: &[DbPerson],
    merges: &[PersonIdMerge],
    held_ids: &HashMap<String, PersonRecords>,
) -> Vec<DbPerson> {
    updates
        .iter()
        .filter(|update| !merges.iter().any(|merge| merge.absorbed.id == update.id))
        .filter_map(|update| {
            let mut left = update.clone();
            for merge in merges.iter().filter(|merge| merge.survivor == update.id) {
                left.fill_missing(&merge.absorbed);
            }
            let before = held_ids
                .get(&update.id)
                .expect("an update is staged only for an artist whose ids were noted");
            let now = super::person_fill::records_of(&left);
            let gains = |now: &Option<String>, was: &Option<String>| now.is_some() && was.is_none();
            (gains(&now.musicbrainz, &before.musicbrainz) || gains(&now.discogs, &before.discogs))
                .then_some(left)
        })
        .collect()
}

/// The library artist each of `credits` resolves to when one write commits
/// them all into an empty library, positionally: which credits of a release
/// the commit makes one artist.
#[cfg(any(test, feature = "test-utils"))]
pub async fn resolved_in_an_empty_library(credits: &[DbPerson]) -> Vec<String> {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let credits = credits.to_vec();
    db.read_coven(move |sql| resolve_people_on(&sql, &credits, &HashSet::new(), GonePicked::Refuse))
        .await
        .expect("credits resolve in an empty library")
        .ids
}

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    writer CreditUnderTest(name: String, musicbrainz: Option<String>, discogs: Option<String>),
    r#"
    SELECT answer.*
    FROM @crate::records::credit_rule::CreditAnswers(credits: (
        SELECT bae_person_name_key(:name) AS name_key, :musicbrainz AS musicbrainz_artist_id,
               :discogs AS discogs_artist_id)) AS answer
"#
);

/// The library artist [`super::credit_rule::CreditAnswers`] names for `credit`,
/// if any, after checking that a write committing the credit alone
/// decides as they say: it links the one artist they name, and makes a new
/// artist when they name none. Tests read the rule's answers through it.
#[cfg(any(test, feature = "test-utils"))]
pub fn credit_people_checked_on(
    sql: &impl bae_store::WriterRead,
    credit: &bae_catalogs::credits::ArtistCredit,
) -> Result<Option<crate::ExistingPerson>, DbError> {
    let request = CreditUnderTestParams {
        name: credit.name.clone(),
        musicbrainz: credit.musicbrainz_artist_id.clone(),
        discogs: credit.discogs_artist_id.clone(),
    };
    // The rule answers the one credit it is given.
    let named: Option<crate::ExistingPerson> = bae_store::statement_row(sql, &request)?
        .answer
        .artist
        .map(|json| {
            serde_json::from_str(&json).map_err(|error| {
                DbError::unreadable_json("the rule's answer for a credit", json, error)
            })
        })
        .transpose()?;
    let written = DbPerson {
        id: "credit-under-test".to_string(),
        name: credit.name.clone(),
        sort_name: credit.sort_name.clone(),
        discogs_artist_id: credit.discogs_artist_id.clone(),
        musicbrainz_artist_id: credit.musicbrainz_artist_id.clone(),
        created_at: time::UtcDateTime::MIN,
    };
    let resolved = resolve_people_on(sql, &[written], &HashSet::new(), GonePicked::Refuse)
        .expect("a credit alone resolves against the library");
    match &named {
        Some(one) => assert_eq!(
            (resolved.ids.as_slice(), resolved.inserts.len()),
            ([one.person_id.clone()].as_slice(), 0),
            "the write links the one artist the rule's SQL names for {credit:?}"
        ),
        None => assert_eq!(
            resolved.inserts.iter().map(|new| &new.id).collect::<Vec<_>>(),
            resolved.ids.iter().collect::<Vec<_>>(),
            "the write makes a new artist where the rule's SQL names none for {credit:?}"
        ),
    }
    Ok(named)
}

/// A credit no catalog id placed is the one new artist of this write that
/// prints its name and whose catalog ids agree with the credit's, else a new
/// artist.
fn resolve_as_new(credit: &DbPerson, inserts: &mut Vec<DbPerson>) -> String {
    #[expect(
        clippy::read_filter,
        reason = "kept finding: keeps the new artists of this write whose name and catalog ids match the credit"
    )]
    let pending: Vec<usize> = inserts
        .iter()
        .enumerate()
        .filter(|(_, pending)| {
            bae_types::text_match::same_person_name(&pending.name, &credit.name)
                && ids_agree(*pending, credit)
        })
        .map(|(index, _)| index)
        .collect();
    if let [only] = pending.as_slice() {
        inserts[*only].fill_missing(credit);
        return inserts[*only].id.clone();
    }
    inserts.push(credit.clone());
    credit.id.clone()
}

/// `links` with each one's artist rewritten from the credit id it names to
/// the library artist that credit resolved to. Every link names a credit of
/// the write that resolved `person_ids`, so one naming another is a bug of
/// the write's, which panics in the store's work.
pub fn relink<T: Clone>(
    links: &[T],
    person_ids: &HashMap<String, String>,
    label: &str,
    person_id: impl Fn(&mut T) -> &mut String,
) -> Vec<T> {
    links
        .iter()
        .map(|link| {
            let mut link = link.clone();
            let credit_id = person_id(&mut link);
            let resolved = person_ids.get(credit_id.as_str()).unwrap_or_else(|| {
                panic!("{label} names {credit_id}, which no credit of the write is")
            });
            credit_id.clone_from(resolved);
            link
        })
        .collect()
}

/// The album's credits, resolved. Each place keeps its credit even where two
/// resolve to one artist: the list names that artist twice.
pub fn relink_album_people(
    links: &[DbAlbumPerson],
    person_ids: &HashMap<String, String>,
) -> Vec<DbAlbumPerson> {
    relink(links, person_ids, "album artist", |link| &mut link.person_id)
}

/// Each track's own credits, resolved, every place kept.
pub fn relink_track_people(
    links: &[DbTrackPerson],
    person_ids: &HashMap<String, String>,
) -> Vec<DbTrackPerson> {
    relink(links, person_ids, "track artist", |link| &mut link.person_id)
}

/// The credit with the other catalog's Various Artists id beside the one it
/// names Various Artists by: MusicBrainz' and Discogs' Various Artists
/// entries are one artist. None for any other credit.
fn with_both_various_artists_ids(credit: &DbPerson) -> Option<DbPerson> {
    if !credit.is_various_artists() {
        return None;
    }
    let va = &crate::VARIOUS_ARTISTS;
    match (credit.discogs_artist_id.as_deref(), credit.musicbrainz_artist_id.as_deref()) {
        (Some(_), None) => Some(DbPerson {
            musicbrainz_artist_id: Some(va.musicbrainz.to_string()),
            ..credit.clone()
        }),
        (None, Some(_)) => {
            Some(DbPerson { discogs_artist_id: Some(va.discogs.to_string()), ..credit.clone() })
        }
        (Some(_), Some(_)) | (None, None) => None,
    }
}

/// The credit as the catalog-id step settles it ([`settled`]), and the
/// artist its ids name. A credit naming Various Artists by one catalog's id,
/// which no artist holds, goes by both catalogs' Various Artists ids.
fn settled_catalog_match(
    by_ids: IdHolders,
    various: Option<(DbPerson, IdHolders)>,
    credit: &DbPerson,
    so_far: WriteSoFar<'_, DbPerson>,
) -> (DbPerson, Option<CatalogFound<DbPerson>>) {
    let Ok(matched) = catalog_match(&by_ids, credit, so_far);
    // The artists holding the ids of the credit as it is settled.
    let (credit, holders, matched) = match (matched, various) {
        (CatalogMatch::Unmatched, Some((both, holders))) => {
            let Ok(matched) = catalog_match(&holders, &both, so_far);
            match matched {
                CatalogMatch::Unmatched => (credit.clone(), by_ids, CatalogMatch::Unmatched),
                matched => (both, holders, matched),
            }
        }
        (matched, _) => (credit.clone(), by_ids, matched),
    };
    let Ok(decided) = settled(&holders, credit, matched, so_far);
    decided
}

impl CatalogIds for DbPerson {
    fn catalog_id(&self, column: CatalogColumn) -> Option<&str> {
        match column {
            CatalogColumn::Discogs => self.discogs_artist_id.as_deref(),
            CatalogColumn::MusicBrainz => self.musicbrainz_artist_id.as_deref(),
        }
    }
}

impl CatalogRow for DbPerson {
    fn row_id(&self) -> &str {
        &self.id
    }

    fn set_row_id(&mut self, id: String) {
        self.id = id;
    }

    fn catalog_entry_id(musicbrainz: Option<&str>, discogs: Option<&str>) -> Option<String> {
        crate::identity::person_id(musicbrainz, discogs)
    }

    /// Take each catalog id and the sort name this artist lacks from `other`.
    fn fill_missing(&mut self, other: &Self) {
        if self.discogs_artist_id.is_none() {
            self.discogs_artist_id.clone_from(&other.discogs_artist_id);
        }
        if self.musicbrainz_artist_id.is_none() {
            self.musicbrainz_artist_id.clone_from(&other.musicbrainz_artist_id);
        }
        if self.sort_name.is_none() {
            self.sort_name.clone_from(&other.sort_name);
        }
    }
}

impl CatalogCredit for DbPerson {
    fn by_musicbrainz_alone(&self) -> Self {
        Self { discogs_artist_id: None, ..self.clone() }
    }
}

/// Record that `absorbed` is merged into `survivor`, once, and name the
/// survivor wherever this write already resolved a credit to `absorbed`.
fn merge_into(
    merges: &mut Vec<PersonIdMerge>,
    ids: &mut [String],
    survivor: &str,
    absorbed: DbPerson,
) {
    for id in ids.iter_mut().filter(|id| **id == absorbed.id) {
        *id = survivor.to_string();
    }
    if !merges.iter().any(|merge| merge.absorbed.id == absorbed.id) {
        merges.push(PersonIdMerge { survivor: survivor.to_string(), absorbed });
    }
}

#[expect(
    clippy::read_pick,
    reason = "kept finding: finds the staged update of the artist among this write's staged updates"
)]
fn stage_person_update(staged_updates: &mut Vec<DbPerson>, artist: DbPerson) {
    match staged_updates.iter_mut().find(|staged| staged.id == artist.id) {
        Some(staged) => *staged = artist,
        None => staged_updates.push(artist),
    }
}

fn remove_pending_people(
    pending_people: &mut Vec<DbPerson>,
    resolved_ids: &mut [String],
    absorbed: &[DbPerson],
    survivor_id: &str,
) {
    let absorbed_ids = absorbed.iter().map(|artist| artist.id.as_str()).collect::<HashSet<_>>();
    #[expect(
        clippy::read_filter,
        reason = "kept finding: drops the pending artists this write merges into another"
    )]
    pending_people.retain(|artist| !absorbed_ids.contains(artist.id.as_str()));
    for resolved_id in resolved_ids {
        if absorbed_ids.contains(resolved_id.as_str()) {
            resolved_id.clear();
            resolved_id.push_str(survivor_id);
        }
    }
}

#[cfg(test)]
#[path = "person_resolution_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "person_resolution_gained_tests.rs"]
mod gained_tests;
