use super::*;

impl AppServices {
    /// History's reads under `filter`: everyone's plays, or one person's.
    pub fn history_list(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> crate::lists::ListReads {
        super::list_reads::list_reads(
            self,
            move |services, window| services.subscribe_history_window(filter, window),
            move |services, key| services.subscribe_history_position(filter, key),
            move |services, position| async move {
                services.library.views().history_key_at(filter, position).await
            },
        )
    }

    /// One window of History's plays under `filter`, newest first.
    pub fn subscribe_history_window(
        &self,
        filter: bae_views::history::HistoryFilter,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        super::list_reads::list_window(
            self.library.manager(),
            self.library.views().subscribe_history_window(filter, window),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::History),
        )
    }

    /// How many plays History shows under `filter`, with its menu of whose
    /// plays.
    pub fn subscribe_history_count(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.library.manager().values_until_closed(
            self.library
                .views()
                .subscribe_history_count(filter)
                .process(|count| Ok(crate::lists::resolve_history_count(count))),
        )
    }

    /// How many plays History shows under `filter` before the row at `key`.
    pub fn subscribe_history_position(
        &self,
        filter: bae_views::history::HistoryFilter,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        super::list_reads::list_position(
            self.library.manager(),
            self.library.views().subscribe_history_position(filter, key),
        )
    }
}
