//! Where an import goes, as one pop-up of two choices: this computer, or the cloud or the computer
//! that keeps the library.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::StorageWords, strings::Strings, text, theme::GpuiTheme, BridgeImportDestination,
    LibraryHome,
};
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, GpuiPopUpButton, PopUpChoose, PopUpEntry, PopUpOption,
    Presentations,
};
use gpui::{ElementId, Entity, FocusHandle};

/// The one stored choice of where an import goes, shown wherever Import is and in the Import
/// settings. A caller leaves it out of a library that does not sync, and of one that this computer
/// keeps.
pub struct GpuiImportDestination {
    /// Made by [`GpuiImportDestination::control`]. A disabled one dims the button and opens no
    /// menu.
    pub control: Control,
    /// Where the library is kept.
    pub home: LibraryHome,
    pub destination: BridgeImportDestination,
    pub stack: Entity<Presentations>,
    /// Sends the destination the person picks.
    pub select: PopUpChoose<BridgeImportDestination>,
}

impl GpuiImportDestination {
    /// The pop-up's control, named *Import to*.
    pub fn control(id: impl Into<ElementId>, focus: &FocusHandle, strings: &Strings) -> Control {
        Control::new(id, text!(strings, Localizable, "Import to"), focus)
    }

    /// Where the import goes, as the pop-up shows it.
    pub fn value(&self, strings: &Strings) -> Cow<'static, str> {
        words(self.destination, &self.home, strings)
    }

    pub fn element(self, theme: GpuiTheme, strings: &Strings) -> GpuiPopUpButton {
        let destination = self.destination;
        let value = self.value(strings);
        let choices = [BridgeImportDestination::ThisDevice, BridgeImportDestination::Cloud]
            .map(|choice| (choice, words(choice, &self.home, strings)));
        let select = self.select;
        GpuiPopUpButton {
            control: self.control,
            value: value.into(),
            entries: Rc::new(move |_| {
                let options = choices
                    .iter()
                    .map(|(value, title)| {
                        let title = title.clone().into();
                        PopUpEntry::Option(PopUpOption { value: *value, title, detail: None })
                    })
                    .collect();
                pop_up_entries(options, &destination, select.clone())
            }),
            native: false,
            width: None,
            stack: self.stack,
            theme,
        }
    }
}

fn words(
    destination: BridgeImportDestination,
    home: &LibraryHome,
    strings: &Strings,
) -> Cow<'static, str> {
    match destination {
        BridgeImportDestination::ThisDevice => StorageWords::destination(strings),
        BridgeImportDestination::Cloud => home.name(strings),
    }
}
