//! What bae downloaded for a person, as the rows a write stores (§2.3, "A
//! person's data"): the bio and links of each library language, the person's
//! members and bands as one catalog names them, what MusicBrainz says of
//! them and their other names. The people named as members or bands that the
//! library lacks join it with a name and a catalog id.

use super::person_edit::fill_text_on;
use super::person_members::{store_memberships_on, End, MembershipCredit};
use super::person_names::{add_person_other_name_on, own_name_key_on};
use super::*;
use crate::credits::OtherName;
use bae_catalogs::musicbrainz::MbArtistSays;
use bae_catalogs::person_fill::{FilledText, PersonFill, PersonRecords};
use bae_catalogs::person_sources::CatalogMembership;
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;

/// A person's fill, ready for a write: what the sources give, with the ids the
/// rows it may add take.
#[derive(Debug, Clone)]
pub(super) struct PersonFillWrite {
    texts: Vec<FilledText>,
    /// An id for each link the fill gives, in the order of the texts.
    link_ids: Vec<String>,
    memberships: MembershipsWrite,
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
    pub(super) fn new(fill: PersonFill, ids: &dyn coven::IdSource, now: time::UtcDateTime) -> Self {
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
        let memberships = MembershipsWrite {
            members: credits(fill.memberships.members),
            bands: credits(fill.memberships.bands),
        };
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

    /// Leave out the bios, links and other names that `gave` says an earlier
    /// download gave, and answer the ones kept, each by its field and its
    /// key: a bio's and a link's language, a name's folded form.
    pub(super) fn leave_out_given(
        &mut self,
        gave: impl Fn(&str, &str) -> Result<bool, DbError>,
    ) -> Result<Vec<(&'static str, String)>, DbError> {
        let mut kept = Vec::new();
        for text in &mut self.texts {
            let language = text.language.as_str().to_owned();
            if text.bio.is_some() {
                if gave("bio", &language)? {
                    text.bio = None;
                } else {
                    kept.push(("bio", language.clone()));
                }
            }
            if !text.links.is_empty() {
                if gave("links", &language)? {
                    text.links.clear();
                } else {
                    kept.push(("links", language));
                }
            }
        }
        let mut names = Vec::new();
        for name in std::mem::take(&mut self.other_names) {
            if !gave("name", &name.key)? {
                kept.push(("name", name.key.clone()));
                names.push(name);
            }
        }
        self.other_names = names;
        Ok(kept)
    }

    /// Store the fill for the artist `person_id`, an artist of its own: what
    /// MusicBrainz says of it where it keeps nothing said, in each language,
    /// the bio where it keeps no bio and the links where it keeps no link, and
    /// the members and the bands the fill names, each in place of
    /// the ones it had at that end. The other names the fill gives join the
    /// artist's own other names: a name that folds to the artist's own, or to
    /// one it or an artist merged into it already holds, adds nothing, and of
    /// two names that fold to one key the first stays.
    pub(super) fn write_on(
        &self,
        sql: &WriteContext<'_>,
        person_id: &str,
    ) -> Result<(), IdentityWriteError> {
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
        if let Some(members) = &self.memberships.members {
            store_memberships_on(sql, person_id, End::Band, members)?;
        }
        if let Some(bands) = &self.memberships.bands {
            store_memberships_on(sql, person_id, End::Member, bands)?;
        }
        Ok(())
    }
}

/// The records `person` links.
pub(super) fn records_of(person: &DbPerson) -> PersonRecords {
    PersonRecords {
        musicbrainz: person.musicbrainz_artist_id.clone(),
        discogs: person.discogs_artist_id.clone(),
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// Store `fill` for the artist `person_id` in a write of its own.
    pub async fn fill_person_for_test(&self, person_id: &str, fill: PersonFill) {
        let fill = PersonFillWrite::new(fill, &*self.ids, self.store.now_utc());
        let person_id = person_id.to_owned();
        self.store
            .write(move |sql| fill.write_on(&sql, &person_id))
            .await
            .expect("the fill is stored");
    }
}

#[cfg(test)]
#[path = "person_fill_tests.rs"]
mod tests;
