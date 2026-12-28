#[macro_use]
extern crate bae_mirror;

mod automation;
mod reads;

pub use automation::{Automation, AutomationError, AutomationTool};
use axum::body::Body;
use axum::extract::State;
use axum::http::header::{AUTHORIZATION, WWW_AUTHENTICATE};
use axum::http::{Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};

use bae_diagnostics::Diagnostics;
use bae_util::server::{
    Listening, ServerController, ServerError, ServerStatus, ServerWatch, Wanted,
};
use bae_util::serving::serve_until;
use bae_util::task_failure::caught;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use rmcp::{ErrorData, ServerHandler};
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::warn;

/// Reads the MCP bearer token from the keychain. Async, because a keychain read
/// can wait on the system and the server asks on every request.
type McpTokenProvider = dyn Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send>>
    + Send
    + Sync;

#[derive(Clone)]
pub struct McpServerController {
    server: ServerController<u16>,
}

impl McpServerController {
    pub fn new(
        automation: Automation,
        token_provider: Arc<McpTokenProvider>,
        diagnostics: Diagnostics,
    ) -> Self {
        let bugs = diagnostics.bug_sink();
        Self {
            server: ServerController::new("MCP", bugs, move |port, cancellation| {
                listen(
                    automation.clone(),
                    token_provider.clone(),
                    diagnostics.clone(),
                    port,
                    cancellation,
                )
            }),
        }
    }

    /// Follow `config`: the server starts, moves or stops to match, and one
    /// whose port another program holds starts once that program lets go.
    pub async fn apply_config(&self, config: bae_preferences::McpConfig) -> ServerStatus {
        self.server.bring_in_line(move || std::future::ready(wanted(&config))).await
    }

    /// The person's settings couldn't be read, so whether to serve is unknown:
    /// the server stops, and Settings shows why.
    pub async fn settings_unreadable(&self, detail: String) -> ServerStatus {
        self.server
            .bring_in_line(move || {
                let error = ServerError::InvalidConfig { detail: detail.clone() };
                std::future::ready(Wanted::Blocked(error))
            })
            .await
    }

    /// A watch on the server's status: now, then each time it settles in
    /// another, which is a start, a stop, and the server failing on its own.
    pub fn follow(&self) -> ServerWatch {
        self.server.follow()
    }

    pub async fn shutdown(&self) {
        self.server.shutdown().await;
    }
}

/// What `config` asks of the server.
fn wanted(config: &bae_preferences::McpConfig) -> Wanted<u16> {
    if !config.enabled {
        Wanted::Off
    } else if let Err(error) = config.validate() {
        Wanted::Blocked(ServerError::InvalidConfig { detail: error.to_string() })
    } else {
        Wanted::Serving(config.port)
    }
}

/// Bind the server on `port` of this machine, to serve until `cancellation`.
async fn listen(
    automation: Automation,
    token_provider: Arc<McpTokenProvider>,
    diagnostics: Diagnostics,
    port: u16,
    cancellation: CancellationToken,
) -> Result<Listening, ServerError> {
    // The port first: while another program holds it the server is tried again
    // and again, and no try reads the keychain.
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| ServerError::from_bind(format!("127.0.0.1:{port}"), &e))?;
    token_provider.as_ref()()
        .await
        .map_err(|detail| ServerError::CredentialUnavailable { detail })?;

    let calls = ToolCalls { stop: cancellation.clone(), running: TaskTracker::new() };
    let served_calls = calls.clone();
    let tool_diagnostics = diagnostics.clone();
    let service: StreamableHttpService<BaeMcpServer, LocalSessionManager> =
        StreamableHttpService::new(
            move || {
                Ok(BaeMcpServer::new(
                    automation.clone(),
                    tool_diagnostics.clone(),
                    served_calls.clone(),
                ))
            },
            Default::default(),
            StreamableHttpServerConfig::default()
                .with_sse_keep_alive(None)
                .with_cancellation_token(cancellation.child_token()),
        );
    let router = axum::Router::new()
        .nest_service("/mcp", service)
        .layer(middleware::from_fn_with_state(AuthState { token_provider }, bearer_auth))
        .layer(middleware::from_fn_with_state(diagnostics, answer_panics));
    Ok(Listening::new(format!("http://127.0.0.1:{port}/mcp"), async move {
        let served = serve_until(listener, router, cancellation).await;
        calls.running.close();
        calls.running.wait().await;
        served
    }))
}

/// The tool calls of one run of the server. rmcp runs each on a task of its
/// own, which the server's stop neither ends nor waits for, so each watches
/// the stop here and is counted until it is gone.
#[derive(Clone)]
struct ToolCalls {
    stop: CancellationToken,
    running: TaskTracker,
}

