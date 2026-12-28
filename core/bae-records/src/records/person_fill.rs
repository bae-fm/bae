//! What bae stores of a person when the person joins the library or links a
//! catalog record (§2.3, "A person's data"): the bio and links the person's
//! sources give in each library language, where the person keeps none, the
//! members or bands a catalog names, in place of the ones the person had at
//! that end, and Discogs' picture when the person keeps none. The people a
//! fill names as members or bands that the library lacks join it with their
//! own fill, which names no members or bands of theirs.
//!
//! The write that creates the people or links the record stores what was
//! fetched for them before it, in the same transaction, so a person joins or
//! links with their data or not at all.

use super::person_edit::fill_text_on;
use super::person_members::{store_memberships_on, End, MembershipCredit};
use super::person_names::{add_person_other_name_on, own_name_key_on};
use super::*;
use crate::credits::OtherName;
use bae_catalogs::musicbrainz::MbArtistSays;
use bae_catalogs::person_fill::{
    FetchedPerson, FillReach, FilledText, PersonFetcher, PersonFill, PersonLookupFailed,
    PersonRecords,
};
use bae_catalogs::person_sources::CatalogMembership;
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;

/// [`Records::fetch_people_fills`]'s future, boxed. The future contains every
/// source's ask, and an import, a release editor's save and a person's link
/// await it through several async functions. An async function that is handed
/// a future by value can keep room for it more than once, and a debug build's
/// poll frames copy it again, so an unboxed fetch overflows a 2 MiB thread's
/// stack in a save. A boxed fetch is one pointer in each.
type PeopleFillsFetch<'a> =
    Pin<Box<dyn Future<Output = Result<PeopleFills, FillFetchError>> + Send + 'a>>;

/// A person's fill, ready for a write: what the sources give, with the ids the
/// rows it may add take.
#[derive(Debug, Clone)]
pub struct PersonFillWrite {
    texts: Vec<FilledText>,
    /// An id for each link the fill gives, in the order of the texts.
    link_ids: Vec<String>,
    /// The person's band memberships; none for a fill that asks for none.
    memberships: Option<MembershipsWrite>,
    /// What MusicBrainz says of the person.
    says: Option<MbArtistSays>,
    /// The other names the sources give the person.
    other_names: Vec<OtherName>,
    /// The time the names are added at.
    now: String,
}

// What MusicBrainz says of the artist `person_id`, unless the artist keeps
// what it said already.
coven::write!(
    StorePersonDescription(
        person_id: &'p str,
        disambiguation: Option<&'p str>,
        kind: Option<&'p str>,
        country: Option<&'p str>,
        begin_date: Option<&'p str>,
        end_date: Option<&'p str>,
    ),
    r#"
    INSERT INTO person_descriptions (id, disambiguation, kind, country, begin_date, end_date)
    VALUES (:person_id, :disambiguation, :kind, :country, :begin_date, :end_date)
    ON CONFLICT (id) DO NOTHING
"#
);

/// Each end of a person's band memberships that a catalog names anyone at,
/// as credits; none at an end no catalog names anyone at.
#[derive(Debug, Clone)]
struct MembershipsWrite {
    members: Option<Vec<MembershipCredit>>,
    bands: Option<Vec<MembershipCredit>>,
}

impl PersonFillWrite {
    /// `fill` as a write, its new rows taking ids from `ids` and its new
    /// artists the time `now`.
    pub fn new(fill: PersonFill, ids: &dyn coven::IdSource, now: time::UtcDateTime) -> Self {
        let link_ids = fill
            .texts
            .iter()
            .flat_map(|text| &text.links)
            .map(|_| ids.new_id().to_string())
            .collect();
        let credits = |side: Option<Vec<CatalogMembership>>| {
            side.map(|named| {
                named
                    .iter()
                    .map(|membership| {
                        MembershipCredit::of(membership, ids.new_id().to_string(), now)
                    })
                    .collect()
            })
        };
        let memberships = fill.memberships.map(|memberships| MembershipsWrite {
            members: credits(memberships.members),
            bands: credits(memberships.bands),
        });
        let other_names = fill.other_names.iter().map(|name| OtherName::of(name)).collect();
        Self {
            texts: fill.texts,
            link_ids,
            memberships,
            says: fill.says,
            other_names,
            now: now.to_rfc3339(),
        }
    }

