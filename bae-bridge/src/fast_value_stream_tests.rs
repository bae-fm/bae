use super::*;
use crate::types::{BridgeFastValue, BridgeFastValueChange, FastValueStream};
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

/// A runtime whose clock moves only when every task waits, straight to the
/// next timer, so a pull's wait is measured on it exactly.
fn paused_clock() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_time().start_paused(true).build().unwrap()
}

/// A stream and the writer its feed holds, the stream pulled on `runtime`.
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the feeds do"
)]
fn fed_stream(
    runtime: &tokio::runtime::Runtime,
) -> (Arc<FastValueStream>, StreamWriter<BridgeFastValue>, Arc<StreamValues<BridgeFastValue>>) {
    let values = StreamValues::new();
    let stream = FastValueStream::over(StreamPulls::new(
        values.clone(),
        CancellationToken::new(),
        OperationRuntime::new(runtime.handle().clone(), bae_diagnostics::Diagnostics::noop()),
    ));
    (stream, StreamWriter::new(values.clone()), values)
}

fn share(fraction: f64) -> BridgeFastValue {
    BridgeFastValue::FileShare { fraction }
}

/// A pull's answer of `key` holding `value`.
fn holds(key: &str, value: BridgeFastValue) -> BridgeFastValueChange {
    BridgeFastValueChange { key: key.as_bytes().to_vec(), value: Some(value) }
}

/// A pull's answer that `key` went away.
fn gone(key: &str) -> BridgeFastValueChange {
    BridgeFastValueChange { key: key.as_bytes().to_vec(), value: None }
}

/// What `values` answers a pull, each change as the stream object answers it.
async fn pulled(
    values: &StreamValues<BridgeFastValue>,
) -> Result<Vec<BridgeFastValueChange>, BridgeError> {
    let changes = values.next().await?;
    Ok(changes.into_iter().map(|(key, value)| BridgeFastValueChange { key, value }).collect())
}

/// Poll `pull` once, as a host's pull would be before anything wakes it.
fn poll_once<F: Future>(pull: Pin<&mut F>) -> Poll<F::Output> {
    pull.poll(&mut Context::from_waker(Waker::noop()))
}

/// What a pull answers now, inside `runtime`, whose timer the pull waits on;
/// `None` while it would wait.
fn pulled_now(
    runtime: &tokio::runtime::Runtime,
    values: &StreamValues<BridgeFastValue>,
) -> Option<Result<Vec<BridgeFastValueChange>, BridgeError>> {
    let _entered = runtime.enter();
    match poll_once(pin!(pulled(values))) {
        Poll::Ready(pulled) => Some(pulled),
        Poll::Pending => None,
    }
}

/// A key's first value goes out at once; a value written within a quarter
/// second of the last one waits until a quarter second after it, and goes
/// out as the latest value then.
#[test]
fn a_keys_values_go_out_at_most_once_a_quarter_second() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    runtime.block_on(async {
        let start = Instant::now();
        writer.set("a", share(0.1));
        assert_eq!(pulled(&values).await, Ok(vec![holds("a", share(0.1))]));
        assert_eq!(start.elapsed(), Duration::ZERO, "the first value goes out at once");

        tokio::time::advance(Duration::from_millis(100)).await;
        writer.set("a", share(0.2));
        writer.set("a", share(0.3));
        assert_eq!(pulled(&values).await, Ok(vec![holds("a", share(0.3))]));
        assert_eq!(start.elapsed(), INTERVAL, "the next value waits for the interval");
    });
}

/// A key written every millisecond for 1.9 seconds goes out at its first
/// write and then once each quarter second, and its going away at once.
#[test]
fn a_key_written_constantly_goes_out_four_times_a_second() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    let values_for_pulls = values.clone();
    runtime.block_on(async {
        let pulls = bae_util::test_spawn::task(async move {
            let mut times = Vec::new();
            while let Ok(changes) = values_for_pulls.next().await {
                if changes.iter().any(|change| change.1.is_none()) {
                    break;
                }
                times.push(Instant::now());
            }
            times
        });
        for n in 0..1900 {
            writer.set("a", share(f64::from(n) / 1900.0));
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        writer.remove(b"a");
        let times = pulls.await.unwrap();
        assert_eq!(times.len(), 8, "the first value, then one each quarter second");
        for pair in times.windows(2) {
            assert!(pair[1] - pair[0] >= INTERVAL, "{:?} apart", pair[1] - pair[0]);
        }
    });
}

