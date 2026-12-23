//! What the import editor's parts call back into: the changes they make to the candidate, and what
//! they open and play.

use std::rc::Rc;

use bae_gpui_bae_kit::{BridgePreviewTarget, BridgeSheetPlace};
use gpui::{App, Window};

use crate::ReleaseFieldWriter;

/// Opens a picture of the candidate, named by the file's id.
pub type OpenFile = Rc<dyn Fn(String, &mut Window, &mut App)>;

type Preview = Rc<dyn Fn(BridgePreviewTarget, &mut App)>;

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
    /// Auditions the exact source window a mapping row carries.
    pub preview: Preview,
    /// Stops whatever is auditioning.
    pub stop_preview: Rc<dyn Fn(&mut App)>,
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
}
