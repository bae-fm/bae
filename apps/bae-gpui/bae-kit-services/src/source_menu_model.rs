use bae_bridge_people::{
    BridgeLinkedSourceMenus, BridgeLinksMenu, BridgeLinksRowState, BridgePersonSource,
    BridgePersonSourceMenus, BridgeTextMenu, BridgeTextRowState,
};
use url::Url;

#[derive(Debug, PartialEq, Eq)]
pub enum SourceMenuLine<V> {
    Asking,
    Gives(V),
    Nothing,
    NeedsKey,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SourceMenuRow<V> {
    pub source: BridgePersonSource,
    pub line: SourceMenuLine<V>,
}

/// What a field's menu lists once core has answered.
#[derive(Debug, PartialEq, Eq)]
pub enum SourceMenuAnswer<V> {
    /// The person links no record, so there is no source to list.
    NoLinkedRecord,
    /// What the sources of the records the person links give the field.
    Sources(SourceMenuModel<V>),
}

impl<V> SourceMenuAnswer<V> {
    /// What the menu of the field that `field` picks from the linked sources lists.
    pub fn of<M: Clone + Into<SourceMenuModel<V>>>(
        menus: &BridgePersonSourceMenus,
        field: impl FnOnce(&BridgeLinkedSourceMenus) -> &M,
    ) -> Self {
        match menus {
            BridgePersonSourceMenus::NoLinkedRecord => Self::NoLinkedRecord,
            BridgePersonSourceMenus::Linked { menus } => Self::Sources(field(menus).clone().into()),
        }
    }
}

/// Each available row carries the complete value the editor can pick.
#[derive(Debug, PartialEq, Eq)]
pub struct SourceMenuModel<V> {
    pub rows: Vec<SourceMenuRow<V>>,
    /// Whether a busy MusicBrainz keeps the sources asking.
    pub musicbrainz_busy: bool,
    pub unreachable: Option<Vec<BridgePersonSource>>,
    /// The page the Discogs data notice at the menu's end opens, none while no row shows a
    /// value from Discogs.
    pub discogs_page: Option<Url>,
}

macro_rules! menu {
    ($menu:ty, $state:ident, $value:ty) => {
        impl From<$menu> for SourceMenuModel<$value> {
            fn from(menu: $menu) -> Self {
                Self {
                    rows: menu
                        .rows
                        .into_iter()
                        .map(|row| SourceMenuRow {
                            source: row.source,
                            line: match row.state {
                                $state::Asking => SourceMenuLine::Asking,
                                $state::Gives { value } => SourceMenuLine::Gives(value),
                                $state::Nothing => SourceMenuLine::Nothing,
                                $state::NeedsKey => SourceMenuLine::NeedsKey,
                            },
                        })
                        .collect(),
                    musicbrainz_busy: menu.musicbrainz_busy,
                    unreachable: menu.unreachable,
                    discogs_page: menu.discogs_page,
                }
            }
        }
    };
}

menu!(BridgeTextMenu, BridgeTextRowState, String);
menu!(BridgeLinksMenu, BridgeLinksRowState, Vec<String>);
