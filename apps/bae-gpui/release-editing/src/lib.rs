//! The release editor, identification search and track mapping.

mod album_artist_field;
mod album_picker;
mod candidate_identify_follower;
mod candidate_runtime_reader;
mod clipped_rows;
mod discogs_details_editor;
mod drop_tracks_confirmation;
mod fact_button;
mod field_writer;
mod find_online_automatic_section;
mod find_online_discogs_bar;
mod find_online_empty_zone;
mod find_online_error_notice;
mod find_online_failure_lines;
mod find_online_failure_notice;
mod find_online_header;
mod find_online_result_area;
mod find_online_search_results;
mod find_online_section_header;
mod form_heading;
mod gpui_answer_action;
mod gpui_find_online;
mod gpui_import_folder;
mod gpui_import_folder_imported;
mod gpui_import_folder_importing;
mod gpui_import_folder_skipped;
mod gpui_release_editor;
mod gpui_release_editor_view;
mod gpui_search_source_line;
mod identifier_band;
mod identifier_chip;
mod identifier_column;
mod identify_bar;
mod import_destination;
mod import_folder_line;
mod import_folder_pane;
mod import_images;
mod import_mapping_actions;
mod import_mapping_flow;
mod import_online_metadata_browser;
mod import_progress;
mod import_queued_line;
mod import_release_summary;
mod import_search_form_view;
mod import_sheet_binding_menu;
mod import_sheet_caption;
mod import_table;
mod import_track_row;
mod inline_field;
mod invalid_candidate_card;
mod media_counts_editor;
mod narrowed_out;
mod optional_fact_picker;
mod people_picker;
mod pick_reading;
mod pick_step;
mod pressing_actions;
mod pressing_columns;
mod pressing_note;
mod pressing_row;
mod pressing_table;
mod pressing_words;
mod release_area_picker;
mod release_card;
mod release_cover_well;
mod release_cover_writes;
mod release_editor_catalog_search;
mod release_editor_content;
mod release_fields;
mod release_file_row;
mod release_files;
mod release_group;
mod release_identity;
mod release_metadata_edit_session;
mod release_metadata_header;
mod remove_entry_button;
mod search_manually_button;
mod sheet_line_read;
mod sheet_lines_menu;
mod source_audition_button;
mod sourced_value;
mod title_search_chip;
mod track_columns;