    /// Store the fill for the artist `person_id`, an artist of its own: what
    /// MusicBrainz says of it where it keeps nothing said, in each language,
    /// the bio where it keeps no bio and the links where it keeps no link, and
    /// the members and the bands the fill names, each in place of
    /// the ones it had at that end. The other names the fill gives join the
    /// artist's own other names: a name that folds to the artist's own, or to
    /// one it or an artist merged into it already holds, adds nothing, and of
    /// two names that fold to one key the first stays. Returns the artists the memberships add.
    pub fn write_on(
        &self,
        sql: &WriteContext<'_>,
        person_id: &str,
    ) -> Result<Vec<DbPerson>, IdentityWriteError> {
        if let Some(says) = &self.says {
            sql.run(&StorePersonDescriptionParams {
                person_id,
                disambiguation: says.disambiguation.as_deref(),
                kind: says.kind.map(|kind| kind.word()),
                country: says.country.as_deref(),
                begin_date: says.begin.as_deref(),
                end_date: says.end.as_deref(),
            })?;
        }
        let mut link_ids = self.link_ids.iter().cloned();
        for text in &self.texts {
            fill_text_on(sql, person_id, text, &mut link_ids)?;
        }
        if !self.other_names.is_empty() {
            let own = own_name_key_on(sql, person_id)?
                .expect("a fill is written for an artist the write holds");
            for name in &self.other_names {
                add_person_other_name_on(sql, person_id, &own, name, &self.now)?;
            }
        }
        let mut added = Vec::new();
        let Some(memberships) = &self.memberships else {
            return Ok(added);
        };
        if let Some(members) = &memberships.members {
            added.extend(store_memberships_on(sql, person_id, End::Band, members)?);
        }
        if let Some(bands) = &memberships.bands {
            added.extend(store_memberships_on(sql, person_id, End::Member, bands)?);
        }
        Ok(added)
    }
}

/// The records `person` links.
pub(super) fn records_of(person: &DbPerson) -> PersonRecords {
    PersonRecords {
        musicbrainz: person.musicbrainz_artist_id.clone(),
        discogs: person.discogs_artist_id.clone(),
    }
}

/// A person a write fills: the name the write gives them, which a failed
/// fetch names them by, the records bae asks the sources about, and whether
/// it fetches Discogs' picture: a target starts with it for a Discogs
/// record, and the fetch drops it for a person who keeps a picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillTarget {
    /// The person's id in the library.
    pub person_id: String,
    pub name: String,
    pub records: PersonRecords,
    pub picture: bool,
}

impl FillTarget {
    /// `person`, a person a write creates or gives a record, as the write
    /// fills them: with Discogs' picture when they link a Discogs record.
    /// None when they link no record.
    fn new_person(person: &DbPerson) -> Option<Self> {
        let records = records_of(person);
        (!records.is_empty()).then(|| Self {
            person_id: person.id.clone(),
            name: person.name.clone(),
            picture: records.discogs.is_some(),
            records,
        })
    }
}

/// What bae fetched for the people a write fills, before the write: the people
/// the write creates or links, and the people their fills name as members or
/// bands that the library lacks.
#[derive(Debug, Clone, Default)]
pub struct PeopleFills {
    pub people: Vec<FetchedPerson>,
    pub members: Vec<FetchedPerson>,
}

