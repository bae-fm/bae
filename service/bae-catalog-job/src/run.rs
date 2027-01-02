//! A run of the job: an update of each catalog, one after the other, each in a
//! process of its own. A build takes most of the container's memory, which the
//! end of its process gives back, and an update that the system ends leaves the
//! other to go on.

use crate::worker::{Failed, Worker};
use crate::{files, CatalogName, UpdateError};
use coven::Clock;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::process::Command;
use tokio::sync::Notify;

/// How long the run waits before it stores its log again: Cloudflare's storage
/// takes one write of an object each second.
const BETWEEN_LOGS: Duration = Duration::from_secs(5);

/// The lines that the run and its updates log.
#[derive(Clone, Default)]
pub struct Log(Arc<Lines>);

#[derive(Default)]
struct Lines {
    text: Mutex<Vec<u8>>,
    grew: Notify,
    /// Told once the last line is there.
    ended: Notify,
}

impl Log {
    fn text(&self) -> MutexGuard<'_, Vec<u8>> {
        // Nothing panics while the lock is held: it guards copies of bytes.
        self.0.text.lock().expect("the log's lock is poisoned")
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.text().extend_from_slice(bytes);
        self.0.grew.notify_one();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Store the log whenever it has grown, and once more when it has ended. Gives
/// how the last write went, which has the whole log.
async fn keep(log: &Log, worker: &Worker, clock: &dyn Clock) -> Result<(), UpdateError> {
    loop {
        let ended = tokio::select! {
            biased;
            () = log.0.ended.notified() => true,
            () = log.0.grew.notified() => false,
        };
        let text = log.text().clone();
        let kept = worker.keep_log(&text).await;
        if ended {
            return kept;
        }
        if let Err(error) = kept {
            tracing::warn!("{error}");
        }
        clock.wait_out(BETWEEN_LOGS).await;
    }
}

/// Update `catalog` with `command`, whose output is its log and whose errors
/// say why it failed. Gives what the email about the run says of a failure.
async fn update(catalog: CatalogName, mut command: Command, log: &Log) -> Option<Failed> {
    let ended = async {
        let mut process = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let output = process.stdout.take().expect("the output is piped");
        let mut errors = process.stderr.take().expect("the errors are piped");
        let lines = async {
            let mut lines = BufReader::new(output).split(b'\n');
            while let Some(mut line) = lines.next_segment().await? {
                line.push(b'\n');
                log.clone().write_all(&line)?;
            }
            Ok(())
        };
        let mut said = Vec::new();
        tokio::try_join!(lines, errors.read_to_end(&mut said))?;
        Ok::<_, std::io::Error>((process.wait().await?, said))
    };
    let text = match ended.await {
        Ok((status, _)) if status.success() => return None,
        // The status with which the update ends once it has said why it failed.
        Ok((status, said)) if status.code() == Some(1) => {
            String::from_utf8_lossy(&said).trim().to_string()
        }
        Ok((status, said)) => format!(
            "The update ended with {status} before it said what it left. The service is on the \
             version it had or on the new one, and the next run removes what this one left. The \
             update's errors: \"{}\".",
            String::from_utf8_lossy(&said).trim()
        ),
        Err(error) => format!("The update couldn't run: {error}."),
    };
    let name = match catalog {
        CatalogName::MusicBrainz => "MusicBrainz",
        CatalogName::Discogs => "Discogs",
    };
    tracing::error!(catalog = catalog.as_str(), "the update failed: {text}");
    Some(Failed { title: format!("The update of {name} failed"), text })
}

/// Update each catalog with the command that `command` gives for it, which works
/// in the catalog's folder of `work`. Keep the log, and tell the Worker how the
/// run ended.
pub async fn run(
    worker: &Worker,
    clock: &dyn Clock,
    log: &Log,
    work: &Path,
    command: impl Fn(CatalogName) -> Command,
) -> Result<(), UpdateError> {
    let updates = async {
        let mut failures = Vec::new();
        for catalog in CatalogName::ALL {
            let started = clock.elapsed();
            tracing::info!(catalog = catalog.as_str(), "updating");
            failures.extend(update(catalog, command(catalog), log).await);
            let seconds = (clock.elapsed() - started).as_secs();
            tracing::info!(catalog = catalog.as_str(), seconds, "the update ended");
            // An update that the system ended leaves its files, and the next
            // one needs the disk.
            if let Err(error) = files::remove(&work.join(catalog.as_str())) {
                tracing::error!(catalog = catalog.as_str(), "removing its files: {error}");
            }
        }
        log.0.ended.notify_one();
        failures
    };
    let (failures, kept) = tokio::join!(updates, keep(log, worker, clock));
    // A run whose log can't be stored still says what failed in it.
    worker.end(&failures).await?;
    kept
}
