use super::BridgeWorkSummary;

impl BridgeWorkSummary {
    pub fn from_core(s: bae_views::DbWorkSummary) -> Self {
        let bae_views::DbWorkSummary { work, representative_cover, composer_names } = s;
        let bae_records::DbWork {
            id: work_id,
            title,
            // No screen shows the work's disambiguation or type.
            disambiguation: _,
            work_type: _,
            // The source id the row was deduped on isn't surfaced.
            musicbrainz_work_id: _,
            // Row timestamp isn't surfaced.
            created_at: _,
        } = work;
        BridgeWorkSummary { work_id, title, composer_names, representative_cover }
    }
}