/// Why what a write's people are filled with could not be fetched.
#[derive(Debug, thiserror::Error)]
pub enum FillFetchError {
    #[error(transparent)]
    Person(#[from] PersonLookupFailed),
    #[error(transparent)]
    Library(#[from] IdentityWriteError),
}

impl From<DbError> for FillFetchError {
    fn from(error: DbError) -> Self {
        Self::Library(WriteError::Database(error))
    }
}

impl Records {
    /// The people a write of `credits`, with `picked` and `gone` as the write
    /// takes them, would fill as the library stands now: each it creates that
    /// links a record, and each it gives a MusicBrainz or Discogs id they
    /// lacked.
    pub async fn people_to_fill(
        &self,
        credits: &[DbPerson],
        picked: &[String],
        gone: GonePicked,
    ) -> Result<Vec<FillTarget>, IdentityWriteError> {
        let (credits, picked) = (credits.to_vec(), picked.to_vec());
        self.store
            .read_coven(move |sql| {
                let resolved =
                    PersonCredits { credits: &credits, picked: &picked }.resolve_on(&sql, gone)?;
                Ok(resolved
                    .people_to_fill()
                    .map(|person| {
                        FillTarget::new_person(person)
                            .expect("a person the write fills links a record")
                    })
                    .collect())
            })
            .await
    }

    /// The person `person_id` as linking the record `record_id` in `catalog`
    /// fills them: their records with the new one, and Discogs' picture for
    /// a Discogs record, which the fetch drops when they keep one. None when the link would give them no record: the
    /// library no longer holds them, they link a record in `catalog`
    /// already, or `record_id` is blank.
    pub async fn linked_person_to_fill(
        &self,
        person_id: &str,
        catalog: bae_catalogs::catalog::LookupCatalog,
        record_id: &str,
    ) -> Result<Option<FillTarget>, DbError> {
        let person_id = person_id.to_owned();
        let record_id = record_id.trim().to_owned();
        self.store
            .read_coven(move |sql| {
                let statement =
                    super::person_edits::ArtistRecordsParams { artist: person_id.clone() };
                let Some(held) = bae_store::statement_optional(&sql, &statement)? else {
                    return Ok(None);
                };
                let name = held.name;
                let mut records = PersonRecords {
                    musicbrainz: held.musicbrainz_artist_id,
                    discogs: held.discogs_artist_id,
                };
                let held = records.record_mut(catalog);
                if held.is_some() || record_id.is_empty() {
                    return Ok(None);
                }
                *held = Some(record_id);
                let picture = records.discogs.is_some();
                Ok(Some(FillTarget { person_id, name, records, picture }))
            })
            .await
    }

    /// Fetch what the people `targets` are filled with, asking through
    /// `session`, with the pictures cached in `images`, in the library's
    /// `languages`, then what each person
    /// their fills name as a member or a band, and the library lacks, is
    /// filled with: their texts and picture, and no members or bands. Each
    /// source call is admitted as `class`. A source that can't be reached, or
    /// a picture that can't be fetched, fails the fetch, naming the person.
    pub fn fetch_people_fills<'a>(
        &'a self,
        session: bae_catalogs::providers::CatalogSession,
        images: std::sync::Arc<dyn bae_catalogs::person_fill::PictureImages>,
        diagnostics: &'a bae_diagnostics::Diagnostics,
        languages: Vec<String>,
        mut targets: Vec<FillTarget>,
        class: bae_catalogs::rate_limiter::CallClass,
    ) -> PeopleFillsFetch<'a> {
        Box::pin(async move {
            let fetcher =
                &PersonFetcher::new(session, images, diagnostics.clone(), languages, class);
            let ids: Vec<String> = targets.iter().map(|target| target.person_id.clone()).collect();
            let keeping = self
                .store
                .read_coven(move |sql| {
                    super::image_writes::people_keeping_pictures(
                        &sql,
                        ids.iter().map(String::as_str),
                    )
                })
                .await?;
            for target in &mut targets {
                target.picture &= !keeping.contains(&target.person_id);
            }
            let mut people = Vec::with_capacity(targets.len());
            for target in targets {
                people.push(fetch_target(fetcher, target, FillReach::WithMemberships).await?);
            }
            let new_members = self.new_members_of(&people).await?;
            let mut members = Vec::with_capacity(new_members.len());
            for target in new_members {
                members.push(fetch_target(fetcher, target, FillReach::WithoutMemberships).await?);
            }
            Ok(PeopleFills { people, members })
        })
    }

