//! The *Save as* sheet, which a track and a release save show before the system asks where.

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, WindowAction,
};
use gpui::{px, AnyElement, App, FocusHandle, IntoElement, Window};

use crate::{GpuiSavePanelFormat, GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};

/// The id and keyboard focus of one of the sheet's buttons.
pub struct SaveAsButton<'a> {
    pub id: &'static str,
    pub focus: &'a FocusHandle,
}

/// The format to save in, with *Cancel* and *Continue…*.
pub struct GpuiSaveAsSheet<'a> {
    /// The format pop-up, as [`crate::SaveFormatPicker::embed`] places it.
    pub pop_up: AnyElement,
    pub cancel: SaveAsButton<'a>,
    pub proceed: SaveAsButton<'a>,
    /// Whether another sheet or alert covers this one.
    pub covered: bool,
}

impl GpuiSaveAsSheet<'_> {
    /// `cancel` closes the sheet and `proceed` asks where to save.
    pub fn element(
        self,
        cancel: WindowAction,
        proceed: impl Fn(&mut Window, &mut App) + 'static,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        self.cancel.id,
                        text!(strings, Localizable, "Cancel").into_owned(),
                        self.cancel.focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let proceed =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        self.proceed.id,
                        text!(strings, Core, "ui.gpui.save_as.continue").into_owned(),
                        self.proceed.focus,
                    ),
                    theme,
                    ButtonAction::Default,
                    proceed,
                    cx,
                );
        GpuiSheet {
            width: px(560.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Save as").into_owned().into(),
                message: None,
            })),
            content: GpuiSavePanelFormat {
                label: text!(strings, Localizable, "Format:").into_owned().into(),
                pop_up: self.pop_up,
                theme,
            }
            .into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: vec![cancel.into_any_element(), proceed.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: self.covered,
        }
        .into_any_element()
    }
}
