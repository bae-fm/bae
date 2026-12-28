//! The candidate list's menu: sort order, Found's filter, the watched folders, and folding or
//! opening every group.

use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use bae_gpui_bae_kit::{
    bridge_words::{network_folder_line, LocalizedFailure, UnwatchedReasonWords},
    strings::Strings,
    text, BridgeFolderScanStatus, BridgeFolderScans, BridgeImportListOrder, BridgePendingFilter,
    BridgePendingFilterEntry, BridgeWatchedFolderScanStatus,
};
use bae_gpui_bae_kit_views::{
    GpuiMenuItem, MenuAccessory, MenuEntry, MenuProgressMark, MenuSubmenu,
};
use gpui::{App, SharedString, Window};

use crate::bridge_pending_filter_label::label_with_count;

/// What the menu shows.
#[derive(Clone, PartialEq)]
pub struct CandidateListMenuState {
    /// Roots with a refresh in flight, whose Refresh line is off.
    pub refreshing_folders: BTreeSet<Vec<u8>>,
    /// Whether the queue has folder groups; without any, Expand all and Collapse all are off.
    pub has_groups: bool,
    pub sort_order: BridgeImportListOrder,
    /// The entry Found's rows are narrowed to.
    pub pending_filter: BridgePendingFilter,
    /// Every entry of Found's filter, in core's order, with how many rows each holds, once core
    /// has sent them.
    pub pending_filter_entries: Option<Vec<BridgePendingFilterEntry>>,
    /// Whether the tab the list shows is Found, the one tab the filter applies to.
    pub pending_filter_applies: bool,
}

type Act<Value> = Box<dyn Fn(Value, &mut Window, &mut App)>;

/// What choosing each of the menu's lines does.
pub struct CandidateListMenuActions {
    pub on_set_sort_order: Act<BridgeImportListOrder>,
    pub on_set_pending_filter: Act<BridgePendingFilter>,
    pub on_add_folder: Act<()>,
    /// Fold every folder group open (`true`) or shut (`false`).
    pub on_set_all_groups_expanded: Act<bool>,
    pub on_refresh_folder: Act<BridgeWatchedFolderScanStatus>,
    /// Show the folder at the path in the file manager.
    pub on_reveal_folder: Act<Vec<u8>>,
    /// Stop watching the folder at the path.
    pub on_remove_folder: Act<Vec<u8>>,
}

/// The menu's lines as the state stands, over the watched folders' scans once core has sent them,
/// with the ring of each that scans in `marks`.
pub(crate) fn entries(
    state: &CandidateListMenuState,
    scans: Option<&BridgeFolderScans>,
    marks: &BTreeMap<Vec<u8>, MenuProgressMark>,
    actions: &Rc<CandidateListMenuActions>,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let mut lines = vec![heading(text!(strings, Localizable, "Sort").into_owned())];
    let orders = [
        (text!(strings, Localizable, "Newest first"), BridgeImportListOrder::NewestFirst),
        (text!(strings, Localizable, "Oldest first"), BridgeImportListOrder::OldestFirst),
        (text!(strings, Localizable, "Folder name (A–Z)"), BridgeImportListOrder::PathAscending),
        (text!(strings, Localizable, "Folder name (Z–A)"), BridgeImportListOrder::PathDescending),
    ];
    for (title, order) in orders {
        let actions = actions.clone();
        let item = GpuiMenuItem::new(title.into_owned(), move |window, cx| {
            (actions.on_set_sort_order)(order, window, cx)
        });
        lines.push(MenuEntry::Item(item.checked(order == state.sort_order)));
    }
    lines.push(MenuEntry::Divider);
    lines.push(heading(text!(strings, Localizable, "Filter").into_owned()));
    match &state.pending_filter_entries {
        Some(entries) => {
            lines.extend(entries.iter().map(|entry| filter_line(entry, state, actions, strings)))
        }
        None => lines.push(MenuEntry::reading(strings)),
    }
    lines.push(MenuEntry::Divider);
    lines.push(heading(text!(strings, Localizable, "Folders").into_owned()));
    let add = actions.clone();
    lines.push(MenuEntry::Item(GpuiMenuItem::new(
        text!(strings, Localizable, "Add a folder…").into_owned(),
        move |window, cx| (add.on_add_folder)((), window, cx),
    )));
    match scans {
        Some(scans) => {
            let folders = scans.statuses.iter();
            lines.extend(folders.map(|folder| folder_line(folder, state, marks, actions, strings)))
        }
        None => lines.push(MenuEntry::reading(strings)),
    }
    lines.push(MenuEntry::Divider);
    lines.push(heading(text!(strings, Localizable, "Groups").into_owned()));
    for (title, expanded) in [
        (text!(strings, Localizable, "Expand all"), true),
        (text!(strings, Localizable, "Collapse all"), false),
    ] {
        let actions = actions.clone();
        let item = GpuiMenuItem::new(title.into_owned(), move |window, cx| {
            (actions.on_set_all_groups_expanded)(expanded, window, cx)
        });
        lines.push(MenuEntry::Item(item.enabled(state.has_groups)));
    }
    lines
}

