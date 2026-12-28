use std::sync::Arc;

use bae_bridge_people::{
    BridgeMergeCandidate, BridgeMergePreview, BridgePeople, BridgePersonEditText,
    BridgePersonEditTextRequest, BridgePersonPicture, BridgePersonPictures,
};
use bae_bridge_shared::BridgeError;
use bae_gpui_bae_kit::diagnostics::BugReports;
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::detail_reader::detail;
use crate::people_reads::merge_candidates;
use crate::{BridgeListQueries, KeyedDetailQuery, PeopleLists};

pub trait PersonEditorReads: PeopleLists {
    fn person_edit_text(
        &self,
        request: BridgePersonEditTextRequest,
    ) -> Result<KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>, BridgeError>;
    fn person_pictures(
        &self,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonPictures>>, BridgeError>;
    fn person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgePersonPicture>>>, BridgeError>;
    fn source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Result<Arc<PulledValues<bool>>, BridgeError>;
    fn merge_preview(
        &self,
        person_id: String,
        other_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeMergePreview>>>, BridgeError>;

    fn merge_finder(
        self: Arc<Self>,
        person_id: String,
        text: String,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgeMergeCandidate> {
        merge_candidates(self, person_id, text, reporter)
    }
}

impl PersonEditorReads for BridgePeople {
    fn person_edit_text(
        &self,
        request: BridgePersonEditTextRequest,
    ) -> Result<KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>, BridgeError>
    {
        detail!(self.subscribe_person_edit_text(), request)
    }

    fn person_pictures(
        &self,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonPictures>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_pictures(person_id)))
    }

    fn person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgePersonPicture>>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_picture(person_id, picture_id)))
    }

    fn source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Result<Arc<PulledValues<bool>>, BridgeError> {
        Ok(pulled!(self.subscribe_source_picture_kept(person_id, url)))
    }

    fn merge_preview(
        &self,
        person_id: String,
        other_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeMergePreview>>>, BridgeError> {
        Ok(pulled!(self.subscribe_merge_preview(person_id, other_id)))
    }
}
