use bae_app_base::LibraryManager;
use bae_bridge_shared::live_reads::{detail_read, follow_request, DetailSnapshot};

/// The header of the person page as it changes: the person the read is set
/// to, shown as the artist it merged into; another person is a new id on
/// the same read.
pub(crate) fn subscribe_person_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgePersonHead> {
    let query = crate::reads::person_page::subscribe_person_head(store);
    detail_read(library, query, |head| head)
}

/// The text the person editor's fields show as it changes, read for the
/// person and language the subscription is set to.
pub(crate) fn subscribe_person_edit_text(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<
    crate::types::BridgePersonEditText,
    crate::types::BridgePersonEditTextRequest,
> {
    let query = crate::reads::person_text::subscribe_person_edit_text(store);
    detail_read(library, query, |text| text)
}

/// The title of the page of a work the library lacks as it changes, read for the
/// MusicBrainz id the subscription is set to. Unlike [`subscribe_lacked_work`], reading it
/// has bae read nothing of the work.
pub(crate) fn subscribe_lacked_work_title(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<String> {
    let query = crate::reads::lacked_work::subscribe_lacked_work_title(store);
    detail_read(library, query, |title| title)
}

/// The page of a work the library lacks as it changes, read for the MusicBrainz id the
/// subscription is set to. While the read lives, bae reads the work it was last set to from
/// MusicBrainz.
pub(crate) fn subscribe_lacked_work(
    library: &LibraryManager,
    store: &bae_store::Store,
    looked_at: bae_records::LackedPageLookedAt,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeLackedWork> {
    let query = crate::reads::lacked_work::subscribe_lacked_work(store);
    follow_request(library, query, move |id: &Option<String>, work| {
        looked_at.at(id.clone().map(bae_records::LackedPage::Work));
        DetailSnapshot { id: id.clone(), value: work }
    })
}

/// The page of a work shows the work itself as it changes; another work is a new id on
/// the same read.
pub(crate) fn subscribe_work_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeWorkSummary> {
    let query = crate::reads::work_page::subscribe_work_head(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the parts of a work as it changes; another work is a new id on
/// the same read.
pub(crate) fn subscribe_work_parts(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<Vec<crate::types::BridgeWorkSummary>> {
    let query = crate::reads::work_page::subscribe_work_parts(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the releases that perform a work as it changes; another work is a new id on
/// the same read.
pub(crate) fn subscribe_work_releases(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<Vec<crate::types::BridgeWorkReleaseSummary>> {
    let query = crate::reads::work_page::subscribe_work_releases(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the tracks that perform a work as it changes; another work is a new id on
/// the same read.
pub(crate) fn subscribe_work_tracks(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<Vec<crate::types::BridgeTrackRow>> {
    let query = crate::reads::work_page::subscribe_work_tracks(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the sizes of its sections as they change; another work
/// is a new id on the same read.
pub(crate) fn subscribe_work_sections(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeWorkSections> {
    let query = crate::reads::work_page::subscribe_work_sections(store);
    detail_read(library, query, |value| value)
}
