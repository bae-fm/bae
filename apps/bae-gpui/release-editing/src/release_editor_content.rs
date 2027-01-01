//! What a release editor shows, and what its controls do, as its host gives them.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, BridgeArtistField, BridgeCandidateImportStatus,
    BridgeCatalogApplyStep, BridgeCoverImageSource, BridgeDraftAlbum, BridgeFolderCheck,
    BridgeImportDestination, BridgeLeftOutAudio, BridgeMappingFileRow, BridgePressingOffers,
    BridgeRawReleaseEdit, BridgeReleaseRecord, BridgeSourceAudioSummary, BridgeTrackTableSide,
    LibraryHome,
};
use bae_gpui_bae_kit_store::LatestSource;
use bae_gpui_bae_kit_views::{PopUpChoose, WindowAction};
use bae_gpui_components::OpenWebPage;
use gpui::SharedString;
use url::Url;

use crate::{
    AlbumPickAction, CoverWellCommands, ImportImageList, MetadataAction, ReleaseSave,
    ReleaseTrackTableActions,
};

/// What the editor's own controls do, beside the fields.
pub struct ReleaseEditorCommands {
    /// Identifies the release from its files and shows the results.
    pub identify_automatically: WindowAction,
    /// Shows the typed search, starting nothing.
    pub search: WindowAction,
    /// Runs a command of the Metadata menu, which the person has confirmed.
    pub metadata: MetadataAction,
    /// Drops the release's link and its records.
    pub unlink: WindowAction,
    pub pick_album: AlbumPickAction,
    /// Opens a catalog's page.
    pub open_web_page: OpenWebPage,
    /// What the track table's and the files' controls do.
    pub tracks: Rc<ReleaseTrackTableActions>,
}

/// What the editor shows. Each field is one read's or the form's.
pub struct ReleaseEditorContent {
    pub values: BridgeRawReleaseEdit,
    pub offers: BridgePressingOffers,
    /// The album's artists; `None` while the album names none.
    pub album_artists: Option<BridgeArtistField>,
    pub cover: Option<BridgeCoverImageSource>,
    /// What the cover does; `None` where there is no artwork to pick from.
    pub cover_commands: Option<CoverWellCommands>,
    /// Off while a source's metadata is being read into the release.
    pub can_identify: bool,
    /// The audio's codec, rate and depth; `None` where nothing has read the files.
    pub source_audio: Option<BridgeSourceAudioSummary>,
    pub catalogs: ReleaseEditorCatalogs,
    /// The album the release files under; `None` while the draft is blank.
    pub album: Option<BridgeDraftAlbum>,
    pub images: Option<ImportImageList>,
    /// `None` while the release has no track.
    pub tracks: Option<Vec<BridgeTrackTableSide>>,
    /// The files no track plays from; `None` while there are none.
    pub files: Option<Rc<[BridgeMappingFileRow]>>,
    pub actions: ReleaseEditorActionRow,
}

/// What the card shows of the catalogs that describe the release.
#[derive(Clone)]
pub struct ReleaseEditorCatalogs {
    /// `None` while no catalog record describes the release, and the card then draws no records
    /// line and no Unlink.
    pub records: Option<LinkedRecords>,
    /// The page the Discogs data notice under the records opens; `None` where the card shows no
    /// Discogs data.
    pub discogs_page: Option<Url>,
}

/// The catalog records that describe a release.
#[derive(Clone)]
pub struct LinkedRecords {
    pub records: Vec<BridgeReleaseRecord>,
    /// The catalog link names an album and no pressing of it.
    pub pressing_unknown: bool,
}

/// The editor's action row, the one part its two hosts show differently.
pub enum ReleaseEditorActionRow {
    /// `None` while the draft is blank, which leaves nothing to import.
    Importing(Option<ImportCommitControls>),
    Saving(ReleaseSaveRow),
}

impl ReleaseEditorActionRow {
    pub(crate) fn importing(&self) -> bool {
        matches!(self, Self::Importing(_))
    }

    /// Whether the card draws `next` as it draws this row. It draws an import's row again each
    /// time.
    pub(crate) fn draws_as(&self, next: &Self) -> bool {
        match (self, next) {
            (Self::Saving(row), Self::Saving(next)) => {
                row.command.draws_as(&next.command)
                    && row.notice == next.notice
                    && row.save.offers_cancel(row.command.is_idle())
                        == next.save.offers_cancel(next.command.is_idle())
            }
            (Self::Importing(_) | Self::Saving(_), _) => false,
        }
    }
}

/// An import's commit: how many rows nobody has named, the folder's check, where the import goes
/// and *Import*.
pub struct ImportCommitControls {
    pub untitled_tracks: u32,
    /// Why a bulk import keeps the folder back, which leaves *Import* on.
    pub folder_check: Option<BridgeFolderCheck>,
    /// The audio the import leaves out; `None` where it takes all the folder's audio.
    pub left_out_audio: Option<BridgeLeftOutAudio>,
    /// What the last import left, which decides whether the button retries it.
    pub import_status: Option<BridgeCandidateImportStatus>,
    /// `None` where the library does not sync.
    pub destination: Option<ImportDestinationChoice>,
    pub import: WindowAction,
}

/// Where the import goes, and what sends the destination the person picks.
pub struct ImportDestinationChoice {
    /// Where the library is kept.
    pub home: LibraryHome,
    pub destination: BridgeImportDestination,
    pub select: PopUpChoose<BridgeImportDestination>,
}

/// A saved release's *Cancel* and *Save*, with what the last command says under them.
pub struct ReleaseSaveRow {
    pub save: ReleaseSave,
    pub command: ReleaseFormCommand,
    /// Why the form can't be saved, or why the last command failed.
    pub notice: Option<DisplayError>,
}

/// A save that measures the release's audio, as the editor shows it.
pub struct SaveMeasuring {
    /// The share of its audio the save has measured, which has none while it reads the sheets.
    pub share: LatestSource<f64>,
    /// The line it shows while it reads audio files first, when it reads any.
    pub reading: Option<SharedString>,
}

impl SaveMeasuring {
    fn draws_as(&self, next: &Self) -> bool {
        self.share.is_same(&next.share) && self.reading == next.reading
    }
}

/// What runs on a saved release's form. *Save* and *Cancel* are off unless it is idle.
pub enum ReleaseFormCommand {
    Idle,
    /// A save, a reset or a clear, with what a save that measures audio shows.
    Running {
        measuring: Option<SaveMeasuring>,
    },
    /// A catalog apply, at its current step.
    Applying(BridgeCatalogApplyStep),
}

impl ReleaseFormCommand {
    pub(crate) fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    /// Whether the row draws the same while `next` runs.
    fn draws_as(&self, next: &Self) -> bool {
        match (self, next) {
            (Self::Idle, Self::Idle) => true,
            (Self::Running { measuring }, Self::Running { measuring: next }) => {
                match (measuring, next) {
                    (None, None) => true,
                    (Some(measuring), Some(next)) => measuring.draws_as(next),
                    (None | Some(_), _) => false,
                }
            }
            (Self::Applying(step), Self::Applying(next)) => step == next,
            (Self::Idle | Self::Running { .. } | Self::Applying(_), _) => false,
        }
    }
}
