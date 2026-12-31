use super::*;

/// A body whose producer panics partway ends with an error after what it
/// sent, never as if the stream were whole. The panic hook reported the
/// panic, so the body doesn't report it again.
#[tokio::test]
async fn a_body_whose_producer_panics_ends_with_an_error() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(bugs.clone());

    let mut body = produce_body(&diagnostics, "test stream", |tx| {
        tx.blocking_send(Ok(Bytes::from_static(b"first"))).expect("the test reads the body");
        panic!("the producer broke its guarantee");
    });

    assert_eq!(
        body.recv().await.expect("a first chunk").expect("data"),
        Bytes::from_static(b"first")
    );
    let ended = body
        .recv()
        .await
        .expect("the body does not end cleanly")
        .expect_err("the body ends with an error");
    assert!(ended.to_string().contains("the producer broke its guarantee"), "{ended}");
    assert!(body.recv().await.is_none());
    assert_eq!(bugs.reports(), Vec::new());
}

/// A maximum bitrate is a limit, so one past a `u32` asks for the most
/// instead of wrapping to a small bitrate (4294967424 truncates to 128).
#[test]
fn a_max_bitrate_past_u32_asks_for_the_most() {
    assert_eq!(requested_kbps(None), 128);
    assert_eq!(requested_kbps(Some(0)), 128);
    assert_eq!(requested_kbps(Some(192)), 192);
    assert_eq!(requested_kbps(Some(4_294_967_424)), u32::MAX);
    assert_eq!(requested_kbps(Some(i64::MAX)), u32::MAX);
    assert_eq!(
        mp3_stream_format(Some(4_294_967_424)),
        StreamEncodeFormat::Mp3 { bitrate_kbps: 320 }
    );
}

/// A chunk of a buffer, as its fill lands them.
const CHUNK: usize = 64 * 1024;

/// The length of a file whose second chunk never comes.
const TWO_CHUNKS: u64 = 2 * CHUNK as u64;

/// A client that hangs up partway ends the reads of a file whose next bytes
/// never come.
#[tokio::test]
async fn a_client_that_hangs_up_ends_the_reads() {
    let buffer = bae_audio::sparse_buffer::create_sparse_buffer(TWO_CHUNKS);
    buffer.append_at(0, &[1; CHUNK]);
    let body = reader_body(&Diagnostics::noop(), buffer.clone(), 0, TWO_CHUNKS).await;
    let Ok(body) = body else { panic!("the first chunk is here") };
    assert!(!buffer.is_cancelled());

    drop(body);
    assert!(buffer.is_cancelled());
}

/// A client that hangs up before its response begins ends the reads too.
#[tokio::test]
async fn a_client_that_hangs_up_before_the_first_byte_ends_the_reads() {
    let buffer = bae_audio::sparse_buffer::create_sparse_buffer(TWO_CHUNKS);
    let diagnostics = Diagnostics::noop();
    let response = reader_body(&diagnostics, buffer.clone(), 0, TWO_CHUNKS);
    tokio::select! {
        biased;
        _ = response => panic!("no byte came"),
        () = tokio::task::yield_now() => {}
    }
    assert!(buffer.is_cancelled());
}
