use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{FastStream, LatestStream};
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

#[gpui::test]
fn pulled_values_and_failures_are_handed_on(cx: &mut TestAppContext) {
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
    let (initial, _following) =
        stream.source(b"first").follow(move |value, _| recorded.borrow_mut().push(value.copied()));
    assert_eq!(initial, None);

    let error = BridgeError::config("The fixture could not read its stream");
    send.try_send(Ok(vec![(b"first".to_vec(), Some(2))])).unwrap();
    send.try_send(Err(error.clone())).unwrap();
    send.try_send(Ok(vec![(b"first".to_vec(), Some(4)), (b"other".to_vec(), Some(1))])).unwrap();
    cx.run_until_parked();
    assert_eq!(*values.borrow(), [Some(2), Some(4)]);
    assert_eq!(*failures.borrow(), [error]);

    drop(feed);
    assert!(send.is_closed());
    cx.run_until_parked();
    assert_eq!(*values.borrow(), [Some(2), Some(4), None]);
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
fn the_only_source_hears_the_one_value(cx: &mut TestAppContext) {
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
