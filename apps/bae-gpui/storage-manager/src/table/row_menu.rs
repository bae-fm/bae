//! What a release row's menu offers.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StorageActionWords, strings::Strings, text, BridgeReleaseStorageAction,
    LibraryHome,
};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor, Sync};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, WindowAction};
use bae_gpui_services::outputs::OutputCalls;
use gpui::{App, Window};

use crate::{StorageActionRunner, StorageActionTargets};

/// The actions on releases' files that the menu starts, as `StorageActionRunner` runs them.
pub trait RowActions {
    fn run(
        &self,
        action: BridgeReleaseStorageAction,
        targets: StorageActionTargets,
        window: &mut Window,
        cx: &mut App,
    );
    fn export(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App);
    fn save_as(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App);
    fn cancel_transitions(&self, release_ids: Vec<String>, window: &Window, cx: &mut App);
}

impl<E, S, D, C> RowActions for StorageActionRunner<E, S, D, C>
where
    E: ReleaseEditor,
    S: Sync,
    D: Downloads,
    C: OutputCalls,
{
    fn run(
        &self,
        action: BridgeReleaseStorageAction,
        targets: StorageActionTargets,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.run(action, targets, window, cx);
    }

    fn export(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App) {
        self.export(targets, window, cx);
    }

    fn save_as(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App) {
        self.save_as(targets, window, cx);
    }

    fn cancel_transitions(&self, release_ids: Vec<String>, window: &Window, cx: &mut App) {
        self.cancel_transitions(release_ids, window, cx);
    }
}

/// The releases a menu acts on.
#[derive(Clone)]
pub(super) struct MenuReleases {
    pub release_ids: Vec<String>,
    /// The storage actions that every one of them allows.
    pub actions: Vec<BridgeReleaseStorageAction>,
    /// Whether one of them is on the move or has a failed move, which leaves Cancel alone.
    pub cancel_only: bool,
    /// What the menu names to the actions it runs.
    targets: StorageActionTargets,
}

impl MenuReleases {
    pub(super) fn new(
        release_ids: Vec<String>,
        actions: Vec<BridgeReleaseStorageAction>,
        cancel_only: bool,
        targets: StorageActionTargets,
    ) -> Self {
        Self { release_ids, actions, cancel_only, targets }
    }
}

/// What a row's menu offers under Inspect.
#[derive(Clone)]
pub(super) enum MenuOffer {
    /// Core has not answered about the selection yet.
    Reading,
    /// The list holds none of the selected releases.
    Nothing,
    Releases(MenuReleases),
}

pub(super) fn row_menu_lines(
    inspect: WindowAction,
    offer: MenuOffer,
    actions: Rc<dyn RowActions>,
    home: &LibraryHome,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let inspect = MenuEntry::Item(GpuiMenuItem::new(
        text!(strings, Localizable, "Inspect").into_owned(),
        move |window, cx| inspect(window, cx),
    ));
    let releases = match offer {
        MenuOffer::Nothing => return vec![inspect],
        MenuOffer::Reading => return vec![inspect, MenuEntry::Divider, MenuEntry::Waiting],
        MenuOffer::Releases(releases) => releases,
    };
    let mut lines = vec![inspect, MenuEntry::Divider];
    let MenuReleases { release_ids, actions: allowed, cancel_only, targets } = releases;
    if cancel_only {
        lines.push(MenuEntry::Item(GpuiMenuItem::new(
            text!(strings, Localizable, "Cancel").into_owned(),
            move |window, cx| actions.cancel_transitions(release_ids.clone(), window, cx),
        )));
        return lines;
    }
    for action in allowed {
        let (actions, targets) = (actions.clone(), targets.clone());
        lines.push(MenuEntry::Item(GpuiMenuItem::new(
            action.label(home, strings).into_owned(),
            move |window, cx| actions.run(action, targets.clone(), window, cx),
        )));
    }
    let (export, export_targets) = (actions.clone(), targets.clone());
    lines.push(MenuEntry::Item(GpuiMenuItem::new(
        text!(strings, Localizable, "Export…").into_owned(),
        move |window, cx| export.export(export_targets.clone(), window, cx),
    )));
    lines.push(MenuEntry::Item(GpuiMenuItem::new(
        text!(strings, Localizable, "Save as…").into_owned(),
        move |window, cx| actions.save_as(targets.clone(), window, cx),
    )));
    lines
}
