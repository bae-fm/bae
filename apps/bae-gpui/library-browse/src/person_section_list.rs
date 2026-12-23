//! The rows of one section of a person's page, read live from core: tiles for the albums of the
//! Albums and role sections, rows for the works and for the people of Members and Member of.

use std::ops::Range;

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeError, BridgePersonMember, BridgePersonSectionKind,
    BridgePersonWork,
};
use bae_gpui_bae_kit_services::{BridgeListQueries, PaginatedList, PersonReads};
use gpui::{App, AppContext, Context, Entity, Subscription};

use crate::LibraryPageServices;

enum PersonSectionRows {
    Albums(Entity<PaginatedList<BridgeAlbumAppearance, String>>),
    Works(Entity<PaginatedList<BridgePersonWork, i64>>),
    Members(Entity<PaginatedList<BridgePersonMember, String>>),
}

/// What a section's list has of one row of its view, each row absent until it arrives.
pub(crate) enum SectionContent {
    /// The albums at each of the positions of a row of tiles.
    Albums(Vec<(usize, Option<BridgeAlbumAppearance>)>),
    Member(Option<BridgePersonMember>),
    Work(Option<BridgePersonWork>),
}

/// One section's live list, which tells the view that reads it of each change.
pub(crate) struct PersonSectionList {
    rows: PersonSectionRows,
    _changes: Subscription,
}

/// Matches the three kinds of list, which answer the same questions.
macro_rules! each {
    ($rows:expr, $list:ident => $answer:expr) => {
        match $rows {
            PersonSectionRows::Albums($list) => $answer,
            PersonSectionRows::Works($list) => $answer,
            PersonSectionRows::Members($list) => $answer,
        }
    };
}

impl PersonSectionList {
    /// Start the count and window reads of the section `kind` on the page of `person_id`.
    pub(crate) fn open<V: 'static, S: PersonReads, H: 'static>(
        services: &LibraryPageServices<S, H>,
        person_id: &str,
        kind: &BridgePersonSectionKind,
        cx: &mut Context<V>,
        on_change: fn(&mut V, &mut Context<V>),
    ) -> Self {
        let people = services.people.clone();
        let reporter = services.reporter.clone();
        let person = person_id.to_owned();
        match kind {
            BridgePersonSectionKind::Works => {
                let queries = people.person_works(person, reporter);
                let id = |row: &BridgePersonWork| row.id;
                Self::follow(PersonSectionRows::Works, queries, id, services, cx, on_change)
            }
            BridgePersonSectionKind::Members | BridgePersonSectionKind::MemberOf => {
                let queries = people.person_members(person, kind.clone(), reporter);
                let id = |row: &BridgePersonMember| row.person_id.clone();
                Self::follow(PersonSectionRows::Members, queries, id, services, cx, on_change)
            }
            BridgePersonSectionKind::Albums | BridgePersonSectionKind::Role { .. } => {
                let queries = people.person_albums(person, kind.clone(), reporter);
                let id = |row: &BridgeAlbumAppearance| row.album.id.clone();
                Self::follow(PersonSectionRows::Albums, queries, id, services, cx, on_change)
            }
        }
    }

    pub(crate) fn has_live_count(&self, cx: &App) -> bool {
        each!(&self.rows, list => list.read(cx).count().is_some())
    }

    pub(crate) fn position_count(&self, cx: &App) -> usize {
        each!(&self.rows, list => list.read(cx).position_count())
    }

    /// The failure of the first read, which shows beside the section's rows.
    pub(crate) fn initial_error(&self, cx: &App) -> Option<BridgeError> {
        each!(&self.rows, list => list.read(cx).initial_error().cloned())
    }

    /// A failure after the rows showed.
    pub(crate) fn later_error(&self, cx: &App) -> Option<BridgeError> {
        each!(&self.rows, list => list.read(cx).read_error().cloned())
    }

    pub(crate) fn retry(&self, cx: &mut App) {
        each!(&self.rows, list => list.update(cx, |list, cx| list.retry(cx)))
    }

    /// The rows at `positions`: the albums of each, or the one person or work at the first.
    pub(crate) fn content(&self, positions: Range<usize>, cx: &App) -> SectionContent {
        match &self.rows {
            PersonSectionRows::Albums(albums) => {
                let albums = albums.read(cx);
                let entries = positions.map(|position| (position, albums.row(position).cloned()));
                SectionContent::Albums(entries.collect())
            }
            PersonSectionRows::Members(members) => {
                SectionContent::Member(members.read(cx).row(positions.start).cloned())
            }
            PersonSectionRows::Works(works) => {
                SectionContent::Work(works.read(cx).row(positions.start).cloned())
            }
        }
    }

    /// Have the window hold the rows at `positions`, which the view shows.
    pub(crate) fn set_visible(&self, positions: Range<usize>, cx: &mut App) {
        each!(&self.rows, list => list.update(cx, |list, _| list.set_visible(positions, None)))
    }

    fn follow<V: 'static, S, H: 'static, Row: 'static, Id: PartialEq + 'static>(
        rows: fn(Entity<PaginatedList<Row, Id>>) -> PersonSectionRows,
        queries: BridgeListQueries<Row>,
        id: impl Fn(&Row) -> Id + 'static,
        services: &LibraryPageServices<S, H>,
        cx: &mut Context<V>,
        on_change: fn(&mut V, &mut Context<V>),
    ) -> Self {
        let cancel_failed = services.cancel_failed.clone();
        let list = cx.new(|cx| {
            let unanswered = services.unanswered.clone();
            let mut list =
                PaginatedList::new(queries, unanswered, id, move |error| cancel_failed(error));
            list.open(cx);
            list
        });
        let changes = cx.observe(&list, move |view, _, cx| on_change(view, cx));
        Self { rows: rows(list), _changes: changes }
    }
}
