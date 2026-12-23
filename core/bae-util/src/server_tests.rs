use std::future::{Future, Ready};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;

use super::*;

/// A serve future that serves until its server is stopped.
async fn serving(stop: CancellationToken) -> std::io::Result<()> {
    stop.cancelled().await;
    Ok(())
}

fn taken() -> ServerError {
    ServerError::PortInUse { detail: "taken".to_string() }
}

/// The change that wants the server on `port`.
fn on(port: u16) -> impl Fn() -> Ready<Wanted<u16>> + Send + 'static {
    move || std::future::ready(Wanted::Serving(port))
}

/// A controller whose server binds at once, reached at the port's number.
fn binding_controller() -> ServerController<u16> {
    ServerController::new("Test", coven::task::HeardBugs::shared(), |port, stop| async move {
        Ok(Listening::new(format!("port {port}"), serving(stop)))
    })
}

/// A controller whose bind fails with `first` the first time and with `later`
/// each time after it, counting the binds in `binds`.
fn failing_controller(
    binds: &Arc<AtomicUsize>,
    first: ServerError,
    later: ServerError,
) -> ServerController<u16> {
    let binds = binds.clone();
    ServerController::new("Test", coven::task::HeardBugs::shared(), move |_, _| {
        let error = if binds.fetch_add(1, Ordering::SeqCst) == 0 { &first } else { &later };
        std::future::ready(Err(error.clone()))
    })
}

/// The status once the server's task moved it off `Running`.
async fn ended_status(controller: &ServerController<u16>) -> ServerStatus {
    loop {
        let ended = controller.ended.notified();
        tokio::pin!(ended);
        ended.as_mut().enable();
        match controller.status().await {
            ServerStatus::Running { .. } => ended.await,
            status => break status,
        }
    }
}

/// A serve future that panics is reported to the owner's bug sink and leaves
/// the status `Error`, never `Running` with nothing serving.
#[tokio::test]
async fn a_serve_future_that_panics_is_reported_and_leaves_the_server_in_error() {
    let bugs = coven::task::HeardBugs::shared();
    let controller = ServerController::new("Test", bugs.clone(), |_: u16, _| async {
        Ok(Listening::new("http://test".to_string(), async {
            if true {
                panic!("the server broke its guarantee");
            }
            Ok::<(), std::io::Error>(())
        }))
    });
    controller.bring_in_line(on(1)).await;
    // The serve task moves the state when its future ends.
    let status = ended_status(&controller).await;

    let ServerStatus::Error { error } = status else {
        panic!("a panicked server is in error, got {status:?}");
    };
    assert!(matches!(&error, ServerError::ServerFailed { .. }), "{error:?}");
    assert!(error.detail().contains("the server broke its guarantee"), "{error:?}");
    let reported = bugs.take();
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(reported[0].operation, "Test");
}

/// `start` takes the controller's lock before it spawns anything and holds it
/// until `Running` is stored, so a serve future that fails at once records its
/// stop after `Running` and the controller ends in `Error`, not `Running`.
#[tokio::test]
async fn a_serve_future_that_fails_at_once_leaves_the_server_in_error() {
    let controller = binding_controller();
    let served = Arc::new(AtomicBool::new(false));
    let polled = served.clone();
    let listening = Listening::new("http://test".to_string(), async move {
        polled.store(true, Ordering::SeqCst);
        Err(std::io::Error::other("bind lost"))
    });

    // Hold the lock: a `start` that spawns before taking it would get its
    // serve future run now.
    let held = controller.inner.lock().await;
    let mut starting = std::pin::pin!(controller.start(1, CancellationToken::new(), listening));
    let first_poll =
        std::future::poll_fn(|cx| std::task::Poll::Ready(starting.as_mut().poll(cx))).await;
    assert!(first_poll.is_pending());
    tokio::task::yield_now().await;
    assert!(
        !served.load(Ordering::SeqCst),
        "start spawned its serve future before it held the lock"
    );
    drop(held);

    starting.await;
    let status = ended_status(&controller).await;

    let ServerStatus::Error { error } = status else {
        panic!("a server that failed at once is in error, got {status:?}");
    };
    assert!(error.detail().contains("bind lost"), "{error:?}");
}

/// A bind refused because the port is held is told apart from any other
/// refusal.
#[test]
fn a_held_port_is_told_apart_from_other_bind_failures() {
    let held = std::io::Error::from(std::io::ErrorKind::AddrInUse);
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(matches!(ServerError::from_bind("127.0.0.1:1", &held), ServerError::PortInUse { .. }));
    assert!(matches!(
        ServerError::from_bind("127.0.0.1:1", &denied),
        ServerError::BindFailed { .. }
    ));
}

/// Followers hear a server settle in each state: a start, a failure on its
/// own, and a stop. A restart between two starts is not a state they hear.
#[tokio::test]
async fn followers_hear_each_state_the_server_settles_in_and_not_a_restart_between() {
    let controller = binding_controller();
    let mut followed = controller.follow();
    assert_eq!(followed.current(), ServerStatus::Disabled);

    controller.bring_in_line(on(1)).await;
    followed.changed().await.unwrap();
    assert_eq!(followed.current(), ServerStatus::Running { url: "port 1".to_string() });

    controller.bring_in_line(on(2)).await;
    followed.changed().await.unwrap();
    assert_eq!(
        followed.current(),
        ServerStatus::Running { url: "port 2".to_string() },
        "the restart's stop was not published"
    );

    controller.shutdown().await;
    followed.changed().await.unwrap();
    assert_eq!(followed.current(), ServerStatus::Disabled);
}

