//! What a long list reads and delivers to its screen beside its rows' type:
//! [`values`], the window, count and position a list reads, [`view`], which
//! keeps a list's window around the rows on screen, and
//! [`list_subscriptions!`](crate::list_subscriptions), the objects an app
//! pulls them from.

pub mod reads;
pub mod values;
pub mod view;

impl<R: Clone + PartialEq + Send + Sync + 'static> crate::PulledRead for view::ListViewHandle<R> {
    type Value = view::ListViewValue<R>;

    async fn next(&self) -> Result<Self::Value, crate::BridgeError> {
        view::ListViewHandle::next(self).await.map_err(crate::BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), crate::BridgeError> {
        view::ListViewHandle::cancel(self);
        Ok(())
    }
}

/// Declares an area's list window and the subscription that reports which rows are visible.
#[macro_export]
macro_rules! list_view_subscription {
    ($subscription:ident => $view:ident, rows: $rows:ty => $bridge_rows:ty, converted by $convert:expr) => {
        /// The window's rows and the position of the first row.
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct $view {
            pub start: u64,
            pub rows: $bridge_rows,
        }

        $crate::pulled_read! {
            /// The list's window around the rows on screen, read live.
            $subscription: $crate::lists::view::ListViewHandle<$rows> => $view,
            converted by |value: $crate::lists::view::ListViewValue<$rows>| $view {
                start: value.start,
                rows: ($convert)(value.rows),
            },
            built by list_view
        }

        #[uniffi::export]
        impl $subscription {
            /// The screen shows the rows from position `first` to position `last`.
            pub fn set_visible(&self, first: u64, last: u64) {
                self.inner.set_visible($crate::lists::view::Visible::new(first, last));
            }
        }
    };
}

/// Declares the subscriptions of the lists a list kind covers: a list's view
/// and its pages, with rows of `$rows`, and its count, carrying `$extra`,
/// each with the record one pull answers. `$bridge_rows::from_core` and
/// `$bridge_extra::from_core` convert what core reads.
#[macro_export]
macro_rules! list_subscriptions {
    (
        rows: $rows:ty => $bridge_rows:ident,
        count: $extra:ty => $bridge_extra:ident,
    ) => {
        $crate::list_view_subscription! {
            ListViewSubscription => BridgeListView,
            rows: $rows => $bridge_rows,
            converted by <$bridge_rows>::from_core
        }

        /// One delivery of a list's count.
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct BridgeListCount {
            /// How many rows the list has, which sizes its scroll view.
            pub rows: u64,
            /// How many distinct items the rows show: the album grid's albums,
            /// which grouped by artist show once under each of their artists,
            /// and the row count for every other list.
            pub items: u64,
            pub extra: $bridge_extra,
        }

        impl BridgeListCount {
            pub fn from_core(count: $crate::lists::values::ListCount<$extra>) -> Self {
                let $crate::lists::values::ListCount { rows, items, extra } = count;
                Self { rows, items, extra: <$bridge_extra>::from_core(extra) }
            }
        }

        $crate::pulled_read! {
            /// One page of a list, read live: the rows at the page's places as
            /// each write leaves them, none past the list's end, as a media
            /// browser shows them.
            ListPageSubscription: bae_store::live_query::LiveValues<$rows> => $bridge_rows,
            converted by <$bridge_rows>::from_core,
            built by list_page
        }

        $crate::pulled_read! {
            /// Read live how many rows a list has, with the values its count
            /// carries.
            ListCountSubscription:
                bae_store::live_query::LiveValues<$crate::lists::values::ListCount<$extra>>
                    => BridgeListCount,
            converted by BridgeListCount::from_core,
            built by list_count
        }
    };
}
