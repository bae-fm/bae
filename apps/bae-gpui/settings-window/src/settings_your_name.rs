//! Renaming this computer's person, whose name everyone in the library sees.

use std::rc::Rc;

use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle, Sync};
use gpui::{App, Window};

use crate::{
    name_sheet::{open_name_sheet, NameSheetKind, NameSheetWords},
    settings_pane_parts::SettingsPaneParts,
};

const YOUR_NAME: NameSheetKind = NameSheetKind {
    field_id: "your-name-field",
    cancel_id: "your-name-cancel",
    save_id: "your-name-save",
    failed_id: "your-name-failed",
    operation: "Rename yourself",
    words: |strings, current| NameSheetWords {
        title: current.to_owned().into(),
        field: text!(strings, Localizable, "Name").into_owned().into(),
        save: text!(strings, Localizable, "Save").into_owned().into(),
        failure: Some((
            text!(strings, Localizable, "Save failed").into_owned().into(),
            text!(strings, Localizable, "Try saving again.").into_owned().into(),
        )),
    },
};

/// The sheet of *Change…*. A failure stays in the sheet with the name as typed.
pub(crate) struct GpuiSettingsYourName;

impl GpuiSettingsYourName {
    pub(crate) fn open<H: LibrarySessionHandle + LibraryCalls>(
        name: String,
        library: &Rc<Library<H>>,
        parts: SettingsPaneParts,
        window: &mut Window,
        cx: &mut App,
    ) {
        let sync = library.sync();
        let write = move |name| sync.clone().rename_profile(name);
        open_name_sheet(YOUR_NAME, name, write, parts, window, cx);
    }
}
