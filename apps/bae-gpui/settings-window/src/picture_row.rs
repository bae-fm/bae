//! The Picture row of You: this person's picture, or their initials while they have none, with
//! *Choose…*, which opens the image picker, and *Remove*, shown while they have a picture. The
//! row keeps drawing the current picture until the write returns.

use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiRow,
    WindowAction,
};
use bae_gpui_services::file_panels::{FilePanelError, FilePanelResult};
use gpui::{AnyElement, App, FocusHandle, Window};

use crate::page_change::{save_failed, PageChange, ShowsChanges};

/// Takes the bytes of the picture the person picked.
pub type PictureAnswer = Box<dyn FnOnce(FilePanelResult<Vec<u8>>, &mut Window, &mut App)>;

/// Opens the image picker, which reads the picked file off the UI thread and hands its bytes to
/// the answer. `None` once no library is open.
pub type ChoosePicture = Rc<dyn Fn(PictureAnswer, &mut App) -> Option<Result<(), FilePanelError>>>;

pub(crate) struct PictureRow<'a> {
    pub(crate) picture: AnyElement,
    pub(crate) has_picture: bool,
    pub(crate) enabled: bool,
    pub(crate) choose: WindowAction,
    pub(crate) remove: WindowAction,
    pub(crate) choose_focus: &'a FocusHandle,
    pub(crate) remove_focus: &'a FocusHandle,
}

impl PictureRow<'_> {
    pub(crate) fn row(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> GpuiRow {
        let mut row = GpuiRow::new(text!(strings, Localizable, "Picture").into_owned());
        row.lead = Some(self.picture);
        if self.has_picture {
            let label = text!(strings, Localizable, "Remove").into_owned();
            let remove = self.remove;
            let button = GpuiButton::new(
                ButtonKind::Borderless,
                ButtonSize::Regular,
                ButtonTone::Destructive,
            );
            row.controls.push(button.element(
                Control::new("you-picture-remove", label, self.remove_focus).enabled(self.enabled),
                theme,
                ButtonAction::Press,
                move |window, cx| remove(window, cx),
                cx,
            ));
        }
        let label = text!(strings, Localizable, "Choose…").into_owned();
        let choose = self.choose;
        row.controls.push(
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("you-picture-choose", label, self.choose_focus)
                        .enabled(self.enabled),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| choose(window, cx),
                    cx,
                ),
        );
        row
    }
}

/// Sends `bytes` as this person's picture, or clears it with none.
pub(crate) fn set_picture<P: ShowsChanges, H: LibrarySessionHandle + LibraryCalls>(
    change: &PageChange<P>,
    library: &Library<H>,
    bytes: Option<Vec<u8>>,
    cx: &mut App,
) {
    change.run("Set the picture", save_failed, library.set_avatar(bytes), |(), _| (), cx);
}

/// Asks for a picture and sends it as this person's, also once the page has closed.
pub(crate) fn choose_picture<P: ShowsChanges, H: LibrarySessionHandle + LibraryCalls>(
    choose: &ChoosePicture,
    change: PageChange<P>,
    library: Rc<Library<H>>,
    cx: &mut App,
) {
    let picked = change.clone();
    let answer: PictureAnswer = Box::new(move |answer, _, cx| match answer {
        Ok(Some(bytes)) => set_picture(&picked, &library, Some(bytes), cx),
        Ok(None) => {}
        Err(error) => pick_failed(&picked, &error, cx),
    });
    // With no library open there is no picture to choose.
    if let Some(Err(error)) = choose(answer, cx) {
        pick_failed(&change, &error, cx);
    }
}

fn pick_failed<P: ShowsChanges>(change: &PageChange<P>, error: &FilePanelError, cx: &mut App) {
    let line = error.message(change.strings.read(cx)).into_owned();
    change.failed(DisplayError::new(line), save_failed, cx);
}
