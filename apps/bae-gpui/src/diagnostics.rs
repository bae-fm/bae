//! Diagnostics for the desktop process.

use std::{backtrace::Backtrace, error::Error};

use bae_gpui_bae_kit::{
    BridgeAppDiagnosticMetadata, BridgeBugReporter, BridgeDatadogDiagnosticsConfig,
    BridgeDiagnosticsConfig,
};

#[derive(Clone, Copy)]
struct BuildInfo {
    edition: Option<&'static str>,
    release_kind: Option<&'static str>,
    version: Option<&'static str>,
    git_commit: Option<&'static str>,
    environment: Option<&'static str>,
    datadog_site: Option<&'static str>,
    client_token: Option<&'static str>,
}

impl BuildInfo {
    const COMPILED: Self = Self {
        edition: option_env!("BAE_EDITION"),
        release_kind: option_env!("BAE_RELEASE_KIND"),
        version: option_env!("BAE_VERSION"),
        git_commit: option_env!("BAE_GIT_COMMIT"),
        environment: option_env!("BAE_ENVIRONMENT"),
        datadog_site: option_env!("BAE_DATADOG_SITE"),
        client_token: option_env!("BAE_DATADOG_CLIENT_TOKEN"),
    };

    fn diagnostics_config(self, source: &str) -> Result<BridgeDiagnosticsConfig, &'static str> {
        if self.release_kind != Some("production") || !matches!(source, "windows" | "linux") {
            return Ok(BridgeDiagnosticsConfig::Disabled);
        }
        let edition = required(self.edition, "BAE_EDITION")?;
        if edition != "bae" {
            return Ok(BridgeDiagnosticsConfig::Disabled);
        }

        Ok(BridgeDiagnosticsConfig::Enabled {
            config: BridgeDatadogDiagnosticsConfig {
                datadog_site: required(self.datadog_site, "BAE_DATADOG_SITE")?,
                client_token: required(self.client_token, "BAE_DATADOG_CLIENT_TOKEN")?,
                source: source.to_owned(),
                app: BridgeAppDiagnosticMetadata {
                    service: "bae".to_owned(),
                    environment: required(self.environment, "BAE_ENVIRONMENT")?,
                    app_version: required(self.version, "BAE_VERSION")?,
                    edition,
                    git_commit: required(self.git_commit, "BAE_GIT_COMMIT")?,
                },
            },
        })
    }
}

fn required(value: Option<&'static str>, field: &'static str) -> Result<String, &'static str> {
    value.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned).ok_or(field)
}

/// Keep bug reports in the local log written by the core and panic hook.
pub struct LocalBugReporter;

impl BridgeBugReporter for LocalBugReporter {
    fn report(&self, _operation: String, _detail: String) {
        // Core logs the operation and local detail before it calls this reporter.
    }
}

/// Read the telemetry configuration and name a missing field for the local log.
pub fn launch_diagnostics_config() -> (BridgeDiagnosticsConfig, Option<&'static str>) {
    match BuildInfo::COMPILED.diagnostics_config(std::env::consts::OS) {
        Ok(config) => (config, None),
        Err(field) => (BridgeDiagnosticsConfig::Disabled, Some(field)),
    }
}

/// Log startup after installing the bridge's platform and terminal sinks.
pub fn log_startup(missing_field: Option<&str>) {
    if let Some(field) = missing_field {
        tracing::error!(target: "bae_gpui", field, "Telemetry configuration is missing a field");
    }
    tracing::info!(target: "bae_gpui", "Starting bae");
}

/// Log a desktop operation's failure with its causes and stack.
pub fn log_failure(operation: &str, error: &(dyn Error + 'static)) {
    use std::fmt::Write as _;

    let mut detail = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        write!(detail, "\nCaused by: {cause}").expect("format a cause into the log detail");
        source = cause.source();
    }
    let backtrace = Backtrace::force_capture();
    tracing::error!(target: "bae_gpui", operation, %detail, %backtrace, "Operation failed");
}

#[cfg(test)]
#[path = "diagnostics_tests.rs"]
mod tests;
