//! The pull every screen read answers through: [`PulledRead`], what a screen
//! pulls from, and [`pulled_read!`](crate::pulled_read), the object the app
//! pulls it from. The bridge's screens module builds each one, and no other
//! code does.

use std::future::Future;

use bae_store::live_query::LiveValues;

use crate::BridgeError;

/// A core read a screen pulls from, as the bridge answers the pulls: its
/// next value, or its failure as the bridge reports it, and its end.
pub trait PulledRead: Send + Sync + 'static {
    type Value: Send + 'static;

    /// The read's next value; waits until there is one.
    fn next(&self) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send;

    /// End the read.
    fn cancel(&self) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

/// A read over one coven live query: its errors are the query's, and its end
/// can't fail.
macro_rules! live_query_read {
    ($read:ty => $value:ty $(, over [$($generics:tt)*])?) => {
        impl$(<$($generics)*>)? PulledRead for $read {
            type Value = $value;

            async fn next(&self) -> Result<$value, BridgeError> {
                <$read>::next(self).await.map_err(BridgeError::from)
            }

            async fn cancel(&self) -> Result<(), BridgeError> {
                <$read>::cancel(self).await;
                Ok(())
            }
        }
    };
}

live_query_read!(LiveValues<T> => T, over [T: Clone + PartialEq + Send + Sync + 'static]);

impl<W, V> PulledRead for crate::WatchedValues<W, V>
where
    W: Send + Sync + 'static,
    V: Send + 'static,
{
    type Value = V;

    async fn next(&self) -> Result<V, BridgeError> {
        crate::WatchedValues::next(self).await.map_err(|_ended| BridgeError::Cancelled)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        crate::WatchedValues::cancel(self);
        Ok(())
    }
}

impl<Request, Value, E> PulledRead for bae_store::live_query::LiveRead<Request, Value, E>
where
    Request: Send + Sync + 'static,
    Value: Send + 'static,
    E: 'static,
    BridgeError: From<bae_store::live_query::LiveQueryError<E>>,
{
    type Value = Value;

    async fn next(&self) -> Result<Value, BridgeError> {
        bae_store::live_query::LiveRead::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        bae_store::live_query::LiveRead::cancel(self).await;
        Ok(())
    }
}

/// A screen's read as the app pulls it: `$object` holds `$inner`, a
/// [`PulledRead`], each pulled value converted to `$bridge` by `$convert`,
/// and `$make` builds it. Every value the read answers reaches the app. A
/// screen that moves its read in place adds its own exported calls on
/// `$object`.
///
/// A read that only some builds have takes its `#[cfg]` inside the braces,
/// before its doc comment, and the macro puts it on each item it makes. A
/// `#[cfg]` on the invocation would leave out the whole invocation, so the
/// typed lints, which find what a `cfg` left out by its name, would not see
/// that the build leaves out `$object` and would take a policy row naming it
/// for a row that names nothing.
#[macro_export]
macro_rules! pulled_read {
    (
        $(#[cfg($cfg:meta)])?
        $(#[doc = $doc:literal])*
        $object:ident: $inner:ty => $bridge:ty, converted by $convert:expr, built by $make:ident
    ) => {
        $(#[cfg($cfg)])?
        $(#[doc = $doc])*
        #[derive(uniffi::Object)]
        pub struct $object {
            inner: $inner,
            runtime: $crate::OperationRuntime,
        }

        $(#[cfg($cfg)])?
        pub fn $make(
            inner: $inner,
            runtime: $crate::OperationRuntime,
        ) -> std::sync::Arc<$object> {
            std::sync::Arc::new($object { inner, runtime })
        }

        $(#[cfg($cfg)])?
        $crate::pulled_read_calls! { $object => $bridge, converted by $convert }
    };
}

/// `next` and `cancel` on `$object`, whose `inner` is its [`PulledRead`],
/// for an object that holds more than its read; [`pulled_read!`] makes them
/// for every other.
#[macro_export]
macro_rules! pulled_read_calls {
    ($object:ident => $bridge:ty, converted by $convert:expr) => {
        #[uniffi::export(async_runtime = "tokio")]
        impl $object {
            /// The read's next value, the first at once. A failed read is
            /// answered as its error.
            pub async fn next(self: std::sync::Arc<Self>) -> Result<$bridge, $crate::BridgeError> {
                let runtime = self.runtime.clone();
                runtime
                    .run(concat!(stringify!($object), ".next"), move || async move {
                        let value = $crate::PulledRead::next(&self.inner).await?;
                        Ok(($convert)(value))
                    })
                    .await
            }

            /// End the read.
            pub async fn cancel(self: std::sync::Arc<Self>) -> Result<(), $crate::BridgeError> {
                let runtime = self.runtime.clone();
                runtime
                    .run(concat!(stringify!($object), ".cancel"), move || async move {
                        $crate::PulledRead::cancel(&self.inner).await
                    })
                    .await
            }
        }
    };
}
