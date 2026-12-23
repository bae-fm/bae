//! Where an import goes, as one pop-up of two choices: this computer or the cloud.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StorageWords, strings::Strings, text, theme::GpuiTheme, BridgeImportDestination,
};
use bae_gpui_bae_kit_views::{
    control::Control, pop_up_entries, GpuiPopUpButton, PopUpChoose, PopUpEntry, PopUpOption,
    Presentations,
};
use gpui::{ElementId, Entity, FocusHandle};

/// The one stored choice of where an import goes, shown wherever Import is and in the Import
/// settings. A caller whose library has no cloud storage leaves it out.
pub struct GpuiImportDestination {
    /// Made by [`GpuiImportDestination::control`]. A disabled one dims the button and opens no
    /// menu.
    pub control: Control,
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

    pub fn element(self, theme: GpuiTheme, strings: &Strings) -> GpuiPopUpButton {
        let this_computer = StorageWords::destination(strings);
        let cloud = text!(strings, Localizable, "Cloud");
        let destination = self.destination;
        let value = match destination {
            BridgeImportDestination::ThisDevice => this_computer.clone(),
            BridgeImportDestination::Cloud => cloud.clone(),
        };
        let choices = [
            (BridgeImportDestination::ThisDevice, this_computer),
            (BridgeImportDestination::Cloud, cloud),
        ];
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
