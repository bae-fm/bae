use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    configure_diagnostics, init_app_on_fixture, BridgeAppDir, BridgeBugReporter,
    BridgeDiagnosticsConfig, BridgeHost, BridgeLibraryOpening, BridgeLibrarySetup,
};

struct LaunchLog(Mutex<File>);

impl BridgeBugReporter for LaunchLog {
    fn report(&self, operation: String, detail: String) {
        if let Err(error) = writeln!(self.0.lock().unwrap(), "{operation}: {detail}") {
            eprintln!("Could not write the fixture log: {error}");
        }
    }
}

/// A private fixture and an in-memory keyring for one smoke test.
pub struct RealLibraryFixture {
    directory: tempfile::TempDir,
    pub host: Arc<BridgeHost>,
}

impl RealLibraryFixture {
    pub const PROFILE: &str = "Fixture creator";

    #[expect(
        clippy::disallowed_methods,
        reason = "The fixture input and log are in a private test directory outside the library"
    )]
    pub async fn empty() -> gpui::Result<Self> {
        let directory = tempfile::tempdir()?;
        let fixture = directory.path().join("library.json");
        fs::write(&fixture, r#"{"albums":[],"watched_folders":[],"playlists":[],"works":[]}"#)?;
        let log = File::create(directory.path().join("bridge.log"))?;
        let diagnostics = configure_diagnostics(
            BridgeDiagnosticsConfig::Disabled,
            Box::new(LaunchLog(Mutex::new(log))),
        );
        let host = BridgeHost::with_test_keyring(diagnostics, BridgeAppDir::temporary()?)?;
        let result: gpui::Result<()> = async {
            let prepared = host
                .clone()
                .create_library(
                    Some("Smoke library".into()),
                    Self::PROFILE.into(),
                    "Smoke device".into(),
                    BridgeLibrarySetup::new(host.clone()),
                )
                .await?;
            let id = prepared.library_id();
            drop(prepared);
            let seeded = init_app_on_fixture(
                id,
                false,
                fixture.to_str().expect("the fixture path uses Unicode").into(),
                host.clone(),
                BridgeLibraryOpening::new(host.clone()),
            )?;
            seeded.close_library(None)?;
            Ok(())
        }
        .await;
        result.map_err(|error| {
            std::io::Error::other(format!(
                "Prepare the empty library: {error:#}\n{}",
                log_tail(directory.path())
            ))
        })?;
        Ok(Self { directory, host })
    }

    pub fn log_tail(&self) -> String {
        log_tail(self.directory.path())
    }
}

#[expect(clippy::disallowed_methods, reason = "Read the log outside the test library")]
fn log_tail(directory: &Path) -> String {
    match fs::read_to_string(directory.join("bridge.log")) {
        Ok(log) => {
            let lines: Vec<_> = log.lines().collect();
            lines[lines.len().saturating_sub(20)..].join("\n")
        }
        Err(error) => format!("Could not read the fixture log: {error}"),
    }
}
