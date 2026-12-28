use bae_bridge_shared::detail_subscription;

detail_subscription! {
    object: PersonHeadSubscription,
    built by person_head,
    snapshot: BridgePersonHeadSnapshot,
    record: crate::types::BridgePersonHead,
    id: String = String,
}

detail_subscription! {
    object: PersonEditTextSubscription,
    built by person_edit_text,
    snapshot: BridgePersonEditTextSnapshot,
    record: crate::types::BridgePersonEditText,
    id: crate::types::BridgePersonEditTextRequest = crate::types::BridgePersonEditTextRequest,
}

detail_subscription! {
    object: LackedWorkTitleSubscription,
    built by lacked_work_title,
    snapshot: BridgeLackedWorkTitleSnapshot,
    record: String,
    id: String = String,
}

detail_subscription! {
    object: LackedWorkSubscription,
    built by lacked_work,
    snapshot: BridgeLackedWorkSnapshot,
    record: crate::types::BridgeLackedWork,
    id: String = String,
}

detail_subscription! {
    object: WorkHeadSubscription,
    built by work_head,
    snapshot: BridgeWorkHeadSnapshot,
    record: crate::types::BridgeWorkSummary,
    id: String = String,
}

detail_subscription! {
    object: WorkPartsSubscription,
    built by work_parts,
    snapshot: BridgeWorkPartsSnapshot,
    record: Vec<crate::types::BridgeWorkSummary>,
    id: String = String,
}

detail_subscription! {
    object: WorkReleasesSubscription,
    built by work_releases,
    snapshot: BridgeWorkReleasesSnapshot,
    record: Vec<crate::types::BridgeWorkReleaseSummary>,
    id: String = String,
}

detail_subscription! {
    object: WorkTracksSubscription,
    built by work_tracks,
    snapshot: BridgeWorkTracksSnapshot,
    record: Vec<crate::types::BridgeTrackRow>,
    id: String = String,
}

detail_subscription! {
    object: WorkSectionsSubscription,
    built by work_sections,
    snapshot: BridgeWorkSectionsSnapshot,
    record: crate::types::BridgeWorkSections,
    id: String = String,
}
