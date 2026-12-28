use super::*;
use crate::types::BridgeActivityBar;
use bae_app_base::ActivityLine;
use bae_bridge_shared::fast_value_stream::{StreamPulls, StreamValues};

/// Writes what `line`'s watch told into `writer`'s stream.
fn write_line(
    writer: &StreamWriter<BridgeFastValue>,
    line: bae_app_base::ActivityLine,
    bar: Result<Option<f64>, bae_store::DbError>,
) {
    write_activity_bar(
        writer,
        bae_store::live_results::Counted::uncounted(bae_app_base::ActivityBarChange { line, bar }),
    );
}

fn read_failure(why: &str) -> bae_store::DbError {
    bae_store::DbError::Io(std::io::Error::other(why.to_string()))
}

fn share(fraction: f64) -> Option<BridgeFastValue> {
    Some(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Share { fraction } })
}

fn failed(why: &str) -> Option<BridgeFastValue> {
    let error = BridgeError::database_query(read_failure(why));
    Some(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Failed { error } })
}

/// A line's bar is written under the line's number as decimal text, the key
/// `BridgeActivityLine::stream_key` gives the apps, and a line's failed read
/// puts its failure under that line's key alone.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn each_activity_line_writes_its_bar_under_its_number() {
    let values = StreamValues::new();
    let writer = StreamWriter::new(values.clone());
    write_line(&writer, ActivityLine::Uploads, Ok(Some(0.25)));
    write_line(&writer, ActivityLine::Pins, Ok(Some(0.625)));
    write_line(&writer, ActivityLine::MovingToThisDevice, Ok(Some(0.0)));
    write_line(&writer, ActivityLine::SyncingChanges, Ok(None));
    assert_eq!(
        values.latest(b"3"),
        Some(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Uncounted })
    );
    assert_eq!(values.latest(b"0"), share(0.25));
    assert_eq!(values.latest(b"1"), share(0.625));
    assert_eq!(values.latest(b"2"), share(0.0));

    write_line(&writer, ActivityLine::Pins, Err(read_failure("the pins")));
    assert_eq!(values.latest(b"0"), share(0.25));
    assert_eq!(values.latest(b"1"), failed("the pins"));
    assert_eq!(values.latest(b"2"), share(0.0));

    write_line(&writer, ActivityLine::Uploads, Err(read_failure("the uploads")));
    assert_eq!(values.latest(b"0"), failed("the uploads"));
    assert_eq!(values.latest(b"1"), failed("the pins"));
}

/// A line read again before the app pulls its failure sends its bar, and no
/// failure.
#[tokio::test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
async fn a_line_read_again_before_the_pull_sends_its_bar_alone() {
    let values = StreamValues::new();
    let writer = StreamWriter::new(values.clone());
    let stream = StreamPulls::new(
        values,
        bae_app_base::CancellationToken::new(),
        OperationRuntime::new(
            tokio::runtime::Handle::current(),
            bae_diagnostics::Diagnostics::noop(),
        ),
    );
    write_line(&writer, ActivityLine::Pins, Err(read_failure("the pins")));
    write_line(&writer, ActivityLine::Pins, Ok(Some(0.5)));
    assert_eq!(stream.pull("pull the bars").await, Ok(vec![(b"1".to_vec(), share(0.5))]));
}
