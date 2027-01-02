//! The job that updates the catalog service's data, as its container runs it:
//! `catalog-job run [again]`. With `again` each catalog's newest dump is built
//! although the service has it. The run starts `catalog-job <catalog> [again]`
//! for each catalog.

use bae_catalog_job::{most_memory, CatalogName, Config, Known, Log, Outcome, Sources, Worker};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "usage: catalog-job <run|musicbrainz|discogs> [again]";

/// The Worker's address, which its container alone reaches
/// (bae-catalog-job/worker.js).
const WORKER: &str = "http://catalog.worker/";

/// Where the updates download and build.
const WORK: &str = "/work";

/// What a run asks of this program.
enum Asked {
    Run,
    Update(CatalogName),
}

#[tokio::main]
async fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let asked = arguments.next().and_then(|asked| match asked.as_str() {
        "run" => Some(Asked::Run),
        catalog => CatalogName::parse(catalog).map(Asked::Update),
    });
    let again = arguments.next();
    let ended = match (asked, again.as_deref(), arguments.next()) {
        (Some(Asked::Run), None | Some("again"), None) => run(again).await,
        (Some(Asked::Update(catalog)), None | Some("again"), None) => {
            update(catalog, again.is_some()).await
        }
        _ => Err(USAGE.to_string()),
    };
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            // The run reads an update's errors as what its email says.
            match writeln!(std::io::stderr(), "{why}") {
                Ok(()) => ExitCode::FAILURE,
                Err(_) => ExitCode::from(2),
            }
        }
    }
}

async fn run(again: Option<String>) -> Result<(), String> {
    let log = Log::default();
    let lines = log.clone();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("info"))
        .with_ansi(false)
        .with_writer(move || lines.clone())
        .init();
    let clock = Arc::new(coven::SystemClock);
    let worker = Worker::new(WORKER, clock.clone()).map_err(|error| error.to_string())?;
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    bae_catalog_job::run(&worker, clock.as_ref(), &log, Path::new(WORK), |catalog| {
        let mut command = tokio::process::Command::new(&program);
        command.arg(catalog.as_str()).args(&again);
        command
    })
    .await
    .map_err(|error| error.to_string())
}

async fn update(catalog: CatalogName, again: bool) -> Result<(), String> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("info"))
        .with_ansi(false)
        .init();
    let setting =
        |name: &str| std::env::var(name).map_err(|error| format!("the setting {name}: {error}"));
    let config = Config {
        copies: setting("COPIES")?.split(' ').map(str::to_string).collect(),
        service: setting("SERVICE")?,
        work: PathBuf::from(WORK),
        again,
        known: Known::published(),
    };
    let clock = Arc::new(coven::SystemClock);
    let worker = Worker::new(WORKER, clock.clone()).map_err(|error| error.to_string())?;
    let sources = Sources::published();
    let outcome = bae_catalog_job::update(catalog, &config, &sources, &worker, clock).await;
    match most_memory() {
        Ok(memory) => tracing::info!(catalog = catalog.as_str(), memory, "the most memory used"),
        Err(error) => tracing::warn!("reading the memory used failed: {error}"),
    }
    match outcome {
        Ok(Outcome::UpToDate) => {
            tracing::info!(catalog = catalog.as_str(), "the service has the newest dump");
            Ok(())
        }
        Ok(Outcome::Switched(_)) => Ok(()),
        Err(failure) => Err(failure.to_string()),
    }
}