/// A value written after the key stood for a quarter second, as a transfer
/// that moves again after a pause, goes out at once.
#[test]
fn a_value_after_a_pause_goes_out_at_once() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    runtime.block_on(async {
        writer.set("a", share(0.1));
        pulled(&values).await.unwrap();
        tokio::time::advance(Duration::from_secs(3)).await;

        let resumed = Instant::now();
        writer.set("a", share(0.2));
        assert_eq!(pulled(&values).await, Ok(vec![holds("a", share(0.2))]));
        assert_eq!(resumed.elapsed(), Duration::ZERO);
    });
}

/// A key going away goes out at once, inside the interval, with nothing of
/// the value that waited.
#[test]
fn a_key_going_away_goes_out_at_once() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(0.5));
    pulled_now(&runtime, &values);

    writer.set("a", share(0.9));
    assert_eq!(pulled_now(&runtime, &values), None, "the value waits for the interval");
    writer.remove(b"a");
    writer.remove(b"a");

    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![gone("a")])));
    assert_eq!(pulled_now(&runtime, &values), None);
}

/// A key that came and went between two pulls, never sent, is not pulled.
#[test]
fn a_key_that_came_and_went_unsent_is_not_pulled() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(0.1));
    writer.remove(b"a");

    assert_eq!(pulled_now(&runtime, &values), None);
}

/// Each key's interval is its own: one key's first value goes out at once
/// while another's next value waits.
#[test]
fn each_key_waits_on_its_own_interval() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(0.1));
    pulled_now(&runtime, &values);

    writer.set("a", share(0.2));
    writer.set("b", share(0.5));

    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![holds("b", share(0.5))])));
    assert_eq!(pulled_now(&runtime, &values), None);
}

/// Keys that a write changes together go out together, in byte order, and
/// keep going out together.
#[test]
fn keys_that_change_together_go_out_together() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    runtime.block_on(async {
        let both = |a, b| HashMap::from([(b"a".to_vec(), share(a)), (b"b".to_vec(), share(b))]);
        writer.reset(both(0.1, 0.2));
        assert_eq!(pulled(&values).await, Ok(vec![holds("a", share(0.1)), holds("b", share(0.2))]));

        writer.reset(both(0.3, 0.4));
        assert_eq!(pulled(&values).await, Ok(vec![holds("a", share(0.3)), holds("b", share(0.4))]));
    });
}

/// A reset names exactly the keys it holds: a key it leaves out goes away at
/// once, a new key's first value goes out at once, and a key it repeats with
/// the value it holds goes nowhere.
#[test]
fn a_reset_sends_the_keys_that_came_and_went() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.reset(HashMap::from([(b"a".to_vec(), share(0.1)), (b"b".to_vec(), share(0.2))]));
    pulled_now(&runtime, &values);

    writer.reset(HashMap::from([(b"b".to_vec(), share(0.2)), (b"c".to_vec(), share(0.4))]));

    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![gone("a"), holds("c", share(0.4))])));
    assert_eq!(pulled_now(&runtime, &values), None);
}

/// A pull waiting for a value answers once one is due.
#[test]
fn a_waiting_pull_answers_when_a_key_starts() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    let _entered = runtime.enter();
    let mut pull = pin!(pulled(&values));
    assert!(poll_once(pull.as_mut()).is_pending());

    writer.set("a", share(0.5));

    assert_eq!(poll_once(pull.as_mut()), Poll::Ready(Ok(vec![holds("a", share(0.5))])));
}

/// The host's pull runs on the stream's runtime and answers what changed.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn the_host_pulls_on_the_streams_runtime() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (stream, writer, _values) = fed_stream(&runtime);
    writer.set("a", share(0.5));

    let pulled = runtime.block_on(stream.clone().next());

    assert_eq!(pulled, Ok(vec![holds("a", share(0.5))]));
}

/// Once its feed ends the stream holds nothing, and the keys it sent go
/// away.
#[test]
fn a_stream_empties_when_its_feed_ends() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(1.0));
    pulled_now(&runtime, &values);

    drop(writer);

    assert_eq!(values.latest(b"a"), None);
    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![gone("a")])));
}