    /// The records of the people the fills of `people` name as members or
    /// bands whom neither the library nor `people` hold: the people storing
    /// those fills creates.
    async fn new_members_of(
        &self,
        people: &[FetchedPerson],
    ) -> Result<Vec<FillTarget>, IdentityWriteError> {
        let filled: BTreeSet<(bool, &str)> = people
            .iter()
            .flat_map(|person| {
                let musicbrainz = person.records.musicbrainz.as_deref().map(|id| (true, id));
                let discogs = person.records.discogs.as_deref().map(|id| (false, id));
                musicbrainz.into_iter().chain(discogs)
            })
            .collect();
        let named: BTreeMap<PersonRecords, &CatalogMembership> = people
            .iter()
            .flat_map(|person| person.fill.memberships.iter())
            .flat_map(|memberships| {
                memberships.members.iter().flatten().chain(memberships.bands.iter().flatten())
            })
            .map(|membership| (PersonRecords::of_membership(membership), membership))
            .filter(|(records, _)| {
                let id = records.musicbrainz.as_deref().map(|id| (true, id));
                let id = id.or(records.discogs.as_deref().map(|id| (false, id)));
                id.is_some_and(|id| !filled.contains(&id))
            })
            .collect();
        let now = self.store.now_utc();
        let credits: Vec<DbPerson> = named
            .values()
            .map(|membership| {
                MembershipCredit::of(membership, self.ids.new_id().to_string(), now).into_credit()
            })
            .collect();
        let resolved = self
            .store
            .read_coven(move |sql| {
                PersonCredits { credits: &credits, picked: &[] }
                    .resolve_on(&sql, GonePicked::Refuse)
            })
            .await?;
        Ok(resolved.inserts.iter().filter_map(FillTarget::new_person).collect())
    }
}

/// What `fetcher` fetches for `target`, as far as `reach` says, or why it
/// could not, naming the person.
async fn fetch_target(
    fetcher: &PersonFetcher,
    target: FillTarget,
    reach: FillReach,
) -> Result<FetchedPerson, PersonLookupFailed> {
    fetcher
        .fetch(target.records, reach, target.picture)
        .await
        .map_err(|failure| PersonLookupFailed { name: target.name, failure })
}

/// Why storing what was fetched for a write's people was refused.
#[derive(Debug, thiserror::Error)]
pub enum FillRefusal {
    /// The people the write creates are not the people bae fetched for:
    /// the library's people changed between the fetch and the write. Doing
    /// it again fetches against the library as it then stands.
    #[error("the library's people changed while their data was fetched; try again")]
    PeopleChanged,
    #[error(transparent)]
    Identity(#[from] IdentityRefusal),
}

/// Why storing what was fetched for a write's people did not commit.
pub type FillWriteError = WriteError<FillRefusal>;

/// A picture a fill keeps: its row's id, the address it was fetched from, and
/// its place among the files the write stages.
#[derive(Debug, Clone)]
struct PictureWrite {
    id: String,
    source_url: String,
    staged: usize,
}

/// One person's fill as a write stores it.
#[derive(Debug, Clone)]
struct FilledPersonWrite {
    records: PersonRecords,
    fill: PersonFillWrite,
    picture: Option<PictureWrite>,
}

/// What a write stores for the people it fills, ready for the write: each
/// fill with the ids its rows take, and the bytes of the pictures it keeps,
/// which the write stages first.
#[derive(Debug, Clone, Default)]
pub struct PeopleFillsWrite {
    people: Vec<FilledPersonWrite>,
    members: Vec<FilledPersonWrite>,
    /// The bytes of each picture the fills keep, in the order they are
    /// staged, until [`Self::take_pictures`] takes them.
    pictures: Vec<Vec<u8>>,
}

/// The bytes of the pictures a write's fills keep, in the order the fills
/// name them.
pub struct FillPictures(Vec<Vec<u8>>);

impl FillPictures {
    /// Stage each picture as a coven file the write's rows then name.
    pub fn stage_on(self, batch: &mut coven::WriteBatch<'_>) -> StagedFillPictures {
        StagedFillPictures(
            self.0
                .into_iter()
                .map(|bytes| {
                    batch.put_file(
                        crate::synced::PERSON_IMAGES_NAMESPACE,
                        bytes,
                        coven::Place::Cloud,
                    )
                })
                .collect(),
        )
    }
}

/// The files a write staged for the pictures of its fills, in the order
/// [`FillPictures::stage_on`] staged them.
pub struct StagedFillPictures(Vec<coven::FileId>);

impl PeopleFillsWrite {
    /// `fills` as a write, its rows taking ids from `ids` and its new artists
    /// the time `now`.
    pub fn new(fills: PeopleFills, ids: &dyn coven::IdSource, now: time::UtcDateTime) -> Self {
        let mut pictures = Vec::new();
        let mut prepare = |fetched: FetchedPerson| {
            let picture = fetched.picture.map(|picture| {
                pictures.push(picture.jpeg);
                PictureWrite {
                    id: ids.new_id().to_string(),
                    source_url: picture.source_url,
                    staged: pictures.len() - 1,
                }
            });
            FilledPersonWrite {
                records: fetched.records,
                fill: PersonFillWrite::new(fetched.fill, ids, now),
                picture,
            }
        };
        let people = fills.people.into_iter().map(&mut prepare).collect();
        let members = fills.members.into_iter().map(&mut prepare).collect();
        Self { people, members, pictures }
    }

