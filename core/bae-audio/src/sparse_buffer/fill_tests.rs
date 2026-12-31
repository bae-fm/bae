use super::*;
use crate::test_source::{io_kind, TestReadError};
use std::io::ErrorKind;

const C: u64 = CHUNK_SIZE;

/// A buffer of `chunks` chunks filled two at a time, and its fill.
fn filled(chunks: u64) -> (SharedSparseBuffer, BufferFill) {
    let buffer = create_sparse_buffer(chunks * C);
    buffer.set_window(2 * C);
    let fill = BufferFill::new(&buffer);
    (buffer, fill)
}

/// A source whose fetches fail.
async fn failing(_offset: u64, _len: u64) -> Result<Vec<u8>, TestReadError> {
    Err(TestReadError::io("a source that is gone", ErrorKind::TimedOut))
}

#[tokio::test]
async fn a_second_source_goes_on_where_the_first_ended() {
    let (buffer, mut fill) = filled(4);
    let read = bae_util::test_spawn::thread({
        let buffer = buffer.clone();
        move || {
            let mut reader = buffer.new_reader();
            reader.set_readahead_ceiling(4 * C);
            let mut bytes = vec![0; (4 * C) as usize];
            let mut read = 0;
            while read < bytes.len() {
                read += reader.read(&mut bytes[read..]).expect("the buffer goes on");
            }
            bytes
        }
    });

    let ended = fill
        .from_source(|offset, len| async move {
            match offset {
                0 => Ok(vec![1; len as usize]),
                _ => failing(offset, len).await,
            }
        })
        .await;
    assert!(matches!(ended, Err(TestReadError::Io { .. })), "{ended:?}");
    assert!(buffer.failure().is_none(), "a source's end leaves the buffer open");

    let filling = bae_util::test_spawn::task(async move {
        fill.from_source(|offset, len| async move {
            assert_ne!(offset, 0, "the first source's chunks are still there");
            Ok::<_, TestReadError>(vec![2; len as usize])
        })
        .await
    });
    let bytes = bae_util::test_spawn::on_blocking_pool(|| read.join().unwrap()).await;
    assert_eq!(&bytes[..(2 * C) as usize], &vec![1; (2 * C) as usize]);
    assert_eq!(&bytes[(2 * C) as usize..], &vec![2; (2 * C) as usize]);
    buffer.cancel();
    filling.await.unwrap().unwrap();
}

#[tokio::test]
async fn the_next_source_fetches_where_the_reader_went_meanwhile() {
    let (buffer, mut fill) = filled(40);
    let mut reader = buffer.new_reader();
    reader.seek(0);
    fill.from_source(failing).await.expect_err("the source is gone");

    reader.seek(30 * C);
    let (asked, mut asks) = tokio::sync::mpsc::unbounded_channel();
    let filling = bae_util::test_spawn::task(async move {
        fill.from_source(|offset, len| {
            asked.send(offset).unwrap();
            async move { Ok::<_, TestReadError>(vec![0; len as usize]) }
        })
        .await
    });
    assert_eq!(asks.recv().await, Some(30 * C));
    buffer.cancel();
    filling.await.unwrap().unwrap();
}

#[tokio::test]
async fn a_fill_between_sources_hears_its_buffer_stop_and_its_last_reader_leave() {
    let (cancelled, fill) = filled(1);
    cancelled.cancel();
    fill.stopped().await;

    let (dropped, fill) = filled(1);
    drop(dropped);
    fill.stopped().await;
}

#[tokio::test]
async fn a_failed_fill_hands_its_readers_the_error() {
    let (buffer, mut fill) = filled(1);
    let mut reader = buffer.new_reader();
    reader.seek(0);
    let error = fill.from_source(failing).await.unwrap_err();
    let error = fill.fail(error).expect_err("the buffer had not stopped");
    let failure = buffer.failure().expect("the buffer failed");
    assert!(failure.shares(&error));
    assert_eq!(io_kind(&failure), Some(ErrorKind::TimedOut));
}
