use super::*;
use std::net::{TcpListener, TcpStream as PeerStream};

/// A connection to a loopback peer, which the returned stop's end gives up,
/// and the peer's end of it.
fn connected() -> (ReceiverStop, ReceiverSocket, ReceiverWatch, PeerStream) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback port");
    let addr = listener.local_addr().expect("read the bound port");
    let stop = ReceiverStop::new();
    let watch = stop.watch().expect("the waits have not ended");
    let socket = ReceiverSocket::connect(addr, &watch).expect("connect");
    let (peer, _) = listener.accept().expect("the socket connects");
    (stop, socket, watch, peer)
}

/// The close ends a read that waits for a receiver that sends nothing: a
/// read it did not end would time out instead.
#[test]
fn the_end_of_the_waits_ends_a_read() {
    let (stop, mut socket, _watch, _peer) = connected();
    let reading = bae_util::test_spawn::thread(move || socket.read(&mut [0u8; 8]));
    stop.end();
    let ended = reading.join().unwrap().expect_err("the receiver sends nothing");
    assert_eq!(ended.kind(), io::ErrorKind::ConnectionAborted, "{ended}");
}

/// The close ends a write that waits for a receiver that takes no bytes.
#[test]
fn the_end_of_the_waits_ends_a_write() {
    let (stop, mut socket, _watch, _peer) = connected();
    // Write after write to a peer that reads nothing, until one has no room.
    // Windows takes a single write whole, however large.
    let writing = bae_util::test_spawn::thread(move || loop {
        if let Err(error) = socket.write_all(&[0u8; 64 * 1024]) {
            return error;
        }
    });
    stop.end();
    let ended = writing.join().unwrap();
    assert_eq!(ended.kind(), io::ErrorKind::ConnectionAborted, "{ended}");
}

/// After the end, what can go on at once still does: a request reaches the
/// receiver, whose reply is not waited for.
#[test]
fn a_write_after_the_end_still_reaches_the_receiver() {
    let (stop, mut socket, watch, mut peer) = connected();
    stop.end();
    socket.write_all(b"TEARDOWN").expect("the socket takes it");
    let reply = socket.read(&mut [0u8; 8]).expect_err("no reply is waited for");
    assert_eq!(reply.kind(), io::ErrorKind::ConnectionAborted, "{reply}");
    drop((socket, watch));
    let mut received = Vec::new();
    std::io::Read::read_to_end(&mut peer, &mut received).expect("the peer reads to the end");
    assert_eq!(received, b"TEARDOWN");
}

/// A connection whose watch was released runs to its end.
#[test]
fn a_released_connection_is_not_ended() {
    let (stop, mut socket, watch, mut peer) = connected();
    watch.release().expect("the waits have not ended");
    stop.end();
    let reading = bae_util::test_spawn::thread(move || {
        let mut reply = [0u8; 2];
        socket.read_exact(&mut reply).map(|()| reply)
    });
    peer.write_all(b"ok").expect("the peer replies");
    assert_eq!(&reading.join().unwrap().expect("the reply is read"), b"ok");
}

/// A watch is not released once the waits have ended.
#[test]
fn a_watch_is_not_released_after_the_end() {
    let (stop, _socket, watch, _peer) = connected();
    stop.end();
    let refused = watch.release().expect_err("the waits have ended");
    assert_eq!(refused.kind(), io::ErrorKind::ConnectionAborted, "{refused}");
}

/// Only the end of the waits is bae giving up on a reply: each other failure of
/// a request stays one, the close under way or not.
#[test]
fn only_a_wait_the_close_ended_is_given_up() {
    assert!(unless_given_up("TEARDOWN", Err(closing())).is_ok());
    let refused = io::Error::new(io::ErrorKind::ConnectionAborted, "the connection was lost");
    assert!(unless_given_up("TEARDOWN", Err(refused)).is_err());
}

/// Once the waits have ended, no connection is watched.
#[test]
fn a_connection_after_the_end_is_refused() {
    let stop = ReceiverStop::new();
    stop.end();
    let refused = stop.watch().map(|_| ()).expect_err("refused");
    assert_eq!(refused.kind(), io::ErrorKind::ConnectionAborted, "{refused}");
}

/// The end between a connection's watch and its connect ends its waits too.
#[test]
fn the_end_before_a_connect_ends_its_reads() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback port");
    let addr = listener.local_addr().expect("read the bound port");
    let stop = ReceiverStop::new();
    let watch = stop.watch().expect("the waits have not ended");
    stop.end();
    let ended = ReceiverSocket::connect(addr, &watch)
        .and_then(|mut socket| socket.read(&mut [0u8; 8]))
        .expect_err("nothing is waited for");
    assert_eq!(ended.kind(), io::ErrorKind::ConnectionAborted, "{ended}");
}

/// A receiver that refuses the connection fails it with why.
#[test]
fn a_refused_connect_says_so() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback port");
    let addr = listener.local_addr().expect("read the bound port");
    drop(listener);
    let refused = ReceiverSocket::unwatched(addr).map(|_| ()).expect_err("nothing listens");
    assert_eq!(refused.kind(), io::ErrorKind::ConnectionRefused, "{refused}");
}