    /// The bytes of the pictures the fills keep, which the write stages
    /// before its rows; the fills keep their rows only.
    pub fn take_pictures(&mut self) -> FillPictures {
        FillPictures(std::mem::take(&mut self.pictures))
    }

    /// Store the fills for the people `to_fill`, the artists the write
    /// creates or gives a record: each that links a record takes the fill
    /// fetched for its records, and its picture only while it keeps none.
    /// Refused when they are not the people the fills were fetched for.
    pub fn write_for_people_on(
        &self,
        sql: &WriteContext<'_>,
        staged: &StagedFillPictures,
        to_fill: &[DbPerson],
    ) -> Result<(), FillWriteError> {
        let filled: Vec<(&str, PersonRecords)> = to_fill
            .iter()
            .map(|person| (person.id.as_str(), records_of(person)))
            .filter(|(_, records)| !records.is_empty())
            .collect();
        let fetched: BTreeSet<&PersonRecords> =
            self.people.iter().map(|person| &person.records).collect();
        let created: BTreeSet<&PersonRecords> = filled.iter().map(|(_, records)| records).collect();
        if fetched != created || fetched.len() != self.people.len() {
            return Err(WriteError::Refused(FillRefusal::PeopleChanged));
        }
        let mut added = Vec::new();
        for (person_id, records) in &filled {
            let person = self
                .people
                .iter()
                .find(|person| person.records == *records)
                .expect("every person filled was fetched for, checked above");
            added.extend(self.write_person_on(sql, staged, person_id, person)?);
        }
        self.write_members_on(sql, staged, &added)
    }

    /// Store the one fill fetched for the artist `person_id`, an artist of its
    /// own the write links a record to. Its picture is kept only while the
    /// artist keeps none.
    pub fn write_for_person_on(
        &self,
        sql: &WriteContext<'_>,
        staged: &StagedFillPictures,
        person_id: &str,
    ) -> Result<(), FillWriteError> {
        let [person] = self.people.as_slice() else {
            panic!("a fill of one person holds {} people", self.people.len());
        };
        let added = self.write_person_on(sql, staged, person_id, person)?;
        self.write_members_on(sql, staged, &added)
    }

