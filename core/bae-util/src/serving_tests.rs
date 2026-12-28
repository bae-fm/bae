//! A stop of a served router, over a real connection.

use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

use super::serve_until;
use crate::test_channels::HANG_GUARD;

/// A response larger than the sockets between a server and its client hold,
/// so a client that stops reading leaves the server waiting to send.
const MORE_THAN_THE_SOCKETS_HOLD: usize = 32 * 1024 * 1024;

/// Serve `router`, connect a client, send it `request`, and answer with the
/// client's connection, the server's stop, and the serving task.
async fn served(
    router: Router,
    request: &str,
) -> (TcpStream, CancellationToken, tokio::task::JoinHandle<std::io::Result<()>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let stop = CancellationToken::new();
    let serving = crate::test_spawn::task(serve_until(listener, router, stop.clone()));
    let mut client = TcpStream::connect(address).await.unwrap();
    client.write_all(request.as_bytes()).await.unwrap();
    (client, stop, serving)
}

async fn stops(stop: CancellationToken, serving: tokio::task::JoinHandle<std::io::Result<()>>) {
    stop.cancel();
    tokio::time::timeout(HANG_GUARD, serving)
        .await
        .expect("the server stops")
        .expect("the serving task ends")
        .expect("the server serves");
}

#[tokio::test]
async fn a_stop_ends_a_response_its_client_stopped_reading() {
    let router =
        Router::new().route("/track", get(|| async { vec![0u8; MORE_THAN_THE_SOCKETS_HOLD] }));
    let (mut client, stop, serving) =
        served(router, "GET /track HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
    // The answer is on its way; the client reads no more of it.
    let mut status = [0u8; 15];
    client.read_exact(&mut status).await.unwrap();
    assert_eq!(&status, b"HTTP/1.1 200 OK");

    stops(stop, serving).await;
}

/// The request under way is given up even when the client sent another behind
/// it, which keeps the server from reading that the connection ended.
#[tokio::test]
async fn a_stop_gives_up_a_request_under_way() {
    let arrived = Arc::new(Semaphore::new(0));
    let arriving = arrived.clone();
    let router = Router::new().route(
        "/wait",
        get(move || {
            let arriving = arriving.clone();
            async move {
                arriving.add_permits(1);
                std::future::pending::<()>().await;
            }
        }),
    );
    let request = "GET /wait HTTP/1.1\r\nHost: localhost\r\n\r\n";
    let (_client, stop, serving) = served(router, &request.repeat(2)).await;
    arrived.acquire().await.expect("the request reaches its handler").forget();

    stops(stop, serving).await;
}
