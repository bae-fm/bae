use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    configure_rust_diagnostics, init_app_on_fixture, BridgeAppDir, BridgeDiagnosticsConfig,
    BridgeHost, BridgeLibraryOpening, BridgeLibrarySetup, BugReporter, PanicDetails,
};

struct LaunchLog(Mutex<File>);

impl BugReporter for LaunchLog {
    fn report(&self, operation: &str, detail: &str) {
        if let Err(error) = writeln!(self.0.lock().unwrap(), "{operation}: {detail}") {
            eprintln!("Could not write the fixture log: {error}");
        }
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description());
    }
}

/// A private fixture and an in-memory keyring for one smoke test.
pub struct RealLibraryFixture {
    directory: tempfile::TempDir,
    pub host: Arc<BridgeHost>,
    /// The fixture's library, which is closed.
    pub library_id: String,
}

impl RealLibraryFixture {
    pub const PROFILE: &str = "Fixture creator";

    /// A library with no albums.
    pub async fn empty() -> gpui::Result<Self> {
        Self::seeded("").await
    }

    /// A library of six albums, "Album 00" to "Album 05", each added after the
    /// one before it. Each album has one track, named after it: "Album 00 Track 1".
    pub async fn six_albums() -> gpui::Result<Self> {
        let albums: Vec<_> = (0..6)
            .map(|number| {
                format!(
                    r#"{{"title":"Album {number:02}","artists":["Artist"],"tracks":["Album {number:02} Track 1"]}}"#
                )
            })
            .collect();
        Self::seeded(&albums.join(",")).await
    }

    /// A library of `albums`, the JSON objects of a fixture file's album list.
    #[expect(
        clippy::disallowed_methods,
        reason = "The fixture input and log are in a private test directory outside the library"
    )]
    async fn seeded(albums: &str) -> gpui::Result<Self> {
        let directory = tempfile::tempdir()?;
        let fixture = directory.path().join("library.json");
        fs::write(
            &fixture,
            format!(
                r#"{{"albums":[{albums}],"watched_folders":[],"playlists":[],"works":[],"track_seconds":60}}"#
            ),
        )?;
        let log = File::create(directory.path().join("bridge.log"))?;
        let diagnostics = configure_rust_diagnostics(
            BridgeDiagnosticsConfig::Disabled,
            Arc::new(LaunchLog(Mutex::new(log))),
        );
        let host =
            BridgeHost::with_test_keyring_and_no_speaker(diagnostics, BridgeAppDir::temporary()?)?;
        let result: gpui::Result<String> = async {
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
                id.clone(),
                false,
                fixture.to_str().expect("the fixture path uses Unicode").into(),
                host.clone(),
                BridgeLibraryOpening::new(host.clone()),
            )?;
            seeded.close_library(None)?;
            Ok(id)
        }
        .await;
        let library_id = result.map_err(|error| {
            std::io::Error::other(format!(
                "Prepare the fixture library: {error:#}\n{}",
                log_tail(directory.path())
            ))
        })?;
        Ok(Self { directory, host, library_id })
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
