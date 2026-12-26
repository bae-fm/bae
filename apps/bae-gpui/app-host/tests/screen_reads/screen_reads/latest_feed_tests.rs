use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeErrorCategory, BridgeImportFastValue,
    BridgeImportFastValueChange, BridgeSelectionActionProgress, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{FastStream, LatestStream};
use bae_gpui_fake_core::{FakeStream, OwedAnswers};
use gpui::TestAppContext;

type Change = (Vec<u8>, Option<u32>);
type Batch = Result<Vec<Change>, BridgeError>;
struct Feed(async_channel::Receiver<Batch>);

impl FastStream for Feed {
    type Change = Change;

    async fn next(self: Arc<Self>) -> Batch {
        match self.0.recv().await {
            Ok(batch) => batch,
            Err(_) => Err(BridgeError::Cancelled),
        }
    }

    fn cancel(&self) {
        self.0.close();
    }
}

mod pulled_values_and_failures_are_handed_on {
    use super::*;

    #[gpui::test]
    fn by_key(cx: &mut TestAppContext) {
        let (send, receive) = async_channel::unbounded();
        let failures = Rc::new(RefCell::new(Vec::new()));
        let recorded = failures.clone();
        let (stream, feed) = cx.update(|cx| {
            LatestStream::feed(
                Arc::new(Feed(receive)),
                std::convert::identity,
                move |error, _| recorded.borrow_mut().push(error),
                cx,
            )
        });
        let values = Rc::new(RefCell::new(Vec::new()));
        let recorded = values.clone();
        let (initial, _following) = stream
            .source(b"first")
            .follow(move |value, _| recorded.borrow_mut().push(value.copied()));
        assert_eq!(initial, None);

        let error = BridgeError::config("The fixture could not read its stream");
        send.try_send(Ok(vec![(b"first".to_vec(), Some(2))])).unwrap();
        send.try_send(Err(error.clone())).unwrap();
        send.try_send(Ok(vec![(b"first".to_vec(), Some(4)), (b"other".to_vec(), Some(1))]))
            .unwrap();
        cx.run_until_parked();
        assert_eq!(*values.borrow(), [Some(2), Some(4)]);
        assert_eq!(*failures.borrow(), [error]);

        drop(feed);
        assert!(send.is_closed());
        cx.run_until_parked();
        assert_eq!(*values.borrow(), [Some(2), Some(4), None]);
    }

    #[gpui::test]
    fn by_the_only_source(cx: &mut TestAppContext) {
        let (send, receive) = async_channel::unbounded();
        let (stream, _feed) = cx.update(|cx| {
            LatestStream::feed(
                Arc::new(Feed(receive)),
                std::convert::identity,
                |error, _| panic!("The fixture stream failed with {error}"),
                cx,
            )
        });
        let values = Rc::new(RefCell::new(Vec::new()));
        let received = values.clone();
        let (initial, _following) =
            stream.only().follow(move |value, _| received.borrow_mut().push(value.copied()));
        assert_eq!(initial, None);

        send.try_send(Ok(vec![(Vec::new(), Some(7)), (b"other".to_vec(), Some(1))])).unwrap();
        cx.run_until_parked();
        assert_eq!(*values.borrow(), [Some(7)]);
    }
}

#[gpui::test]
fn a_view_joining_a_key_shows_its_value_at_once(cx: &mut TestAppContext) {
    let (send, receive) = async_channel::unbounded();
    let (stream, _feed) = cx.update(|cx| {
        LatestStream::feed(
            Arc::new(Feed(receive)),
            std::convert::identity,
            |error, _| panic!("The fixture stream failed with {error}"),
            cx,
        )
    });
    send.try_send(Ok(vec![(b"first".to_vec(), Some(2)), (b"second".to_vec(), Some(9))])).unwrap();
    cx.run_until_parked();

    let values = Rc::new(RefCell::new(Vec::new()));
    let received = values.clone();
    let (first, following) =
        stream.source(b"first").follow(move |value, _| received.borrow_mut().push(value.copied()));
    assert_eq!(first, Some(2));
    drop(following);

    let received = values.clone();
    let (second, _following) =
        stream.source(b"second").follow(move |value, _| received.borrow_mut().push(value.copied()));
    assert_eq!(second, Some(9));
    send.try_send(Ok(vec![(b"first".to_vec(), Some(3)), (b"second".to_vec(), None)])).unwrap();
    cx.run_until_parked();
    assert_eq!(*values.borrow(), [None]);
}

#[gpui::test]
fn a_value_of_another_kind_is_a_reported_bug(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let source = FakeStream::new(&line, "feed_import_percents");
    let reporter = Arc::new(RecordingBugReporter::default());
    let failures = Rc::new(RefCell::new(Vec::new()));
    let recorded = failures.clone();
    let stream = LatestStream::<u32>::default();
    let _feed = cx.update(|cx| {
        stream.fed(
            source.clone(),
            BugReports::new(reporter.clone()),
            move |error, _| recorded.borrow_mut().push(error),
            cx,
        )
    });
    let values = Rc::new(RefCell::new(Vec::new()));
    let received = values.clone();
    let (_, _following) =
        stream.source(b"first").follow(move |value, _| received.borrow_mut().push(value.copied()));
    let change = |value| BridgeImportFastValueChange { key: b"first".to_vec(), value: Some(value) };
    let percent = |percent| change(BridgeImportFastValue::ImportPercent { percent });
    let progress = BridgeSelectionActionProgress { completed: 1, total: 2, fraction: Some(0.5) };
    let other = || change(BridgeImportFastValue::SelectionActionProgress { progress });

    source.owe(Ok(vec![percent(2), other(), percent(4), other()]));
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();

    assert_eq!(*values.borrow(), [Some(2), None, Some(4), None]);
    let sent = "A feed delivered a value of another kind";
    assert_eq!(reporter.reports(), [("Read a fast value".to_owned(), sent.to_owned())]);
    let detail = format!(
        "{sent}: the import percent feed delivered {:?}",
        BridgeImportFastValue::SelectionActionProgress { progress }
    );
    assert_eq!(
        *failures.borrow(),
        [BridgeError::diagnostic(BridgeErrorCategory::Internal, detail)]
    );
}

#[gpui::test]
fn a_failed_pull_of_the_bars_is_a_reported_bug(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let source = FakeStream::new(&line, "feed_activity_bars");
    let reporter = Arc::new(RecordingBugReporter::default());
    let stream = LatestStream::default();
    let _feed = cx.update(|cx| {
        stream.feed_bars(
            source.clone(),
            BugReports::new(reporter.clone()),
            |line, failure, _| panic!("{line:?} was told {failure:?}"),
            cx,
        )
    });
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the pull failed");

    source.owe(Err(error.clone()));
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();

    let sent = format!("The feed answered an error ({})", std::any::type_name::<BridgeError>());
    assert_eq!(reporter.reports(), [("Read the transfer lines' bars".to_owned(), sent)]);
}