/// A failed read empties the stream; its keys go away, then the failure is
/// pulled, once; the next read fills it again.
#[test]
fn a_failed_read_is_pulled_after_the_keys_it_emptied() {
    let runtime = paused_clock();
    let (_stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(0.5));
    pulled_now(&runtime, &values);

    writer.fail(BridgeError::internal("the read failed"), None);

    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![gone("a")])));
    assert_eq!(pulled_now(&runtime, &values), Some(Err(BridgeError::internal("the read failed"))));
    assert_eq!(pulled_now(&runtime, &values), None, "a failure is pulled once");

    writer.set("b", share(0.1));
    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![holds("b", share(0.1))])));
}

/// Cancelling or dropping the stream stops its feed.
#[test]
fn cancelling_or_dropping_a_stream_stops_its_feed() {
    let runtime = paused_clock();
    let (stream, _writer, _values) = fed_stream(&runtime);
    let stop = stream.stop();
    stream.cancel();
    assert!(stop.is_cancelled());

    let (stream, _writer, _values) = fed_stream(&runtime);
    let stop = stream.stop();
    drop(stream);
    assert!(stop.is_cancelled());
}

/// Cancelling a stream ends its feed: it holds nothing, the keys it sent go
/// away, every pull after answers that it was cancelled, and it takes
/// nothing its writer writes or fails after.
#[test]
fn a_cancelled_stream_holds_nothing_and_takes_no_write() {
    let runtime = paused_clock();
    let (stream, writer, values) = fed_stream(&runtime);
    writer.set("a", share(0.5));
    pulled_now(&runtime, &values);

    stream.cancel();
    assert_eq!(pulled_now(&runtime, &values), Some(Ok(vec![gone("a")])));
    assert_eq!(pulled_now(&runtime, &values), Some(Err(BridgeError::Cancelled)));

    writer.set("b", share(0.1));
    writer.fail(BridgeError::internal("after the cancel"), None);
    drop(writer);
    assert_eq!(values.latest(b"b"), None);
    assert_eq!(pulled_now(&runtime, &values), Some(Err(BridgeError::Cancelled)));
}

/// A live query that answers once.
struct AnswersOnce(Option<u8>);

impl bae_store::live_results::LiveQueryEvent for AnswersOnce {
    type Event = u8;
}

impl bae_store::live_results::CovenLiveQuery for AnswersOnce {
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        std::future::ready(())
    }

    fn run_changed(&mut self) -> Option<u8> {
        self.0.take()
    }

    fn has_ended(&self) -> bool {
        self.0.is_none()
    }
}

/// What a live query's read wrote counts in the store's count while it waits
/// for the host, also once a later write that no read made replaces it, and
/// after it is pulled, until the host pulls again or cancels.
#[test]
fn what_a_read_wrote_counts_until_the_host_pulls_again() {
    paused_clock().block_on(async {
        let unreturned = bae_store::live_query::UnreturnedResults::new();
        let read = async || {
            let mut query = bae_store::live_results::LiveResults::new(
                AnswersOnce(Some(1)),
                coven::task::HeardBugs::shared(),
                unreturned.clone(),
            );
            query.next_counted().await.expect("the query answers once").count
        };
        let values = StreamValues::new();
        let writer = StreamWriter::new(values.clone());

        writer.deliver(read().await.as_ref(), |writes| writes.set("bar".into(), share(0.25)));
        writer.set("bar", share(0.5));
        assert_eq!(unreturned.count(), 1, "the change waits for the host");

        assert_eq!(pulled(&values).await.unwrap(), [holds("bar", share(0.5))]);
        assert_eq!(unreturned.count(), 1, "the host has not pulled again");

        let mut pull = std::pin::pin!(values.next());
        assert!(poll_once(pull.as_mut()).is_pending());
        assert_eq!(unreturned.count(), 0, "the host pulled again");

        writer.deliver(read().await.as_ref(), |writes| writes.set("bar".into(), share(0.75)));
        assert_eq!(unreturned.count(), 1, "the change waits for the host");
        values.cancel();
        assert_eq!(unreturned.count(), 0, "a cancelled stream's host takes nothing more");
    });
}