pub use album_artist_field::{
    AlbumArtistFieldLook, AlbumArtistFieldWidth, AlbumArtistPlaceholder, ArtistAssignmentsSummary,
    GpuiAlbumArtistField,
};
pub use album_picker::{AlbumPickAction, AlbumSearchServices, GpuiAlbumPicker};
pub use candidate_identify_follower::{CandidateIdentifyRead, CandidateSearchRead, ShownCandidate};
pub use candidate_runtime_reader::{
    CandidateRuntimeReader, DrawnCandidate, HeldValue, IdentifySubject, SearchCall,
};
pub use field_writer::ReleaseFieldWriter;
pub use find_online_discogs_bar::FindOnlineDiscogsBar;
pub use find_online_header::{FindOnlineBack, FindOnlineHeader};
pub use find_online_search_results::ShownPick;
pub use find_online_section_header::{FindOnlineSectionGlyph, FindOnlineSectionHeader};
pub use form_heading::GpuiFormHeading;
pub use gpui_answer_action::GpuiAnswerAction;
pub use gpui_find_online::{
    CandidateActions, FindOnlineHost, FindOnlineWindow, GpuiFindOnline, GpuiFindOnlineContainer,
    ShownFindOnline, FIND_ONLINE_HEIGHT,
};
pub use gpui_import_folder::{GpuiImportFolder, ImportFolderHost, ImportFolderParts};
pub use gpui_import_folder_imported::{GpuiImportFolderImported, ImportFolderImportedParts};
pub use gpui_import_folder_importing::{GpuiImportFolderImporting, ImportFolderImportingParts};
pub use gpui_import_folder_skipped::{GpuiImportFolderSkipped, ImportFolderSkippedParts};
pub use gpui_release_editor::{GpuiReleaseEditor, ReleaseEditorSetup};
pub use gpui_release_editor_view::{
    EditorPictures, GpuiAlbumEdit, GpuiReleaseEditorView, ReleaseGalleryOpen,
    SavedReleaseEditorEvent, SavedReleaseEditorParts,
};
pub use gpui_search_source_line::{GpuiSearchSourceLine, SearchSourceStatus};
pub use identifier_band::{
    CatalogCandidateFold, GpuiIdentifierBand, IdentifierBandActions, IdentifierBandWindow,
    SendLookupChoiceEdit,
};
pub use identifier_chip::{
    ChipContent, ChipTrailing, ChipWait, GpuiIdentifierChip, GpuiIdentifierChipView,
    GpuiIdentifierValuesPopover, IdentifierChipStyle, IdentifierChipValues,
    IDENTIFIER_VALUES_WIDTH,
};
pub use identifier_column::IdentifierColumn;
pub use identify_bar::{
    BarWait, GpuiIdentifyBar, IdentifyBarEnd, ImportAction, ImportCommit, MetadataAction,
    ReleaseMetadataCommand, ReleaseSave,
};
pub use import_destination::GpuiImportDestination;
pub use import_folder_line::{
    FolderPaths, GpuiImportFolderLine, ReportFileManagerError, ShowFolder,
};
pub use import_folder_pane::ImportFolderPlaces;
pub use import_images::{GpuiImportImages, ImportImageList, OpenCover, PictureDrag, PictureOrigin};
pub use import_mapping_actions::{
    ImportMappingActions, OpenFile, ReadSheetLine, SheetCaptionActions, SheetLineChoicesRead,
    SheetLineSource, TakeSheetLineAnswer,
};
pub use import_mapping_flow::{
    ImportMappingFlow, ImportMappingServices, OpenDocumentOfCandidate, OpenImagesOfCandidate,
};
pub use import_online_metadata_browser::{FindOnlineBrowserParts, ImportOnlineMetadataBrowser};
pub use import_progress::{follow_import, import_progress, import_progress_line};
pub use import_queued_line::GpuiImportQueuedLine;
pub use import_release_summary::{
    one_line, DraftFacts, GpuiImportReleaseSummary, ImportReleaseSummary,
    ImportReleaseSummaryStyle, PressingLines, SourceAudioLine,
};
pub use import_search_form_view::ImportSearchFormView;
pub use import_sheet_caption::GpuiImportSheetCaption;
pub use import_table::GpuiImportTable;
pub use import_track_row::{
    GpuiImportTrackRow, PlayTrack, ReleaseTrackTableActions, TrackTableSetup,
};
pub use inline_field::{GpuiInlineField, InlineFieldOptions};
pub use invalid_candidate_card::GpuiInvalidCandidateCard;
pub use narrowed_out::GpuiNarrowedOut;
pub use people_picker::{
    ArtistSearchOpener, CreditsEditAction, GpuiPeoplePicker, PeoplePickerServices,
};
pub use pick_reading::{PickReading, RowPick};
pub use pick_step::GpuiPickStep;
pub use pressing_actions::PressingActions;
pub use pressing_columns::PressingColumns;
pub use pressing_note::GpuiPressingNote;
pub use pressing_row::GpuiPressingRow;
pub use pressing_table::GpuiPressingTable;
pub use release_card::GpuiReleaseCard;
pub use release_cover_well::{
    CoverWellActions, CoverWellCommands, DropPicture, ReleaseCoverWell, ReleaseMetadataLayout,
};
pub use release_cover_writes::ReleaseCoverWrites;
pub use release_editor_catalog_search::CatalogSearchParts;
pub use release_editor_content::{
    ImportCommitControls, ImportDestinationChoice, LinkedRecords, ReleaseEditorActionRow,
    ReleaseEditorCatalogs, ReleaseEditorCommands, ReleaseEditorContent, ReleaseFormCommand,
    ReleaseSaveRow, SaveMeasuring,
};
pub use release_fields::{GpuiReleaseFields, ReleaseFieldsSetup};
pub use release_file_row::{GpuiReleaseFileRow, ReleaseFileAction};
pub use release_files::{GpuiReleaseFiles, ReleaseFileList};
pub use release_group::GpuiReleaseGroup;
pub use release_identity::{
    GpuiReleaseIdentity, OptionalReleaseSlot, ReleaseIdentitySlots, ReleaseSlot,
};
pub use release_metadata_edit_session::ReleaseEditServices;
pub(crate) use release_metadata_edit_session::{ReleaseMetadataEditSession, ReleaseSessionChange};
pub use release_metadata_header::GpuiReleaseMetadataHeader;
pub use search_manually_button::SearchManuallyButton;
pub use source_audition_button::{AuditionActions, SourceAudition, SourceAuditionButton};
pub use sourced_value::GpuiSourcedValue;
pub use title_search_chip::{TitleSearch, TitleSearchChip};
pub use track_columns::TrackColumns;