impl ToolCalls {
    /// The answer `answering` gives, unless the server stops first, which
    /// drops it: a write it asked for runs to its end on its own.
    async fn answer(
        &self,
        answering: impl std::future::Future<Output = Result<CallToolResponse, ErrorData>>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.running
            .track_future(self.stop.run_until_cancelled(answering))
            .await
            .unwrap_or_else(|| Err(ErrorData::internal_error("the server stopped", None)))
    }
}

/// Answer a request whose handling panicked with an internal error: the
/// server goes on serving the next request. The panic hook reported the
/// panic.
async fn answer_panics(
    State(diagnostics): State<Diagnostics>,
    request: Request<Body>,
    next: Next,
) -> Response {
    match caught("answer an MCP request", next.run(request)).await {
        Ok(response) => response,
        Err(bug) => (StatusCode::INTERNAL_SERVER_ERROR, diagnostics.panicked(bug).to_string())
            .into_response(),
    }
}

#[derive(Clone)]
struct AuthState {
    token_provider: Arc<McpTokenProvider>,
}

async fn bearer_auth(
    State(state): State<AuthState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let expected = match state.token_provider.as_ref()().await {
        Ok(token) => format!("Bearer {token}"),
        Err(e) => {
            return (StatusCode::SERVICE_UNAVAILABLE, e).into_response();
        }
    };
    let authorized = match request.headers().get(AUTHORIZATION) {
        Some(value) => match value.to_str() {
            Ok(value) => value == expected,
            Err(error) => {
                warn!("invalid MCP Authorization header: {error}");
                false
            }
        },
        None => false,
    };
    if !authorized {
        return (
            StatusCode::UNAUTHORIZED,
            [(WWW_AUTHENTICATE, "Bearer")],
            "missing or invalid bearer token",
        )
            .into_response();
    }
    next.run(request).await
}

#[derive(Clone)]
struct BaeMcpServer {
    automation: Automation,
    /// Where a panic in a tool call is reported.
    diagnostics: Diagnostics,
    calls: ToolCalls,
}

impl BaeMcpServer {
    fn new(automation: Automation, diagnostics: Diagnostics, calls: ToolCalls) -> Self {
        Self { automation, diagnostics, calls }
    }

    /// Answer `request` with the automation tool it names.
    async fn answer_tool_call(
        &self,
        request: CallToolRequestParams,
    ) -> Result<CallToolResponse, ErrorData> {
        let Some(tool) = AutomationTool::from_name(&request.name) else {
            return Err(ErrorData::invalid_params("tool not found", None));
        };
        let args = match request.arguments {
            Some(arguments) => Value::Object(arguments),
            None if tool.accepts_missing_arguments() => Value::Null,
            None => {
                return Ok(CallToolResult::structured_error(automation_error_value(
                    AutomationError::validation(format!(
                        "tool '{}' requires arguments",
                        tool.name()
                    )),
                )?)
                .into());
            }
        };
        let result = match self.automation.call_tool(tool, args).await {
            Ok(value) => CallToolResult::structured(value),
            Err(error) => CallToolResult::structured_error(automation_error_value(error)?),
        };
        Ok(result.into())
    }
}

/// The answer `answering` gives a tool call, or, when it panics, an internal
/// error; the panic hook reported the panic. rmcp runs each call on a task of
/// its own and drops the task's handle, so a panic there reaches neither the
/// request [`answer_panics`] waits on nor any other catch: this is the one
/// place that can answer the call.
async fn answer_or_fail(
    diagnostics: &Diagnostics,
    answering: impl std::future::Future<Output = Result<CallToolResponse, ErrorData>>,
) -> Result<CallToolResponse, ErrorData> {
    match caught("answer an MCP tool call", answering).await {
        Ok(answer) => answer,
        Err(bug) => Err(ErrorData::internal_error(diagnostics.panicked(bug).to_string(), None)),
    }
}

impl ServerHandler for BaeMcpServer {
    fn get_info(&self) -> ServerConfig {
        mcp_server_info()
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let answering = answer_or_fail(&self.diagnostics, self.answer_tool_call(request));
        self.calls.answer(answering).await
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(AutomationTool::all().map(mcp_tool).collect()))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        AutomationTool::from_name(name).map(mcp_tool)
    }
}

fn mcp_tool(tool: AutomationTool) -> Tool {
    Tool::new(tool.name(), tool.description(), tool.input_schema())
}

fn mcp_server_info() -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
}

fn automation_error_value(error: AutomationError) -> Result<Value, ErrorData> {
    serde_json::to_value(error).map_err(|e| {
        ErrorData::internal_error(format!("failed to serialize tool error: {e}"), None)
    })
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
