//! The job that updates one catalog of the catalog service:
//! `catalog-job <musicbrainz|discogs> <settings file> [dump directory]`.

use bae_catalog_job::{CatalogName, Config, Outcome, Sources};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: catalog-job <musicbrainz|discogs> <settings file> [dump directory]";

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::new("info")).init();
    let mut arguments = std::env::args().skip(1);
    let catalog = arguments.next().as_deref().and_then(CatalogName::parse);
    let settings = arguments.next().map(PathBuf::from);
    let local = arguments.next().map(PathBuf::from);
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
    let updated =
        bae_catalog_job::update(catalog, &config, &sources, local.as_deref(), tokio::time::sleep);
    match updated.await {
        Ok(Outcome::UpToDate) => {
            tracing::info!(catalog = catalog.as_str(), "the service has the newest dump");
            ExitCode::SUCCESS
        }
        Ok(Outcome::Switched(_)) => ExitCode::SUCCESS,
        // The update logs and reports its own failure.
        Err(_) => ExitCode::FAILURE,
    }
}

#[expect(clippy::disallowed_methods, reason = "the job's settings file")]
fn read(settings: &std::path::Path) -> Result<Config, String> {
    let bytes = std::fs::read(settings).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}
