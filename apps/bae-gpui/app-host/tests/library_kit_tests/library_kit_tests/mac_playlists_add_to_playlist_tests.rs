//! The Add to playlist submenu of a track's menu.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_tracks::{GpuiPlaylistsAddToPlaylist, TrackPlaylistChoices};
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, BridgeCanCreatePlaylist, BridgeCountLabel, BridgePlaylistCard,
    BridgePlaylistCover, BridgeSharing,
};
use bae_gpui_bae_kit_services::LibraryProjectionState;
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
        show_details: Rc::new(|_, _, _| {}),
    };
    menu.entry(&english())
}

fn items(entry: Option<MenuEntry>) -> Rc<[MenuEntry]> {
    let Some(MenuEntry::Submenu(submenu)) = entry else { panic!("the entry is the submenu") };
    submenu.entries
}

/// A read that answered `value`.
fn answered<V>(value: V) -> LibraryProjectionState<V> {
    let mut read = LibraryProjectionState::default();
    read.apply(Ok(Some(value)));
    read
}

/// A read that failed before it answered.
fn failed<V>() -> LibraryProjectionState<V> {
    let mut read = LibraryProjectionState::default();
    read.apply(Err(DisplayError::new("database is locked".into())));
    read
}

fn permission(can_create: bool) -> LibraryProjectionState<BridgeCanCreatePlaylist> {
    answered(BridgeCanCreatePlaylist { can_create })
}

#[gpui::test]
fn offers_nothing_without_playlists_or_a_profile(_cx: &mut TestAppContext) {
    let added = Rc::default();
    let started = Rc::default();
    let unanswered = LibraryProjectionState::default();
    let unread = TrackPlaylistChoices::read(&unanswered, &answered(true), &permission(true));
    assert!(entry(&unread, &added, &started).is_none());
    let no_profile = TrackPlaylistChoices::read(&failed(), &answered(true), &permission(false));
    assert!(entry(&no_profile, &added, &started).is_none());
}

/// After a first read fails, which `choices` come of, the submenu says so, and
/// Details… shows the failure.
fn assert_says_a_read_failed(choices: &TrackPlaylistChoices, cx: &mut TestAppContext) {
    let shown = Rc::<RefCell<Vec<DisplayError>>>::default();
    let told = shown.clone();
    let menu = GpuiPlaylistsAddToPlaylist {
        choices,
        add: Rc::new(|_, _, _| {}),
        new_playlist: Rc::new(|_, _| {}),
        show_details: Rc::new(move |error, _, _| told.borrow_mut().push(error.clone())),
    };
    let items = items(menu.entry(&english()));
    let [MenuEntry::Note(words), MenuEntry::Item(details)] = &*items else {
        panic!("the submenu holds a note and Details…")
    };
    assert_eq!(words.as_ref(), "Could not read your library");
    assert_eq!(details.title.as_ref(), "Details…");
    cx.add_empty_window().update(|window, cx| (details.choose)(window, cx));
    assert_eq!(*shown.borrow(), [DisplayError::new("database is locked".into())]);
}

mod says_that_a_first_read_failed {
    use super::*;

    #[gpui::test]
    fn of_the_playlists(cx: &mut TestAppContext) {
        let choices = TrackPlaylistChoices::read(&failed(), &answered(true), &permission(true));
        assert_says_a_read_failed(&choices, cx);
    }

    #[gpui::test]
    fn of_whether_there_are_playlists(cx: &mut TestAppContext) {
        let choices =
            TrackPlaylistChoices::read(&answered(Vec::new()), &failed(), &permission(true));
        assert_says_a_read_failed(&choices, cx);
    }

    #[gpui::test]
    fn of_the_permission(cx: &mut TestAppContext) {
        let choices = TrackPlaylistChoices::read(&answered(Vec::new()), &answered(true), &failed());
        assert_says_a_read_failed(&choices, cx);
    }
}

#[gpui::test]
fn keeps_the_answer_after_a_later_failure(_cx: &mut TestAppContext) {
    let mut kept = answered(Vec::new());
    kept.apply(Err(DisplayError::new("database is locked".into())));
    let choices = TrackPlaylistChoices::read(&kept, &answered(true), &permission(true));
    assert_eq!(choices, TrackPlaylistChoices::Offered { targets: Vec::new(), targets_empty: true });
}

#[gpui::test]
fn lists_the_playlists_then_new(cx: &mut TestAppContext) {
    let added = Rc::<RefCell<Vec<String>>>::default();
    let started = Rc::<RefCell<usize>>::default();
    let choices = TrackPlaylistChoices::Offered {
        targets: vec![summary("Late night"), summary("Running")],
        targets_empty: false,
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
    let choices = TrackPlaylistChoices::Offered { targets: Vec::new(), targets_empty: true };
    let items = items(entry(&choices, &Rc::default(), &Rc::default()));
    assert_eq!(titles(&items), ["New playlist…"]);
}
