//! What an import says before it runs: what the library already holds, and why the last
//! attempt failed.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeCandidateImportStatus, BridgeError, BridgeLibraryAlbumLinks, BridgeLibraryStatus,
};
use bae_gpui_bae_kit_views::{
    control::Control, FailureNotice, GpuiMenuItem, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeRow, Presentations, WindowAction,
};
use gpui::{AnyElement, App, Entity, FocusHandle, SharedString, Window};

/// What pressing *View in library* does with the album it names.
pub type ViewInLibrary = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The keyboard focus of the banners' buttons.
pub struct ImportBannersFocus {
    pub view: FocusHandle,
    pub retry: FocusHandle,
    /// *Details* of why the import failed.
    pub details: FocusHandle,
    /// *Details* of why the pane could not commit the edit.
    pub error_details: FocusHandle,
}

/// The banners above an import: what the library holds of the release, why the import failed,
/// and why the pane could not commit it, each only where it applies.
pub struct ImportConfirmationBanners {
    pub library_status: Option<BridgeLibraryStatus>,
    pub import_status: Option<BridgeCandidateImportStatus>,
    /// Why the pane could not commit the edit.
    pub error: Option<DisplayError>,
    /// The candidate's stored failure, which shows before one of the run that goes on.
    pub failure: Option<BridgeError>,
    /// Whether the person can edit, without which the failed import can't be tried again.
    pub can_edit: bool,
    pub retry: WindowAction,
    pub view_in_library: ViewInLibrary,
    pub theme: GpuiTheme,
}

impl ImportConfirmationBanners {
    /// The banners, top first, whose menu of albums and details open in `stack`.
    pub fn elements(
        &self,
        focus: &ImportBannersFocus,
        stack: &Entity<Presentations>,
        strings: &Entity<Strings>,
        cx: &App,
    ) -> Vec<AnyElement> {
        let words = strings.read(cx);
        let library = match &self.library_status {
            Some(BridgeLibraryStatus::ReleaseHeld { albums }) => Some((
                text!(words, Localizable, "This release is already in your library"),
                StatusTone::Warning,
                albums,
            )),
            Some(BridgeLibraryStatus::AlbumHeld { albums }) => Some((
                text!(words, Localizable, "Another release of this album is in your library"),
                StatusTone::Info,
                albums,
            )),
            Some(BridgeLibraryStatus::NotHeld) | None => None,
        };
        let library = library.map(|(title, tone, albums)| {
            let title = title.into_owned().into();
            let heading = NoticeHeading::Titled { title, advice: None, listed: Vec::new() };
            let look = NoticeLook::Filled(NoticeRow::default());
            let mut notice = GpuiNotice::new("import-in-library", heading, tone, look);
            notice.action = Some(self.view_action(albums, &focus.view, stack, words));
            notice.element(self.theme, words, cx)
        });
        let failure = self.failure_notice(focus, stack, strings, cx);
        let error = self.error.as_ref().map(|error| {
            let notice = FailureNotice {
                id: "import-pane-error",
                title: None,
                error,
                look: NoticeLook::Filled(NoticeRow::default()),
                retry: None,
                details_focus: focus.error_details.clone(),
            };
            notice.element(stack.downgrade(), strings, self.theme, cx)
        });
        [library, failure, error].into_iter().flatten().collect()
    }

    /// *View in library*: the one album's page, or a menu of the albums' titles.
    fn view_action(
        &self,
        albums: &BridgeLibraryAlbumLinks,
        focus: &FocusHandle,
        stack: &Entity<Presentations>,
        strings: &Strings,
    ) -> NoticeAction {
        let label = text!(strings, Localizable, "View in library").into_owned();
        let control = Control::new("import-view-in-library", label, focus);
        let view = |album_id: String| -> WindowAction {
            let view = self.view_in_library.clone();
            Rc::new(move |window, cx| view(&album_id, window, cx))
        };
        match albums {
            BridgeLibraryAlbumLinks::One { album } => {
                let view = view(album.album_id.clone());
                NoticeAction::new(control, move |window, cx| view(window, cx))
            }
            BridgeLibraryAlbumLinks::Several { albums } => {
                let choices = albums
                    .iter()
                    .map(|album| {
                        let view = view(album.album_id.clone());
                        let title = album.album_title.clone();
                        GpuiMenuItem::new(title, move |window, cx| view(window, cx))
                    })
                    .collect();
                NoticeAction::choices(control, choices, stack)
            }
        }
    }

    /// Why the import failed: the stored failure with its *Retry*, else the running import's.
    /// A failure core words no line for, such as a cancellation, shows nothing.
    fn failure_notice(
        &self,
        focus: &ImportBannersFocus,
        stack: &Entity<Presentations>,
        strings: &Entity<Strings>,
        cx: &App,
    ) -> Option<AnyElement> {
        let words = strings.read(cx);
        let (error, stored) = match (&self.failure, &self.import_status) {
            (Some(failure), _) => (failure, true),
            (None, Some(BridgeCandidateImportStatus::Error { error })) => (error, false),
            (None, _) => return None,
        };
        let error: DisplayError = error.display_error(words)?;
        let mut notice = self.danger("import-failure", error.line.clone().into());
        if stored {
            let retry = self.retry.clone();
            let press = move |window: &mut Window, cx: &mut App| retry(window, cx);
            let action = NoticeAction::retry(&error, "import-retry", &focus.retry, words, press);
            notice.action = action.map(|action| action.enabled(self.can_edit));
        }
        let (stack, strings) = (stack.downgrade(), strings.clone());
        notice.details = NoticeDetails::alert(stack, strings, focus.details.clone(), &error);
        Some(notice.element(self.theme, words, cx))
    }

    fn danger(&self, id: &'static str, line: SharedString) -> GpuiNotice {
        let look = NoticeLook::Filled(NoticeRow::default());
        GpuiNotice::new(id, NoticeHeading::Line(line), StatusTone::Danger, look)
    }
}
