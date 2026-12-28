//! What the import editor's parts call back into: the changes they make to the candidate, and what
//! they open and play.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeSheetLineOptions, BridgeSheetPlace,
};
use bae_gpui_bae_kit_views::PresentationId;
use bae_gpui_services::app_error_alert::ShowWordedError;
use gpui::{App, Window};

use crate::{AuditionActions, ReleaseFieldWriter};

/// Opens a picture of the candidate, named by the file's id.
pub type OpenFile = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// Opens a document: its name, then its file id.
pub(crate) type OpenDocument = Rc<dyn Fn(String, String, &mut Window, &mut App)>;

type PlaceSheet = Rc<dyn Fn(String, BridgeSheetPlace, &mut Window, &mut App)>;

/// Binds a sheet's line: the sheet's file id, the line's text, then the audio file's id.
type BindSheet = Rc<dyn Fn(String, String, Option<String>, &mut Window, &mut App)>;

/// What the import editor's parts call back into, for one candidate.
pub struct ImportMappingActions {
    /// Sends each change that a field, a picker or a row makes to the candidate.
    pub writer: ReleaseFieldWriter,
    pub sheet_caption: SheetCaptionActions,
    /// Opens the folder's images in the lightbox at the image the person clicked.
    pub open_images: OpenFile,
    /// Plays a mapping row's source on the second player, and stops it.
    pub audition: AuditionActions,
}

/// What a pane that sends no change opens and plays of one candidate.
pub(crate) struct ReadingActions {
    /// Opens a document in the viewer.
    pub open_document: OpenDocument,
    /// Opens the folder's images in the lightbox at the image the person clicked.
    pub open_images: OpenFile,
    /// Plays a row's source on the second player, and stops it.
    pub audition: AuditionActions,
}

/// What a track sheet caption's controls do.
#[derive(Clone)]
pub struct SheetCaptionActions {
    /// Opens a document in the viewer.
    pub open: OpenDocument,
    /// Puts the sheet, by its file id, on a side or disc, or ignores it.
    pub place: PlaceSheet,
    /// Binds one of the sheet's `FILE` lines to an audio file, or to none.
    pub bind: BindSheet,
    /// Where the menu of a `FILE` line gets the audio files that the line can play from.
    pub choices: SheetLineSource,
}

/// Where the menu of a `FILE` line gets the audio files that the line can play from.
#[derive(Clone)]
pub enum SheetLineSource {
    /// An import candidate's lines, whose choices the menu reads.
    Read(SheetLineChoicesRead),
    /// A library release's, each of which lists its own. The reporter takes the bug of one that
    /// does not.
    Listed(BugReports),
}

/// Takes an answer to the read of what a `FILE` line can play from, with the line's text.
pub type TakeSheetLineAnswer =
    Rc<dyn Fn(String, Result<Option<BridgeSheetLineOptions>, BridgeError>, &mut App)>;

/// Reads what a sheet's `FILE` line can play from: for the open menu that lists the choices, the
/// sheet's file id, then the line's text. What takes the answers gets each one until that menu
/// closes.
pub type ReadSheetLine = Rc<
    dyn Fn(
        PresentationId,
        String,
        String,
        TakeSheetLineAnswer,
        &mut App,
    ) -> Result<(), BridgeError>,
>;

/// How a menu reads the choices of the `FILE` lines of one import candidate.
#[derive(Clone)]
pub struct SheetLineChoicesRead {
    pub read: ReadSheetLine,
    /// Shows why a read failed.
    pub show_details: ShowWordedError,
}
