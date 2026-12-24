//! Libraries whose Automation pane shots draw.

use bae_gpui_bae_kit::{BridgeMcpConfig, BridgeServerError, BridgeServerStatus};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

/// A library whose MCP server is on at its default port, where it says `status`.
fn serving(status: BridgeServerStatus) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    let config = library.config.as_mut().expect("the fake library has a config");
    config.mcp = BridgeMcpConfig { enabled: true, port: 47777 };
    library.servers.publish_mcp_status(status);
    FakeBridgeHost::with_library(library)
}

pub fn running() -> FakeBridgeHost {
    serving(BridgeServerStatus::Running { url: "http://127.0.0.1:47777/mcp".into() })
}

pub fn start_failed() -> FakeBridgeHost {
    serving(BridgeServerStatus::Error {
        error: BridgeServerError::BindFailed { detail: "Permission denied".into() },
    })
}
