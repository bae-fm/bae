//! The people pages' live reads, each with the id the page shows.

use super::PeopleServices;
use crate::live_reads;
use bae_bridge_shared::live_reads::LiveDetail;

impl PeopleServices {
    /// Say that the page of the person `person_id` is open, while the guard
    /// lives.
    pub(crate) fn open_person_page(&self, person_id: &str) -> bae_records::OpenPersonPage {
        self.library.person_downloads().open_person_page(person_id)
    }

    /// The person page's header as it changes; see
    /// [`live_reads::subscribe_person_head`].
    pub(crate) fn subscribe_person_head(&self) -> LiveDetail<crate::types::BridgePersonHead> {
        live_reads::subscribe_person_head(self.library.manager(), self.library.store())
    }

    /// The text the person editor's fields show as it changes; another
    /// person or language is a new request on the same read.
    pub(crate) fn subscribe_person_edit_text(
        &self,
    ) -> LiveDetail<crate::types::BridgePersonEditText, crate::types::BridgePersonEditTextRequest>
    {
        live_reads::subscribe_person_edit_text(self.library.manager(), self.library.store())
    }

    /// The title of the page of a work the library lacks as it changes; see
    /// [`live_reads::subscribe_lacked_work_title`].
    pub(crate) fn subscribe_lacked_work_title(&self) -> LiveDetail<String> {
        live_reads::subscribe_lacked_work_title(self.library.manager(), self.library.store())
    }

    /// The page of a work the library lacks as it changes; see
    /// [`live_reads::subscribe_lacked_work`].
    pub(crate) fn subscribe_lacked_work(&self) -> LiveDetail<crate::types::BridgeLackedWork> {
        live_reads::subscribe_lacked_work(
            self.library.manager(),
            self.library.store(),
            self.library.person_downloads().looking_at_lacked_page(),
        )
    }

    /// The work page's head as it changes; see
    /// [`live_reads::subscribe_work_head`].
    pub(crate) fn subscribe_work_head(&self) -> LiveDetail<crate::types::BridgeWorkSummary> {
        live_reads::subscribe_work_head(self.library.manager(), self.library.store())
    }

    /// The work page's parts as it changes; see
    /// [`live_reads::subscribe_work_parts`].
    pub(crate) fn subscribe_work_parts(&self) -> LiveDetail<Vec<crate::types::BridgeWorkSummary>> {
        live_reads::subscribe_work_parts(self.library.manager(), self.library.store())
    }

    /// The work page's releases as it changes; see
    /// [`live_reads::subscribe_work_releases`].
    pub(crate) fn subscribe_work_releases(
        &self,
    ) -> LiveDetail<Vec<crate::types::BridgeWorkReleaseSummary>> {
        live_reads::subscribe_work_releases(self.library.manager(), self.library.store())
    }

    /// The work page's tracks as it changes; see
    /// [`live_reads::subscribe_work_tracks`].
    pub(crate) fn subscribe_work_tracks(&self) -> LiveDetail<Vec<crate::types::BridgeTrackRow>> {
        live_reads::subscribe_work_tracks(self.library.manager(), self.library.store())
    }

    /// The work page's sections as it changes; see
    /// [`live_reads::subscribe_work_sections`].
    pub(crate) fn subscribe_work_sections(&self) -> LiveDetail<crate::types::BridgeWorkSections> {
        live_reads::subscribe_work_sections(self.library.manager(), self.library.store())
    }
}
