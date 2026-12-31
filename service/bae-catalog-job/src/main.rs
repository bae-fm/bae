//! The job that updates one catalog of the catalog service:
//! `catalog-job <musicbrainz|discogs> <settings file>`.

use bae_catalog_job::{CatalogName, Config, Outcome, Sources};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

const USAGE: &str = "usage: catalog-job <musicbrainz|discogs> <settings file>";

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::new("info")).init();
    // launchd starts the job with room for 256 open files, and a build keeps
    // more than that open.
    bae_util::open_file_limit::raise_open_file_limit();
    let mut arguments = std::env::args().skip(1);
    let catalog = arguments.next().as_deref().and_then(CatalogName::parse);
    let settings = arguments.next().map(PathBuf::from);
    let (Some(catalog), Some(settings), None) = (catalog, settings, arguments.next()) else {
        tracing::error!("{USAGE}");
        return ExitCode::from(2);
    };
    let config = match read(&settings) {
        Ok(config) => config,
        Err(error) => {
            tracing::error!("{}: {error}", settings.display());
            return ExitCode::from(2);
        }
    };
    let sources = Sources::published();
    let clock = Arc::new(coven::SystemClock);
    match bae_catalog_job::update(catalog, &config, &sources, clock).await {
        Ok(Outcome::UpToDate) => {
            tracing::info!(catalog = catalog.as_str(), "the service has the newest dump");
            ExitCode::SUCCESS
        }
        Ok(Outcome::Switched(_)) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(catalog = catalog.as_str(), "the update failed: {error}");
            ExitCode::FAILURE
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "the job's settings file")]
fn read(settings: &std::path::Path) -> Result<Config, String> {
    let bytes = std::fs::read(settings).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}
