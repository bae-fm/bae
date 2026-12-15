//! The placement's shared test fixtures: a placement row's columns, the
//! rows a test expects, and what a write did to the placement. The tests of
//! each file that keeps the placement read through them: each write to a
//! table the placement is kept from moves exactly the placement rows it
//! should, in that write. `Placement`'s test is here too.

use crate::tests::*;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::BTreeMap;

/// A placement row's columns, past its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placed {
    pub(crate) root_position: i64,
    pub(crate) tab: String,
    pub(crate) pending_state: Option<String>,
    pub(crate) needs_you_reason: Option<String>,
    pub(crate) group_name: Option<String>,
    pub(crate) own_date: Option<i64>,
    pub(crate) unit_date: Option<i64>,
    pub(crate) display_path: Option<String>,
    pub(crate) shown_title: Option<String>,
    pub(crate) shown_people: Option<String>,
}

/// A placement row's key: its watched folder, what it is, and the release's
/// key or the group's folder.
pub type Item = (String, &'static str, String);

/// What a write did to the placement: each row it changed, as it now stands,
/// or `None` for one it took out.
pub(crate) type Moved = BTreeMap<Item, Option<Placed>>;

/// When the scans first saw a folder no filesystem date dates: the time of
/// the test store's clock, in milliseconds.
pub(crate) fn seen() -> i64 {
    bae_store::test_fixtures::fixed_now().unix_timestamp_millis()
}

/// A release on Found nobody has looked up, as its scan alone places it:
/// dated by when the scan first saw its folder.
pub(crate) fn found(display_path: &str) -> Placed {
    Placed {
        root_position: 0,
        tab: "pending".to_string(),
        pending_state: Some("not_looked_up".to_string()),
        needs_you_reason: None,
        group_name: None,
        own_date: Some(seen()),
        unit_date: Some(seen()),
        display_path: Some(display_path.to_string()),
        shown_title: Some(last_component(display_path).to_string()),
        shown_people: None,
    }
}

/// A folder that failed validation, which only Skipped lists.
pub(crate) fn failed_validation(display_path: &str) -> Placed {
    Placed { tab: "skipped".to_string(), pending_state: None, ..found(display_path) }
}

/// The header of the group at `name`, dated `date`.
pub(crate) fn header(name: &str, date: Option<i64>) -> Placed {
    Placed {
        root_position: 0,
        tab: "pending".to_string(),
        pending_state: None,
        needs_you_reason: None,
        group_name: Some(name.to_string()),
        own_date: None,
        unit_date: date,
        display_path: None,
        shown_title: None,
        shown_people: None,
    }
}

fn last_component(display_path: &str) -> &str {
    display_path.rsplit('/').next().unwrap_or(display_path)
}

impl Placed {
    /// On `tab`, where only Found holds a state.
    pub(crate) fn on(self, tab: &str) -> Self {
        Self {
            tab: tab.to_string(),
            pending_state: (tab == "pending").then(|| "not_looked_up".to_string()),
            needs_you_reason: None,
            ..self
        }
    }

    pub(crate) fn state(self, state: &str) -> Self {
        Self { pending_state: Some(state.to_string()), needs_you_reason: None, ..self }
    }

    /// Needing the person, for `reason`.
    pub(crate) fn needs_you(self, reason: &str) -> Self {
        Self {
            pending_state: Some("needs_you".to_string()),
            needs_you_reason: Some(reason.to_string()),
            ..self
        }
    }

    /// Dated `date` and sorting by it.
    pub(crate) fn dated(self, date: i64) -> Self {
        Self { own_date: Some(date), unit_date: Some(date), ..self }
    }

    /// Listed under the group at `name`.
    pub(crate) fn grouped(self, name: &str) -> Self {
        Self { group_name: Some(name.to_string()), ..self }
    }

    pub(crate) fn shown(self, title: &str, artists: Option<&str>) -> Self {
        Self {
            shown_title: Some(title.to_string()),
            shown_people: artists.map(str::to_string),
            ..self
        }
    }
}

pub(crate) trait PlacementLibrary {
    fn release(&self, display_path: &str) -> Item;
    /// The release at the folder `relative` below the watched folder. Only the
    /// Unix test of a folder name that isn't valid UTF-8 spells a release by
    /// its path.
    #[cfg(unix)]
    fn release_at(&self, relative: &std::path::Path) -> Item;
    /// The release the grouping `grouping:{id}` reads.
    fn grouped_release(&self, id: &str) -> Item;
    fn invalid(&self, display_path: &str) -> Item;
    fn group(&self, name: &str) -> Item;
    fn root_text(&self) -> String;
    /// The text of the folder at `display_path`, as a placement row's key
    /// reads back.
    fn text(&self, display_path: &str) -> String;
    /// Every placement row as it stands.
    async fn placed(&self) -> BTreeMap<Item, Placed>;
    /// What running `write` did to the placement.
    async fn moved(&self, write: Write) -> Moved;
    /// What `change`, a write this library's own writes can't make, such as
    /// another device's arriving, did to the placement.
    async fn moved_after(&self, change: impl std::future::Future<Output = ()>) -> Moved;
}

impl PlacementLibrary for Library {
    fn release(&self, display_path: &str) -> Item {
        (self.root_text(), "candidate", self.text(display_path))
    }
    /// The release at the folder `relative` below the watched folder. Only the
    /// Unix test of a folder name that isn't valid UTF-8 spells a release by
    /// its path.
    #[cfg(unix)]
    fn release_at(&self, relative: &std::path::Path) -> Item {
        let folder = bae_import_base::watched_path::folder_below(
            &self.root,
            &bae_import_base::RelativeFolder::of(relative).unwrap(),
        );
        (self.root_text(), "candidate", coven::path_text(&folder))
    }
    /// The release the grouping `grouping:{id}` reads.
    fn grouped_release(&self, id: &str) -> Item {
        (self.root_text(), "candidate", format!("grouping:{id}"))
    }
    fn invalid(&self, display_path: &str) -> Item {
        (self.root_text(), "invalid", self.text(display_path))
    }
    fn group(&self, name: &str) -> Item {
        (self.root_text(), "group", name.to_string())
    }
    fn root_text(&self) -> String {
        coven::path_text(&self.root)
    }
    /// The text of the folder at `display_path`, as a placement row's key
    /// reads back.
    fn text(&self, display_path: &str) -> String {
        coven::path_text(&self.path(display_path))
    }
    /// Every placement row as it stands.
    async fn placed(&self) -> BTreeMap<Item, Placed> {
        self.db
            .read(|sql| {
                let rows =
                    bae_store::statement_rows(&sql, &crate::test_reads::EveryPlacementParams {})?
                        .into_iter()
                        .map(|row| {
                            let item = match row.item.as_str() {
                                "candidate" => "candidate",
                                "invalid" => "invalid",
                                "group" => "group",
                                other => panic!("placement row of unknown item {other}"),
                            };
                            (
                                (row.watched, item, row.key_text),
                                Placed {
                                    root_position: row.root_position,
                                    tab: row.tab,
                                    pending_state: row.pending_state,
                                    needs_you_reason: row.needs_you_reason,
                                    group_name: row.group_name,
                                    own_date: row.own_date,
                                    unit_date: row.unit_date,
                                    display_path: row.display_path,
                                    shown_title: row.shown_title,
                                    shown_people: row.shown_people,
                                },
                            )
                        });
                Ok(rows.into_iter().collect())
            })
            .await
            .unwrap()
    }
    /// What running `write` did to the placement.
    async fn moved(&self, write: Write) -> Moved {
        self.moved_after(self.run(write)).await
    }
    /// What `change`, a write this library's own writes can't make, such as
    /// another device's arriving, did to the placement.
    async fn moved_after(&self, change: impl std::future::Future<Output = ()>) -> Moved {
        let before = self.placed().await;
        change.await;
        self.searchable().await;
        self.counted().await;
        let after = self.placed().await;
        before
            .keys()
            .chain(after.keys())
            .filter(|item| before.get(*item) != after.get(*item))
            .map(|item| (item.clone(), after.get(item).cloned()))
            .collect()
    }
}

/// The moves `rows` name, as a test spells them.
pub(crate) fn moves<const N: usize>(rows: [(Item, Option<Placed>); N]) -> Moved {
    rows.into_iter().collect()
}

/// `Placement` states each row with its key, watched folder and kind, and the
/// `ListedRow` of each release and each folder that failed validation, which
/// holds what failed only for the folder; a group's header states none.
#[tokio::test]
async fn the_placement_fragment_states_each_row() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan("Box") + lib.scan_as("Box/Disc 1", "invalid")).await;
    let rows = lib.db.read_rows(crate::test_reads::EveryPlacementStatedParams {}).await.unwrap();
    let stated: BTreeMap<_, _> = rows
        .into_iter()
        .map(|row| {
            let invalid = row.placement_listed_row.map(|document| {
                let listed: serde_json::Value = serde_json::from_str(&document).unwrap();
                !listed["invalid"].is_null()
            });
            ((row.watched, row.placement_kind.as_str().to_owned(), row.key_text), invalid)
        })
        .collect();
    let item = |(watched, kind, key): Item| (watched, kind.to_owned(), key);
    assert_eq!(
        stated,
        BTreeMap::from([
            (item(lib.group("Box")), None),
            (item(lib.release("Box")), Some(false)),
            (item(lib.invalid("Box/Disc 1")), Some(true)),
        ])
    );
}
