//! The menus that bind a CUE sheet's FILE lines to audio files: one line's choices, or a submenu
//! per line.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::SheetRefusalWords, strings::Strings, text, BridgeSheetReferenceOptions,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuSubmenu};
use gpui::{App, Window};

/// Binds one FILE line, by its text, to an audio file's id, or to none.
pub(crate) type BindLine = Rc<dyn Fn(String, Option<String>, &mut Window, &mut App)>;

/// The menu of several FILE lines: a submenu per line, in the sheet's order.
pub(crate) fn line_submenus(
    references: &[BridgeSheetReferenceOptions],
    bind: &BindLine,
    strings: &Strings,
) -> Vec<MenuEntry> {
    references
        .iter()
        .map(|reference| {
            MenuEntry::Submenu(MenuSubmenu {
                id: reference.file_reference.clone().into(),
                title: line_title(reference, strings).into(),
                entries: line_choices(reference, bind, strings).into(),
                accessory: None,
            })
        })
        .collect()
}

/// A line as its submenu names it: what the sheet asked for, and the audio it plays; a line that
/// plays none is named alone.
fn line_title(reference: &BridgeSheetReferenceOptions, strings: &Strings) -> String {
    match &reference.bound {
        Some(bound) => {
            text!(strings, Localizable, "%@ → %@", &reference.file_reference, &bound.name)
                .into_owned()
        }
        None => reference.file_reference.clone(),
    }
}

/// The menu of one FILE line: each audio file core offers or refuses for it, in core's order,
/// then binding none.
pub(crate) fn line_choices(
    reference: &BridgeSheetReferenceOptions,
    bind: &BindLine,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let line = reference.file_reference.clone();
    let mut entries: Vec<MenuEntry> = reference
        .options
        .iter()
        .map(|option| match option.offer.refusal_line(strings) {
            // A file core refuses is listed dimmed with core's reason, so the menu explains
            // itself.
            Some(reason) => {
                let title = text!(strings, Localizable, "%@: %@", &option.name, &reason);
                MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), |_, _| {}).enabled(false))
            }
            None => {
                let (bind, line, file) = (bind.clone(), line.clone(), option.file_id.clone());
                let item = GpuiMenuItem::new(option.name.clone(), move |window, cx| {
                    bind(line.clone(), Some(file.clone()), window, cx)
                });
                let bound = reference.bound.as_ref();
                MenuEntry::Item(
                    item.checked(bound.is_some_and(|bound| bound.file_id == option.file_id)),
                )
            }
        })
        .collect();
    let bind = bind.clone();
    let nothing = text!(strings, Core, "ui.import.sheet.describes_nothing").into_owned();
    let item = GpuiMenuItem::new(nothing, move |window, cx| bind(line.clone(), None, window, cx));
    if !entries.is_empty() {
        entries.push(MenuEntry::Divider);
    }
    entries.push(MenuEntry::Item(item.checked(reference.bound.is_none())));
    entries
}
