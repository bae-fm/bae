use super::super::*;
use futures_util::FutureExt;

/// A read of bytes that aren't here waits until they land, and a read of bytes
/// that are here doesn't.
#[tokio::test]
async fn a_read_waits_only_for_bytes_that_are_not_here() {
    let buffer = create_sparse_buffer(2 * CHUNK_SIZE);
    buffer.append_at(0, &[1; CHUNK_SIZE as usize]);
    let mut waits = buffer.subscribe_waits();
    let mut reader = buffer.new_reader();
    assert_eq!(reader.read(&mut [0; 8]).unwrap(), 8);
    assert!(waits.begun().now_or_never().is_none(), "the bytes were here");

    let reading = bae_util::test_spawn::thread(move || {
        assert!(reader.seek(CHUNK_SIZE));
        reader.read(&mut [0; 8]).unwrap()
    });
    waits.begun().await;
    assert!(waits.over().now_or_never().is_none(), "the bytes haven't come");

    buffer.append_at(CHUNK_SIZE, &[1; CHUNK_SIZE as usize]);
    waits.over().await;
    assert_eq!(reading.join().unwrap(), 8);
    assert!(waits.begun().now_or_never().is_none(), "no read waits any more");
}
