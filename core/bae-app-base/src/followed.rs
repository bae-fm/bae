//! A test's hold on one live source of values: the first value it reports
//! that a test is waiting for, failing loudly when none comes.

use bae_util::test_channels::HANG_GUARD;
use std::future::Future;
use std::panic::Location;

/// The first value `query` reports that `matches` accepts. Panics when none
/// ever comes, naming the call that waited, on a failed read, and when the
/// query ends.
#[track_caller]
pub fn value_matching<'a, T, Q, M>(
    query: &'a mut Q,
    matches: M,
) -> impl Future<Output = T> + use<'a, T, Q, M>
where
    T: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    Q: bae_store::live_query::LiveSource<T>,
    M: FnMut(&T) -> bool,
{
    let caller = Location::caller();
    async move { value_matching_for(caller, query, matches).await }
}

/// [`value_matching`] for the call at `caller`.
async fn value_matching_for<T: Clone + PartialEq + std::fmt::Debug + Send + 'static>(
    caller: &Location<'_>,
    query: &mut impl bae_store::live_query::LiveSource<T>,
    mut matches: impl FnMut(&T) -> bool,
) -> T {
    let mut last = None;
    let found = tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value =
                query.next().await.expect("the live query ended").expect("the live query failed");
            if matches(&value) {
                return value;
            }
            last = Some(value);
        }
    })
    .await;
    match found {
        Ok(value) => value,
        Err(_) => never_came(caller, last.as_ref()),
    }
}

/// Fail the wait at `caller`, whose source last reported `last`.
fn never_came<T: std::fmt::Debug>(caller: &Location<'_>, last: Option<&T>) -> ! {
    panic!("no matching value ever came to the wait at {caller}; the last was {last:?}")
}

/// [`value_matching`] for a coven live query, which the test reads on its
/// own thread.
#[track_caller]
pub fn query_matching<'a, T, E, M>(
    query: &'a mut coven::LiveQuery<T, E>,
    matches: M,
) -> impl Future<Output = T> + use<'a, T, E, M>
where
    T: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Into<bae_store::DbError> + Send + 'static,
    M: FnMut(&T) -> bool,
{
    let caller = Location::caller();
    async move { value_matching_for(caller, &mut Inline(query), matches).await }
}

/// A coven live query that a test reads on its own thread, as a live source.
struct Inline<'a, T, E>(&'a mut coven::LiveQuery<T, E>);

impl<T, E> bae_store::live_query::LiveSource<T> for Inline<'_, T, E>
where
    T: Clone + PartialEq + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Into<bae_store::DbError> + Send + 'static,
{
    fn next(&mut self) -> bae_store::live_query::NextValue<'_, T> {
        Box::pin(async move { Some(self.0.next_inline().await?.map_err(Into::into)) })
    }
}

/// [`value_matching`] for the values a library hands out, which the library
/// pulls from one live source: the first `values` gives that `matches`
/// accepts, panicking as `value_matching` does.
#[track_caller]
pub fn pulled_matching<'a, T, M>(
    values: &'a bae_store::live_query::LiveValues<T>,
    mut matches: M,
) -> impl Future<Output = T> + use<'a, T, M>
where
    T: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    M: FnMut(&T) -> bool,
{
    let caller = Location::caller();
    async move {
        let mut last = None;
        let found = tokio::time::timeout(HANG_GUARD, async {
            loop {
                let value = values.next().await.expect("the values stop only when cancelled");
                if matches(&value) {
                    return value;
                }
                last = Some(value);
            }
        })
        .await;
        match found {
            Ok(value) => value,
            Err(_) => never_came(caller, last.as_ref()),
        }
    }
}
