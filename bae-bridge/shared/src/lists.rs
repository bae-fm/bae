//! What a long list reads and delivers to its screen beside its rows' type:
//! [`values`], the window a list reads, [`view`], which
//! keeps a list's window around the rows on screen, and
//! [`list_view_subscription!`](crate::list_view_subscription), which exposes
//! a list view to an app, and, in a desktop build, `beside`, what an arrow
//! key does in a list that picks releases.

#[cfg(desktop)]
pub mod beside;
pub mod reads;
pub mod values;
pub mod view;

impl<R, M> crate::PulledRead for view::ListViewHandle<R, M>
where
    R: Clone + PartialEq + Send + Sync + 'static,
    M: Send + Sync + 'static,
{
    type Value = view::ListViewValue<R>;

    async fn next(&self) -> Result<Self::Value, crate::BridgeError> {
        view::ListViewHandle::next(self).await.map_err(crate::BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), crate::BridgeError> {
        view::ListViewHandle::cancel(self);
        Ok(())
    }

    fn delivery(&self) -> Option<&bae_store::live_query::ReadDelivery> {
        Some(view::ListViewHandle::delivery(self))
    }
}

/// Declares an area's list window and the subscription that reports which rows are visible.
#[macro_export]
macro_rules! list_view_subscription {
    ($subscription:ident => $view:ident, rows: $rows:ty => $bridge_rows:ty, converted by $convert:expr) => {
        $crate::list_view_subscription! {
            $subscription => $view,
            handle: $crate::lists::view::ListViewHandle<$rows>,
            fields of window: $rows { rows: $bridge_rows = ($convert)(window.rows) }
        }
    };
    // A view whose record gives the window's rows in more than one field,
    // over the handle `$handle`: each field is made of `$window`, the view's
    // value.
    (
        $subscription:ident => $view:ident,
        handle: $handle:ty,
        fields of $window:ident: $rows:ty { $($field:ident: $field_ty:ty = $value:expr),+ $(,)? }
    ) => {
        /// The window's rows and the position of the first row.
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct $view {
            pub start: u64,
            $(pub $field: $field_ty,)+
            /// How many rows further down the list the row the screen keeps
            /// on top is than in the value the screen has: the screen scrolls
            /// that far with it.
            pub top_row_moved_by: i64,
        }

        $crate::pulled_read! {
            /// The list's window around the rows on screen, read live.
            $subscription: $handle => $view,
            converted by |value: $crate::lists::view::ListViewValue<$rows>| {
                let $window = value;
                $view {
                    start: $window.before.row,
                    $($field: $value,)+
                    top_row_moved_by: $window.top_row_moved_by,
                }
            },
            built by list_view
        }

        #[uniffi::export]
        impl $subscription {
            /// The screen shows the rows `rows` now.
            pub fn set_visible(&self, rows: $crate::lists::view::BridgeRowsOnScreen) {
                self.inner.set_visible(rows);
            }
        }
    };
}