    /// Store `person`'s fill for the artist `person_id`, returning the
    /// artists its memberships add. Its picture is kept only while the
    /// artist keeps none.
    fn write_person_on(
        &self,
        sql: &WriteContext<'_>,
        staged: &StagedFillPictures,
        person_id: &str,
        person: &FilledPersonWrite,
    ) -> Result<Vec<DbPerson>, FillWriteError> {
        let added = person
            .fill
            .write_on(sql, person_id)
            .map_err(|error| error.map_refusal(FillRefusal::Identity))?;
        let picture = match &person.picture {
            Some(picture) if !super::image_writes::keeps_person_picture(sql, person_id)? => {
                Some(picture)
            }
            _ => None,
        };
        if let Some(picture) = picture {
            let image = DbPersonImage::copied_from(person_id, &picture.source_url);
            super::image_writes::keep_person_picture_row(
                sql,
                &picture.id,
                &image,
                &staged.0[picture.staged],
            )?;
        }
        Ok(added)
    }

    /// Store the fills of the members and bands, `added`, that the people's
    /// fills created. Refused when they are not the people the fills were
    /// fetched for.
    fn write_members_on(
        &self,
        sql: &WriteContext<'_>,
        staged: &StagedFillPictures,
        added: &[DbPerson],
    ) -> Result<(), FillWriteError> {
        let fetched: BTreeSet<&PersonRecords> =
            self.members.iter().map(|member| &member.records).collect();
        let created: Vec<(&str, PersonRecords)> =
            added.iter().map(|person| (person.id.as_str(), records_of(person))).collect();
        if created.len() != fetched.len()
            || created.iter().any(|(_, records)| !fetched.contains(records))
        {
            return Err(WriteError::Refused(FillRefusal::PeopleChanged));
        }
        for (person_id, records) in &created {
            let member = self
                .members
                .iter()
                .find(|member| member.records == *records)
                .expect("every member created was fetched for, checked above");
            // A member's fill names no members or bands, so it adds no one.
            self.write_person_on(sql, staged, person_id, member)?;
        }
        Ok(())
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// What a write of `credits`, with `picked` and `gone` as the write takes
    /// them, stores for the people it creates when no source answers: no data
    /// for each.
    pub async fn unanswered_fills_for_test(
        &self,
        credits: &[DbPerson],
        picked: &[String],
        gone: GonePicked,
    ) -> PeopleFillsWrite {
        let targets =
            self.people_to_fill(credits, picked, gone).await.expect("the credits resolve");
        let people = targets
            .into_iter()
            .map(|target| FetchedPerson {
                records: target.records,
                fill: PersonFill::default(),
                picture: None,
            })
            .collect();
        PeopleFillsWrite::new(
            PeopleFills { people, members: Vec::new() },
            &*self.ids,
            self.store.now_utc(),
        )
    }

    /// Link the person `person_id` to the record `record_id` in `catalog` as
    /// [`Records::link_person_catalog_record`] does when no source answers:
    /// the person takes no data.
    pub async fn link_person_catalog_record_for_test(
        &self,
        person_id: &str,
        catalog: bae_catalogs::catalog::LookupCatalog,
        record_id: &str,
    ) -> Result<(), super::person_edits::PersonEditError> {
        let target = self
            .linked_person_to_fill(person_id, catalog, record_id)
            .await
            .expect("the person's records read");
        let fill = target.map(|target| {
            let fetched = FetchedPerson {
                records: target.records,
                fill: PersonFill::default(),
                picture: None,
            };
            PeopleFillsWrite::new(
                PeopleFills { people: vec![fetched], members: Vec::new() },
                &*self.ids,
                self.store.now_utc(),
            )
        });
        self.link_person_catalog_record(person_id, catalog, record_id, fill).await
    }

    /// Store `fill` for the artist `person_id` in a write of its own.
    pub async fn fill_person_for_test(&self, person_id: &str, fill: PersonFill) {
        let fill = PersonFillWrite::new(fill, &*self.ids, self.store.now_utc());
        let person_id = person_id.to_owned();
        self.store
            .write(move |sql| fill.write_on(&sql, &person_id).map(drop))
            .await
            .expect("the fill is stored");
    }
}

#[cfg(test)]
#[path = "person_fill_tests.rs"]
mod tests;
