//! Values the catalog tests build the same way.

use crate::musicbrainz::{MbRecording, MbTrack};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// `raw`, a whole HTTP response, with `Connection: close` added: a scripted
/// server that drops the connection after one answer says so, so a client
/// never sends its next request down a connection that is closing.
pub(crate) fn closing(raw: &str) -> String {
    raw.replacen("\r\n", "\r\nConnection: close\r\n", 1)
}

/// A MusicBrainz track numbered `number` whose recording is titled `title`,
/// with no credits and no length.
pub(crate) fn make_mb_track(number: &str, title: &str) -> MbTrack {
    MbTrack {
        position: None,
        number: Some(number.to_string()),
        title: None,
        length: None,
        recording: Some(MbRecording {
            id: None,
            title: Some(title.to_string()),
            artist_credit: vec![],
            relations: vec![],
        }),
        artist_credit: vec![],
    }
}

/// A local HTTP server answering `responses` in order, then answering anything
/// further with a status no test expects — an over-count fails on the
/// assertion instead of hanging until the request timeout.
///
/// One connection per response: the stream is dropped once the body is written,
/// and the response says `Connection: close`, so the client opens a fresh
/// connection for its next request and the accept count is the request count.
pub(crate) async fn response_server(responses: Vec<(u16, String)>) -> (String, Arc<AtomicUsize>) {
    let (url, count, _) = recording_server(responses).await;
    (url, count)
}

pub(crate) async fn recording_server(
    responses: Vec<(u16, String)>,
) -> (String, Arc<AtomicUsize>, Arc<Mutex<Vec<String>>>) {
    raw_server(
        responses
            .into_iter()
            .map(|(status, body)| {
                format!(
                    "HTTP/1.1 {status} Response\r\nContent-Type: application/json\r\n\
                     Content-Length: {}\r\n\r\n{body}",
                    body.len()
                )
            })
            .collect(),
    )
    .await
}

/// [`recording_server`] answering whole raw responses, headers and all.
pub(crate) async fn raw_server(
    responses: Vec<String>,
) -> (String, Arc<AtomicUsize>, Arc<Mutex<Vec<String>>>) {
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("test listener should bind");
    let url =
        format!("http://{}", listener.local_addr().expect("test listener should have an address"));
    let request_count = Arc::new(AtomicUsize::new(0));
    let counted_requests = request_count.clone();
    let paths = Arc::new(Mutex::new(Vec::new()));
    let captured = paths.clone();
    bae_util::test_spawn::task(async move {
        let mut remaining = responses.into_iter();
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            counted_requests.fetch_add(1, Ordering::SeqCst);
            let mut buffer = [0; 4096];
            let count = stream.read(&mut buffer).await.expect("request is readable");
            let request = std::str::from_utf8(&buffer[..count]).expect("request header is UTF-8");
            captured
                .lock()
                .unwrap()
                .push(request.lines().next().expect("request line exists").to_string());
            let raw = remaining.next().unwrap_or_else(|| {
                "HTTP/1.1 599 Response\r\nContent-Length: 18\r\n\r\nunscripted request".to_string()
            });
            #[expect(
                clippy::let_underscore_must_use,
                reason = "a client that stopped reading needs no answer"
            )]
            let _ = stream.write_all(closing(&raw).as_bytes()).await;
        }
    });
    (url, request_count, paths)
}
