//! What bae stores of a person when the person joins the library or links a
//! catalog record (§2.3, "A person's data"): the bio and links the person's
//! sources give in each library language, where the person keeps none, and
//! the members or bands a catalog names, in place of the ones the person had
//! at that end. The write that creates the person or links the record stores
//! it, so the person joins or links with the data in one transaction.

use super::person_edit::fill_text_on;
use super::person_members::{store_memberships_on, End, MembershipCredit};
use super::*;
use bae_catalogs::person_fill::{FilledText, PersonFill};

/// A person's fill, ready for a write: what the sources give, with the ids the
/// rows it may add take.
#[derive(Debug, Clone)]
pub struct PersonFillWrite {
    texts: Vec<FilledText>,
    /// An id for each link the fill gives, in the order of the texts.
    link_ids: Vec<String>,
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
        let credits = |side: Option<Vec<bae_catalogs::person_sources::CatalogMembership>>| {
            side.map(|named| {
                named
                    .iter()
                    .map(|membership| {
                        MembershipCredit::of(membership, ids.new_id().to_string(), now)
                    })
                    .collect()
            })
        };
        Self {
            texts: fill.texts,
            link_ids,
            members: credits(fill.members),
            bands: credits(fill.bands),
        }
    }

    /// Store the fill for the artist `person_id`, an artist of its own: in each
    /// language, the bio where it keeps no bio and the links where it keeps no
    /// link, and the members and the bands the fill names, each in place of
    /// the ones it had at that end.
    pub fn write_on(
        &self,
        sql: &WriteContext<'_>,
        person_id: &str,
    ) -> Result<(), IdentityWriteError> {
        let mut link_ids = self.link_ids.iter().cloned();
        for text in &self.texts {
            fill_text_on(sql, person_id, text, &mut link_ids)?;
        }
        if let Some(members) = &self.members {
            store_memberships_on(sql, person_id, End::Band, members)?;
        }
        if let Some(bands) = &self.bands {
            store_memberships_on(sql, person_id, End::Member, bands)?;
        }
        Ok(())
    }
}

#[cfg(test)]
impl Records {
    /// Store `fill` for the artist `person_id` in a write of its own.
    pub(crate) async fn fill_person_for_test(&self, person_id: &str, fill: PersonFill) {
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
