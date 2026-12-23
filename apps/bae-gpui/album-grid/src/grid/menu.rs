//! A card's menu: what it offers for the albums it stands for.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{App, Window};

use crate::AlbumOrder;

/// The albums a command of a card's menu runs on, with the order the grid
/// lists them in, which core takes their releases in.
#[derive(Clone, Debug, PartialEq)]
pub struct AlbumTargets {
    pub album_ids: Vec<String>,
    pub order: AlbumOrder,
}

/// What a person picks from a card's menu.
#[derive(Clone, Debug, PartialEq)]
pub enum AlbumCardCommand {
    Play(AlbumTargets),
    AddToQueue(AlbumTargets),
    AddNext(AlbumTargets),
    /// Ask to delete one album.
    Delete(String),
}

pub(super) type CommandHandler = Rc<dyn Fn(AlbumCardCommand, &mut Window, &mut App)>;

/// The menu of the albums `targets` stands for. Deleting is offered for one
/// album alone. `set_apart_play` draws a line after Play, as the ⋯ button's
/// menu does and the right-click menu doesn't.
pub(super) fn card_menu(
    targets: AlbumTargets,
    set_apart_play: bool,
    command: &CommandHandler,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let count = targets.album_ids.len() as i64;
    let [play, queue, next] = if count > 1 {
        [
            text!(strings, Localizable, "Play %lld albums", count),
            text!(strings, Localizable, "Add %lld albums to queue", count),
            text!(strings, Localizable, "Add %lld albums next", count),
        ]
    } else {
        [
            text!(strings, Localizable, "Play"),
            text!(strings, Localizable, "Add to queue"),
            text!(strings, Localizable, "Add next"),
        ]
    };
    let item = |title: std::borrow::Cow<'_, str>, picked: AlbumCardCommand| {
        let command = command.clone();
        MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), move |window, cx| {
            command(picked.clone(), window, cx)
        }))
    };
    let mut entries = vec![item(play, AlbumCardCommand::Play(targets.clone()))];
    if set_apart_play {
        entries.push(MenuEntry::Divider);
    }
    entries.push(item(queue, AlbumCardCommand::AddToQueue(targets.clone())));
    entries.push(item(next, AlbumCardCommand::AddNext(targets.clone())));
    if let [album] = targets.album_ids.as_slice() {
        entries.push(MenuEntry::Divider);
        let delete = text!(strings, Localizable, "Delete album…");
        entries.push(item(delete, AlbumCardCommand::Delete(album.clone())));
    }
    entries
}
