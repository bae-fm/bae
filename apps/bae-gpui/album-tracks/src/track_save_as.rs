//! A track's Save as…: asks core for the file's name, asks the person for the
//! format and then where to put the file, and saves the track there.

use std::{path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessClosed;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, theme::GpuiWindowTheme, BridgeError,
    BridgeSavePreset,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_components::FormatsFailed;
use bae_gpui_services::{
    file_panels::{FilePanelError, PathAnswer},
    outputs::{OutputCalls, Outputs},
    track_save::TrackSave,
};
use gpui::{App, Entity, Window};

use crate::track_save_panel::TrackSavePanel;

/// Opens the system's save dialog over the window, in a folder when there is
/// one, under a suggested name. Answers none when the library has closed.
pub type ChooseSaveFile = Rc<
    dyn Fn(
        Option<PathBuf>,
        String,
        PathAnswer,
        &mut Window,
        &mut App,
    ) -> Option<Result<(), FilePanelError>>,
>;

/// Why a Save as did not save.
#[derive(Debug)]
pub enum SaveFailure {
    /// Core's read of the name, or its write of the file.
    Core(BridgeError),
    Dialog(FilePanelError),
}

impl LocalizedFailure for SaveFailure {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        match self {
            Self::Core(error) => error.localized_line(strings),
            Self::Dialog(error) => error.localized_line(strings),
        }
    }

    fn shown_detail(&self) -> Option<String> {
        match self {
            Self::Core(error) => error.shown_detail(),
            Self::Dialog(_) => None,
        }
    }

    fn offers_retry(&self) -> bool {
        match self {
            Self::Core(error) => error.offers_retry(),
            Self::Dialog(_) => true,
        }
    }
}

/// Where a Save as's failure goes.
pub type SaveFailed = Rc<dyn Fn(SaveFailure, &mut App)>;

/// Saves a track from a window. Every track list's menu shares it.
pub struct TrackSaveAs<C: OutputCalls, E: TrackSave> {
    pub export: Arc<E>,
    pub outputs: Entity<Outputs<C>>,
    /// The format the last save used, which a sheet starts with.
    pub last_save_preset: Entity<BridgeSavePreset>,
    /// Open the settings that edit the save formats.
    pub open_formats: WindowAction,
    /// Show why the sheet's read of the formats failed, which fails no save.
    pub formats_failed: FormatsFailed,
    pub choose_file: ChooseSaveFile,
    /// The window's stack, which shows the sheet.
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

impl<C: OutputCalls, E: TrackSave> Clone for TrackSaveAs<C, E> {
    fn clone(&self) -> Self {
        Self {
            export: self.export.clone(),
            outputs: self.outputs.clone(),
            last_save_preset: self.last_save_preset.clone(),
            open_formats: self.open_formats.clone(),
            formats_failed: self.formats_failed.clone(),
            choose_file: self.choose_file.clone(),
            stack: self.stack.clone(),
            theme: self.theme.clone(),
            strings: self.strings.clone(),
        }
    }
}

impl<C: OutputCalls, E: TrackSave> TrackSaveAs<C, E> {
    /// Ask core for `track`'s name and show the sheet, which closing the screen
    /// that asked does not stop. Core renders the name from the library's one
    /// filename pattern, and `failed` takes a failure rather than a raw title
    /// standing in.
    pub fn start(
        &self,
        track: String,
        unanswered: UnansweredCount,
        failed: SaveFailed,
        window: &Window,
        cx: &App,
    ) {
        let name = self.export.clone().suggested_name(track.clone());
        let mut command = unanswered.command();
        let save = self.clone();
        window
            .spawn(cx, async move |cx| {
                let name = command.run(name).await;
                drop(command);
                // A closed window has no sheet to show.
                cx.window_handle().update_unless_closed(cx, |window, cx| match name {
                    Ok(stem) => {
                        TrackSavePanel::open(save, track, stem, unanswered, failed, window, cx)
                    }
                    Err(error) => failed(SaveFailure::Core(error), cx),
                });
            })
            .detach();
    }
}
