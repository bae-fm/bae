//! The Add to playlist submenu of a track's menu.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_tracks::{GpuiPlaylistsAddToPlaylist, TrackPlaylistChoices};
use bae_gpui_bae_kit::{BridgeCountLabel, BridgePlaylistCard, BridgePlaylistCover, BridgeSharing};
use bae_gpui_bae_kit_views::MenuEntry;
use gpui::TestAppContext;

use crate::test_strings::english;

fn summary(name: &str) -> BridgePlaylistCard {
    BridgePlaylistCard {
        id: format!("id-{name}"),
        name: name.into(),
        sharing: BridgeSharing::Private,
        track_count: BridgeCountLabel { key: "core.library.track_count".into(), count: 1 },
        cover: BridgePlaylistCover::Single { cover: None },
    }
}

fn titles(entries: &[MenuEntry]) -> Vec<String> {
    entries.iter().map(|entry| entry.title().map_or("-".into(), ToString::to_string)).collect()
}

fn entry(
    choices: &TrackPlaylistChoices,
    added: &Rc<RefCell<Vec<String>>>,
    started: &Rc<RefCell<usize>>,
) -> Option<MenuEntry> {
    let added = added.clone();
    let started = started.clone();
    let menu = GpuiPlaylistsAddToPlaylist {
        choices,
        add: Rc::new(move |playlist, _, _| added.borrow_mut().push(playlist.to_owned())),
        new_playlist: Rc::new(move |_, _| *started.borrow_mut() += 1),
    };
    menu.entry(&english())
}

fn items(entry: Option<MenuEntry>) -> Rc<[MenuEntry]> {
    let Some(MenuEntry::Submenu(submenu)) = entry else { panic!("the entry is the submenu") };
    submenu.entries
}

#[gpui::test]
fn offers_nothing_without_playlists_or_a_profile(_cx: &mut TestAppContext) {
    let added = Rc::default();
    let started = Rc::default();
    let unread = TrackPlaylistChoices { targets: None, targets_empty: None, can_create: true };
    assert!(entry(&unread, &added, &started).is_none());
    let no_profile = TrackPlaylistChoices {
        targets: Some(Vec::new()),
        targets_empty: Some(true),
        can_create: false,
    };
    assert!(entry(&no_profile, &added, &started).is_none());
}

#[gpui::test]
fn lists_the_playlists_then_new(cx: &mut TestAppContext) {
    let added = Rc::<RefCell<Vec<String>>>::default();
    let started = Rc::<RefCell<usize>>::default();
    let choices = TrackPlaylistChoices {
        targets: Some(vec![summary("Late night"), summary("Running")]),
        targets_empty: Some(false),
        can_create: true,
    };
    let items = items(entry(&choices, &added, &started));
    assert_eq!(titles(&items), ["Late night", "Running", "-", "New playlist…"]);
    let cx = cx.add_empty_window();
    for line in [&items[1], &items[3]] {
        let MenuEntry::Item(item) = line else { panic!("a line that is chosen") };
        cx.update(|window, cx| (item.choose)(window, cx));
    }
    assert_eq!(*added.borrow(), ["id-Running"]);
    assert_eq!(*started.borrow(), 1);
}

#[gpui::test]
fn offers_new_alone(_cx: &mut TestAppContext) {
    let choices = TrackPlaylistChoices {
        targets: Some(Vec::new()),
        targets_empty: Some(true),
        can_create: true,
    };
    let items = items(entry(&choices, &Rc::default(), &Rc::default()));
    assert_eq!(titles(&items), ["New playlist…"]);
}
