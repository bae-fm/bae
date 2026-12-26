//! The values import and the release editor share: a candidate's draft,
//! the editor's form and the edit it shapes, artist credits, and an
//! import run's command and progress.

mod import_run;
pub use import_run::{
    CueAnalyzedAudioFile, CueFlacAnalysis, ImportCommand, ImportDestination, TrackAudio, TrackFile,
};
mod progress;
pub use progress::*;
mod candidate_edit_field;
pub use candidate_edit_field::{
    CandidateEditField, DraftFieldEdit, PressingChange, PressingFactEdit,
};
mod list_change;
use list_change::stated_row_id;
pub use list_change::{BarcodeChange, LabelChange, RawBarcodeEdit, TypedRowGone};
mod person_assignment;
pub use person_assignment::{
    credited_line, ArtistField, CreditPlace, Credited, CreditsEdit, PeopleStanding,
    PersonAssignment, PersonStanding, StandingCredit, SuggestedPerson, TrackPersonAssignments,
};
mod raw_release_edit;
mod release_edit_display;
pub use raw_release_edit::{
    DraftReleaseLines, EditValidationError, ListRow, PressingOffers, RawLabelEdit, RawPressingEdit,
    RawReleaseEdit, RawTrackEdit, TrackChange,
};
pub use release_edit_display::ReleaseEditDisplayContext;
pub use release_edit_display::{
    carried_file, lay_out_tracks, sheet_without_tracks_group, ReleaseEditTableRow,
    ReleaseEditTrackRow,
};
pub use release_edit_display::{ReleaseEditLoadError, ReleaseEditTrackContext};
mod release_link;
pub use release_link::ReleaseLink;
mod release_edit;
pub use release_edit::{added_track_title, title_of_file_name};
pub use release_edit::{
    AlbumLine, AlbumPick, DraftAlbum, ReleaseMetadataEdit, ReleaseUserEdit, TrackUserEdit,
};
pub use release_edit::{
    AppliedCatalog, AppliedValues, CoverKey, FormTrackRefusal, ReleaseEditForm, ReleaseEditHead,
    ReleaseEditSeed, ReleaseImage,
};
mod candidate_draft;
pub use candidate_draft::CandidateMetadataDraft;
pub use candidate_draft::{
    AudioFile, CandidateDraft, CandidateTrack, DraftTrack, LibraryDraft, LibraryTrack,
    MetadataProvenance, ReleaseDraft, TrackBinding,
};
