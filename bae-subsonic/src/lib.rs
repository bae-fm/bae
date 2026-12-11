//! A Subsonic/OpenSubsonic REST server over a bae library.
//!
//! Exposes bae's library for browse and play to third-party Subsonic clients
//! (Symfonium, Amperfy, play:Sub, Feishin, …), reaching platforms bae ships no
//! native client to. The scope is the browse+play core; everything else
//! (playlists, star/rating, jukebox, podcasts, downloads, …) is out of scope.
//!
//! The desktop apps drive the server through [`SubsonicServerController`],
//! which runs its lifecycle on the shared `bae_util::server::ServerController`
//! (as `bae-mcp` does) — it binds the listener and runs `axum::serve` on the
//! [`router`] itself, so it can report a bind failure before it reports the
//! server running. [`router`] stays public as the seam the integration tests
//! drive. Nothing in `bae-app-base` depends on this crate.
//!
//! Implemented from the Subsonic API doc (subsonic.org) and the OpenSubsonic
//! spec (opensubsonic.netlify.app) only.

use axum::extract::FromRef;
use axum::Router;
use bae_diagnostics::Diagnostics;
use bae_preferences::SubsonicCredential;
use tokio::sync::watch;

mod auth;
mod controller;
mod endpoints;
mod envelope;
mod error;
mod id;
mod library_map;
mod model;
mod network;
mod params;
mod reads;
mod status;

pub use auth::token;
pub use controller::SubsonicServerController;
pub use network::{machine_addresses, AddressChanges};
pub use status::{
    NetworkChoice, NotRunning, NotRunningTone, ServedAddress, SubsonicStatus, SubsonicView,
    SubsonicWatch,
};

/// What the server reads and serves of the open library.
#[derive(Clone)]
pub struct SubsonicLibrary {
    /// The store the endpoints' reads run on.
    store: bae_store::Store,
    /// The records and the file budget that covers are read through.
    records: bae_records::Records,
    files: coven::FileBudget,
    /// The streams tracks are served through.
    streams: bae_track_audio::TrackStreams,
}

impl SubsonicLibrary {
    pub fn new(
        store: bae_store::Store,
        records: bae_records::Records,
        files: coven::FileBudget,
        streams: bae_track_audio::TrackStreams,
    ) -> Self {
        Self { store, records, files, streams }
    }
}

/// Shared handler state: the library's store its reads run on, its records
/// and files its covers are read from, the streams its tracks are served
/// through, the one accepted credential, and where a panic in a request or a
/// stream is reported.
#[derive(Clone)]
pub(crate) struct AppState {
    store: bae_store::Store,
    records: bae_records::Records,
    files: coven::FileBudget,
    streams: bae_track_audio::TrackStreams,
    credential: watch::Receiver<SubsonicCredential>,
    diagnostics: Diagnostics,
}

impl FromRef<AppState> for watch::Receiver<SubsonicCredential> {
    fn from_ref(state: &AppState) -> Self {
        state.credential.clone()
    }
}

/// Build the Subsonic router: every endpoint under `/rest/`, behind the
/// salted-token auth middleware. Each endpoint is reachable both as `/rest/<n>`
/// and `/rest/<n>.view` — Subsonic clients append `.view` to the method name.
/// It accepts the one `credential`, which is also the seam integration tests
/// drive it with. A request whose handling panics is reported to `diagnostics`
/// and answered with a Subsonic error document.
pub fn router(
    library: SubsonicLibrary,
    credential: SubsonicCredential,
    diagnostics: Diagnostics,
) -> Router {
    router_following(library, watch::Sender::new(credential).subscribe(), diagnostics)
}

/// The router, accepting whatever credential `credential` holds as each
/// request arrives. [`SubsonicServerController`] mounts this on a listener, so
/// a changed username or password applies to the next sign-in.
pub fn router_following(
    library: SubsonicLibrary,
    credential: watch::Receiver<SubsonicCredential>,
    diagnostics: Diagnostics,
) -> Router {
    let SubsonicLibrary { store, records, files, streams } = library;
    let state = AppState { store, records, files, streams, credential, diagnostics };

    Router::new()
        .nest("/rest", endpoints::mount())
        .layer(axum::middleware::from_fn_with_state(state.clone(), auth::require_auth))
        .layer(axum::middleware::from_fn_with_state(state.clone(), endpoints::answer_panics))
        .with_state(state)
}
