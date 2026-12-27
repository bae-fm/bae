//! The lines of the menu that binds one FILE line of a CUE sheet to an audio file.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::SheetRefusalWords, strings::Strings, text, BridgeSheetBindingOption,
    BridgeSheetLine,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{App, Window};

/// Binds one FILE line, by its text, to an audio file's id, or to none.
pub(crate) type BindLine = Rc<dyn Fn(String, Option<String>, &mut Window, &mut App)>;

/// The menu of one FILE line: each audio file core offers or refuses for it, in core's order,
/// then binding none.
pub(crate) fn line_choices(
    sheet_line: &BridgeSheetLine,
    options: &[BridgeSheetBindingOption],
    bind: &BindLine,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let line = sheet_line.file_reference.clone();
    let mut entries: Vec<MenuEntry> = options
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
                let bound = sheet_line.bound.as_ref();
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
    entries.push(MenuEntry::Item(item.checked(sheet_line.bound.is_none())));
    entries
}
