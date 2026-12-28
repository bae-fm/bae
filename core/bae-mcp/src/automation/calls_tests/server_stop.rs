//! The MCP server's stop, over a real connection.

use super::*;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use bae_util::test_ports::ReservedPort;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const TOKEN: &str = "test-token";

/// Post the JSON-RPC `message` to the server on `port`, in the MCP session
/// `session`, and answer with the connection and the head of the answer.
async fn post(port: u16, session: Option<&str>, message: Value) -> (TcpStream, String) {
    let body = message.to_string();
    let session = session.map_or_else(String::new, |id| format!("Mcp-Session-Id: {id}\r\n"));
    let request = format!(
        "POST /mcp HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {TOKEN}\r\n\
         Content-Type: application/json\r\nAccept: application/json, text/event-stream\r\n\
         {session}Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut connection = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    connection.write_all(request.as_bytes()).await.unwrap();
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        tokio::time::timeout(HANG_GUARD, connection.read_exact(&mut byte))
            .await
            .expect("the server answers")
            .expect("the server sends its answer's head");
        head.push(byte[0]);
    }
    (connection, String::from_utf8(head).expect("the head is text"))
}

/// A stop of the server waits for no catalog's answer to a tool call: it
/// gives the call up, which is gone when the stop returns.
#[test]
fn a_stop_gives_up_a_tool_call_waiting_on_its_catalog() {
    // The stack the app gives its runtime's threads, which a debug build's
    // tool call needs.
    tokio::runtime::Builder::new_multi_thread()
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap()
        .block_on(stop_during_a_tool_call());
}

async fn stop_during_a_tool_call() {
    let host = FakeHost::start().await;
    host.hold("/release");
    let http = bae_util::http::Http::for_test().serve("musicbrainz.org", host.base_url());
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::over(http.clone());
    let tmp = bae_util::test_files::TestFolder::new();
    let library =
        bae_app_base::test_libraries::open_test_library_with(tmp.path(), fakes.providers(), http)
            .await;
    let open = bae_app_base::test_libraries::start_services(&library)
        .await
        .expect("the test library's services start");
    let server = crate::McpServerController::new(
        tools_over(&open),
        Arc::new(|| Box::pin(async { Ok(TOKEN.to_string()) })),
        bae_diagnostics::Diagnostics::noop(),
    );
    let reserved = ReservedPort::reserve();
    let port = reserved.number();
    server.apply_config(bae_preferences::McpConfig { enabled: true, port }).await;

    let initialize = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "1"},
        },
    });
    let (_initialized, head) = post(port, None, initialize).await;
    let session = head
        .lines()
        .find_map(|line| {
            line.to_ascii_lowercase().strip_prefix("mcp-session-id: ").map(String::from)
        })
        .unwrap_or_else(|| panic!("the server names the session: {head}"));
    let ready = serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    post(port, Some(&session), ready).await;
    let search = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": AutomationTool::ImportSearch.name(),
            "arguments": {
                "kind": "general",
                "artist": "Artist Name",
                "album": "Album Title",
                "source": "music_brainz",
            },
        },
    });
    let (_calling, _) = post(port, Some(&session), search).await;
    host.wait_for_request("/release", 1).await;

    tokio::time::timeout(HANG_GUARD, server.shutdown()).await.expect("the server stops");

    host.wait_for_abandoned("/release", 1).await;
}
