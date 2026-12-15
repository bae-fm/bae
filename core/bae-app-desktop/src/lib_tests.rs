use std::sync::Mutex;

use super::*;

/// A server whose port is taken leaves the library open, and its status says
/// why it isn't running.
#[test]
fn a_server_that_cannot_start_leaves_the_library_open() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    let occupied = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = occupied.local_addr().unwrap().port();
    runtime
        .block_on(
            library
                .preferences()
                .set_mcp_config(bae_preferences::McpConfig { enabled: true, port }),
        )
        .unwrap();

    let desktop =
        DesktopLibrary::start(library, &runtime, Diagnostics::noop()).expect("the library opens");

    runtime.block_on(async {
        assert!(matches!(
            desktop.servers().mcp_server_status().await,
            ServerStatus::Error { error: ServerError::PortInUse { .. } }
        ));
        desktop.library().manager().preferences().await.expect("the library still reads");
        desktop.close_reporting(&|_| ()).await.unwrap();
    });
}

/// Closing stops the servers first, then closes the library.
#[test]
fn closing_stops_the_servers_before_the_library() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    let desktop =
        DesktopLibrary::start(library, &runtime, Diagnostics::noop()).expect("the library opens");
    let steps = Mutex::new(Vec::new());

    runtime.block_on(desktop.close_reporting(&|step| steps.lock().unwrap().push(step))).unwrap();

    assert_eq!(
        steps.lock().unwrap()[..2],
        [ClosingStep::StoppingServers, ClosingStep::StoppingPlayback]
    );
}
