//! What a long list reads and delivers to its screen beside its rows' type:
//! [`values`], the window and position a list reads, [`view`], which
//! keeps a list's window around the rows on screen, and
//! [`list_view_subscription!`](crate::list_view_subscription), which exposes
//! a list view to an app.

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

    fn read_count(&self) -> Option<&bae_store::live_query::ReadCount> {
        Some(view::ListViewHandle::read_count(self))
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
