use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    configure_rust_diagnostics, BridgeAppDir, BridgeCancellation, BridgeDiagnosticsConfig,
    BridgeHost, BridgeLibraryLoading, BridgeStartupAnswer, BridgeTestLaunch, BridgeTestLibrary,
    BugReporter, ErrorFields, PanicDetails,
};

struct LaunchLog(Mutex<File>);

impl BugReporter for LaunchLog {
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        let fields: String =
            fields.iter().map(|(name, value)| format!(" {name}={value}")).collect();
        if let Err(error) = writeln!(self.0.lock().unwrap(), "{operation}: {detail}{fields}") {
            eprintln!("Could not write the fixture log: {error}");
        }
    }

    // The log stays on this machine, so it takes an error's and a panic's own text.
    fn report_private(&self, operation: &'static str, detail: &str, fields: &ErrorFields) {
        self.report(operation, detail, fields);
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        let detail = format!("{}\n{}", panic.local_detail, panic.stack);
        self.report(operation, &detail, &ErrorFields::default());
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
            host.set_test_launch(BridgeTestLaunch {
                first_library: BridgeTestLibrary {
                    name: Some("Smoke library".into()),
                    creator_name: Self::PROFILE.into(),
                    device_name: "Smoke device".into(),
                },
                fixture_path: Some(fixture.to_str().expect("the fixture path uses Unicode").into()),
            });
            let loading = BridgeLibraryLoading::new(host.clone());
            let started = host.clone().start_app(false, loading, BridgeCancellation::new()).await?;
            let (id, opened) = match started.answer {
                BridgeStartupAnswer::Opened { library_id, opened } => (library_id, opened),
                BridgeStartupAnswer::NotOpened { error, .. } => return Err(error.into()),
                _ => unreachable!("the launch made the library that it opens"),
            };
            opened.library.close_library(None)?;
            Ok(id)
        }
        .await;
        let library_id = result.map_err(|error| {
            std::io::Error::other(format!(
                "Prepare the fixture library: {error:#}\n{}",
                read_log(directory.path())
            ))
        })?;
        Ok(Self { directory, host, library_id })
    }

    /// What the fixture's host reported.
    pub fn log(&self) -> String {
        read_log(self.directory.path())
    }
}

/// A test that fails while it has a fixture prints what the fixture's host reported, such as a
/// test whose wait for the screen ran out of time.
impl Drop for RealLibraryFixture {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("{}", self.log());
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "Read the log outside the test library")]
fn read_log(directory: &Path) -> String {
    fs::read_to_string(directory.join("bridge.log"))
        .unwrap_or_else(|error| format!("Could not read the fixture log: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the fixture's log says after `report` reports to it.
    #[expect(
        clippy::disallowed_methods,
        reason = "The log is in a private test directory outside the library"
    )]
    fn logged(report: impl FnOnce(&LaunchLog)) -> String {
        let directory = tempfile::tempdir().unwrap();
        let file = File::create(directory.path().join("bridge.log")).unwrap();
        report(&LaunchLog(Mutex::new(file)));
        read_log(directory.path())
    }

    #[test]
    fn a_private_reports_error_is_in_the_log() {
        let mut fields = ErrorFields::default();
        fields.set("system_error", &28);

        let log = logged(|log| log.report_private("Read the library", "the error's text", &fields));

        assert_eq!(log, "Read the library: the error's text system_error=28\n");
    }

    #[test]
    fn a_panics_message_and_stack_are_in_the_log() {
        let log = logged(|log| {
            log.report_panic(
                "Read the library",
                PanicDetails {
                    local_detail: "Read the library panicked: the message (at read.rs:1:2)",
                    location: Some(("read.rs", 1, 2)),
                    stack: "0: inner_frame\n1: outer_frame",
                    addresses: &[],
                },
            )
        });

        assert_eq!(
            log,
            "Read the library: Read the library panicked: the message (at read.rs:1:2)\n\
             0: inner_frame\n1: outer_frame\n"
        );
    }
}
