use std::sync::Mutex;

use super::*;
use bae_util::test_ports::ReservedPort;

/// The servers of the desktop over `library`, whose files are in `folder`, on
/// a network with nothing on it.
fn started(
    library: OpenLibrary,
    folder: &bae_util::test_files::TestFolder,
    runtime: &tokio::runtime::Runtime,
) -> DesktopLibrary {
    DesktopLibrary::start(
        library,
        &bae_app_dir::AppDir::at(folder.path()).unwrap(),
        bae_own_computer::LocalNetwork::empty(Diagnostics::noop()),
        false,
        runtime,
        Diagnostics::noop(),
    )
    .expect("the library opens")
}

/// A server whose port is taken leaves the library open, and its status says
/// why it isn't running.
#[test]
fn a_server_that_cannot_start_leaves_the_library_open() {
    let (runtime, library, tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    let occupied = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = occupied.local_addr().unwrap().port();
    runtime
        .block_on(
            library
                .preferences()
                .set_mcp_config(bae_preferences::McpConfig { enabled: true, port }),
        )
        .unwrap();

    let desktop = started(library, &tmp, &runtime);

    runtime.block_on(async {
        assert!(matches!(
            desktop.servers().subscribe_mcp_server_status().next().await.unwrap(),
            ServerStatus::Error { error: ServerError::PortInUse { .. } }
        ));
        desktop.library().manager().preferences().await.expect("the library still reads");
        desktop.close_reporting(&|_| ()).await.unwrap();
    });
}

/// A switch between libraries opens the next one while the current one stays
/// open. With one MCP port between them, the next library's server finds the
/// port held, and starts once the current library closes.
#[test]
fn the_mcp_server_of_the_library_switched_to_starts_once_the_port_is_free() {
    let (current_runtime, current, current_folder) =
        bae_app_base::test_libraries::runtime_with_open_library();
    let (next_runtime, next, next_folder) =
        bae_app_base::test_libraries::runtime_with_open_library();
    let reserved = ReservedPort::reserve();
    let mcp = bae_preferences::McpConfig { enabled: true, port: reserved.number() };
    current_runtime.block_on(current.preferences().set_mcp_config(mcp)).unwrap();
    next_runtime.block_on(next.preferences().set_mcp_config(mcp)).unwrap();

    let current = started(current, &current_folder, &current_runtime);
    let next = started(next, &next_folder, &next_runtime);
    let status = next.servers().subscribe_mcp_server_status();
    assert!(matches!(
        next_runtime.block_on(status.next()).unwrap(),
        ServerStatus::Error { error: ServerError::PortInUse { .. } }
    ));

    current_runtime.block_on(current.close_reporting(&|_| ())).unwrap();

    next_runtime.block_on(async {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            while !matches!(
                status.next().await.expect("the server's status is still followed"),
                ServerStatus::Running { .. }
            ) {}
        })
        .await
        .expect("the next library's server starts once its port is free");
        next.close_reporting(&|_| ()).await.unwrap();
    });
}

/// Closing stops the servers first, then closes the library.
#[test]
fn closing_stops_the_servers_before_the_library() {
    let (runtime, library, tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    let desktop = started(library, &tmp, &runtime);
    let steps = Mutex::new(Vec::new());

    runtime.block_on(desktop.close_reporting(&|step| steps.lock().unwrap().push(step))).unwrap();

    assert_eq!(
        steps.lock().unwrap()[..2],
        [ClosingStep::StoppingServers, ClosingStep::StoppingPlayback]
    );
}