/// A follower's next status is the one now, then each one it has not been
/// given, and none once the controller is gone.
#[tokio::test]
async fn a_follower_is_given_the_status_now_then_each_other_one() {
    let controller = binding_controller();
    let mut followed = controller.follow();
    assert_eq!(followed.next().await, Some(ServerStatus::Disabled));

    controller.bring_in_line(on(1)).await;
    assert_eq!(followed.next().await, Some(ServerStatus::Running { url: "port 1".to_string() }));

    // The server stops and starts again before the follower asks: it settles
    // back in the status the follower was given, which it is not given again.
    controller.shutdown().await;
    controller.bring_in_line(on(1)).await;
    let (status, _) = tokio::join!(followed.next(), controller.bring_in_line(on(2)));
    assert_eq!(status, Some(ServerStatus::Running { url: "port 2".to_string() }));

    controller.shutdown().await;
    assert_eq!(followed.next().await, Some(ServerStatus::Disabled));
    drop(controller);
    assert_eq!(followed.next().await, None);
}

/// A taken port is tried again until the server binds it. Followers hear that
/// it is taken once, and the status says so through each try.
#[tokio::test(start_paused = true)]
async fn a_taken_port_is_tried_again_until_the_server_binds_it() {
    let built: Arc<OnceLock<ServerController<u16>>> = Arc::default();
    let during = Arc::new(std::sync::Mutex::new(Vec::new()));
    let (watched, seen) = (built.clone(), during.clone());
    let controller =
        ServerController::new("Test", coven::task::HeardBugs::shared(), move |_: u16, stop| {
            let (watched, seen) = (watched.clone(), seen.clone());
            async move {
                let status = watched.get().expect("set below").status().await;
                let binds = {
                    let mut seen = seen.lock().unwrap();
                    seen.push(status);
                    seen.len()
                };
                if binds < 4 {
                    Err(taken())
                } else {
                    Ok(Listening::new("one".to_string(), serving(stop)))
                }
            }
        });
    assert!(built.set(controller.clone()).is_ok());
    let mut followed = controller.follow();
    let still_taken = ServerStatus::Error { error: taken() };

    assert_eq!(controller.bring_in_line(on(1)).await, still_taken);
    followed.changed().await.unwrap();
    assert_eq!(followed.current(), still_taken);
    followed.changed().await.unwrap();
    assert_eq!(followed.current(), ServerStatus::Running { url: "one".to_string() });
    assert_eq!(
        *during.lock().unwrap(),
        [ServerStatus::Disabled, still_taken.clone(), still_taken.clone(), still_taken]
    );
    controller.shutdown().await;
}

#[tokio::test(start_paused = true)]
async fn the_tries_stop_when_something_else_stands_in_the_way() {
    let binds = Arc::default();
    let refused = ServerError::BindFailed { detail: "refused".to_string() };
    let controller = failing_controller(&binds, taken(), refused.clone());

    controller.bring_in_line(on(1)).await;
    tokio::time::sleep(RETRY_EVERY * 5).await;

    assert_eq!(binds.load(Ordering::SeqCst), 2);
    assert_eq!(controller.status().await, ServerStatus::Error { error: refused });
}

#[tokio::test(start_paused = true)]
async fn a_shutdown_ends_the_tries() {
    let binds = Arc::default();
    let controller = failing_controller(&binds, taken(), taken());

    controller.bring_in_line(on(1)).await;
    tokio::time::sleep(RETRY_EVERY * 3 / 2).await;
    assert_eq!(binds.load(Ordering::SeqCst), 2);
    controller.shutdown().await;
    tokio::time::sleep(RETRY_EVERY * 5).await;

    assert_eq!(binds.load(Ordering::SeqCst), 2);
    assert_eq!(controller.status().await, ServerStatus::Disabled);
}

/// A try that panics is reported, and the status says why the server is not
/// running, since nothing tries the port again.
#[tokio::test(start_paused = true)]
async fn a_try_that_panics_is_reported_and_leaves_the_server_in_error() {
    let bugs = coven::task::HeardBugs::shared();
    let binds = AtomicUsize::new(0);
    let controller = ServerController::new("Test", bugs.clone(), move |_: u16, _| {
        let first = binds.fetch_add(1, Ordering::SeqCst) == 0;
        async move {
            assert!(first, "the try broke its guarantee");
            Err(taken())
        }
    });
    let mut followed = controller.follow();

    controller.bring_in_line(on(1)).await;
    followed.changed().await.unwrap();
    assert_eq!(followed.current(), ServerStatus::Error { error: taken() });
    followed.changed().await.unwrap();

    let status = followed.current();
    let ServerStatus::Error { error: ServerError::ServerFailed { detail } } = &status else {
        panic!("a server whose tries panicked is in error, got {status:?}");
    };
    assert!(detail.contains("the try broke its guarantee"), "{detail}");
    let reported = bugs.take();
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(reported[0].operation, "try a taken server port again");
}