fn heading(title: String) -> MenuEntry {
    MenuEntry::Heading(title.into())
}

/// One entry of Found's filter, checked when it is the chosen one: an entry holding no row cannot
/// be chosen, one already chosen stays checked, none can be chosen off Found, and choosing the
/// chosen entry again changes nothing.
fn filter_line(
    entry: &BridgePendingFilterEntry,
    state: &CandidateListMenuState,
    actions: &Rc<CandidateListMenuActions>,
    strings: &Strings,
) -> MenuEntry {
    let filter = entry.filter;
    let chosen = filter == state.pending_filter;
    let actions = actions.clone();
    let item =
        GpuiMenuItem::new(label_with_count(filter, entry.count, strings), move |window, cx| {
            if !chosen {
                (actions.on_set_pending_filter)(filter, window, cx)
            }
        });
    // The title counts the entry's rows, so it changes while the menu is open.
    let item = item.id(format!("filter-{filter:?}"));
    MenuEntry::Item(item.checked(chosen).enabled(state.pending_filter_applies && entry.selectable))
}

/// One watched root's line: its scan state is the glyph, and a failed scan's line and causes or
/// the words on a folder that is not watched show under a resting pointer.
fn folder_line(
    folder: &BridgeWatchedFolderScanStatus,
    state: &CandidateListMenuState,
    marks: &BTreeMap<Vec<u8>, MenuProgressMark>,
    actions: &Rc<CandidateListMenuActions>,
    strings: &Strings,
) -> MenuEntry {
    let network = |on_network_volume: bool| -> Option<SharedString> {
        on_network_volume.then(|| network_folder_line(strings).into())
    };
    let problem = |mut lines: Vec<String>, on_network_volume: bool| {
        lines.extend(on_network_volume.then(|| network_folder_line(strings)));
        Some(MenuAccessory::Problem(Some(lines.join("\n").into())))
    };
    let accessory = match &folder.status {
        BridgeFolderScanStatus::Scanning { on_network_volume } => Some(MenuAccessory::Scanning {
            words: text!(strings, Core, "ui.import.scan.activity").into_owned().into(),
            help: network(*on_network_volume),
            mark: marks.get(&folder.folder.path).expect("a scanning folder has its ring").clone(),
        }),
        BridgeFolderScanStatus::Failed { error, on_network_volume } => {
            let lines = error
                .display_error(strings)
                .into_iter()
                .flat_map(|failure| [Some(failure.line), failure.detail])
                .flatten()
                .collect();
            problem(lines, *on_network_volume)
        }
        BridgeFolderScanStatus::NotWatched { reason, on_network_volume } => {
            problem(vec![reason.words(&folder.folder.name, strings)], *on_network_volume)
        }
        BridgeFolderScanStatus::Complete { on_network_volume } => {
            network(*on_network_volume).map(|line| MenuAccessory::Network(Some(line)))
        }
        BridgeFolderScanStatus::NotScanned => None,
    };

    let refreshing = state.refreshing_folders.contains(&folder.folder.path);
    let refresh_words = if refreshing {
        text!(strings, Localizable, "Refreshing…")
    } else {
        text!(strings, Localizable, "Refresh")
    };
    let (refresh, scanned) = (actions.clone(), folder.clone());
    let refresh = GpuiMenuItem::new(refresh_words.into_owned(), move |window, cx| {
        (refresh.on_refresh_folder)(scanned.clone(), window, cx)
    })
    .enabled(!refreshing);
    let (reveal, path) = (actions.clone(), folder.folder.path.clone());
    let reveal = GpuiMenuItem::new(
        text!(strings, Core, "ui.gpui.import.show_in_file_manager").into_owned(),
        move |window, cx| (reveal.on_reveal_folder)(path.clone(), window, cx),
    );
    let (remove, path) = (actions.clone(), folder.folder.path.clone());
    let remove = GpuiMenuItem::new(
        text!(strings, Localizable, "Remove folder").into_owned(),
        move |window, cx| (remove.on_remove_folder)(path.clone(), window, cx),
    );
    MenuEntry::Submenu(MenuSubmenu {
        id: folder.folder.path_text.clone().into(),
        title: folder.folder.name.clone().into(),
        entries: Rc::from([
            MenuEntry::Item(refresh),
            MenuEntry::Item(reveal),
            MenuEntry::Divider,
            MenuEntry::Item(remove),
        ]),
        accessory,
        opened: None,
    })
}
