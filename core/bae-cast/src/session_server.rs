//! The cast session's server: the small HTTP server a fetching receiver
//! (Google Cast or UPnP) reads each track's audio and each cover from, on a
//! port of its own, for one session at a time. A random key, which every URL
//! it mints carries, is its one credential. It serves a track at
//! `/track/<track id>?form=raw|mp3|wav&key=<key>` and a release's cover at
//! `/cover/<release id>?v=<version>&key=<key>`, both through bae-audio-http.
//! The cover's version changes the URL of a replaced cover, so a receiver that
//! cached the old one fetches the new one; the server reads no version.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use bae_audio_http::StreamForm;
use bae_diagnostics::{Diagnostics, ReportedTask};
use bae_playback::renderer::{
    CoverUrlProvider, MediaUrlProvider, RendererFlavor, RendererMediaSource, RendererStreamFormat,
    TRANSCODE_BITRATE_KBPS,
};
use bae_records::{ImageReadError, LibraryImageType, Records, TrackAudioError};
use bae_track_audio::TrackStreams;
use rand::RngCore;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use tracing::warn;

/// Where the session server listens, and the address its URLs name.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ServingNetwork {
    /// Every interface, named by the machine's LAN address: a receiver on the
    /// local network must reach it.
    Lan,
    /// This machine only, named `127.0.0.1`: a test's requests stay off the
    /// network.
    #[cfg(test)]
    Loopback,
}

impl ServingNetwork {
    /// The address to bind and the address the URLs name.
    fn addresses(self) -> Result<(std::net::IpAddr, std::net::IpAddr), String> {
        match self {
            Self::Lan => {
                let lan_ip = local_ip_address::local_ip()
                    .map_err(|e| format!("no LAN IP address available: {e}"))?;
                Ok((std::net::Ipv4Addr::UNSPECIFIED.into(), lan_ip))
            }
            #[cfg(test)]
            Self::Loopback => {
                let loopback = std::net::Ipv4Addr::LOCALHOST.into();
                Ok((loopback, loopback))
            }
        }
    }
}

/// What each request is answered from: the library's records, which state
/// each track's audio and read each cover, its files, which a cover is read
/// through, the streams each track is served through, the key every request
/// must carry, and where a panic in a request or a stream is reported.
#[derive(Clone)]
struct Serving {
    records: Records,
    files: coven::FileBudget,
    streams: TrackStreams,
    key: Arc<str>,
    diagnostics: Diagnostics,
}

/// The session server, bound on a random port with a random key. Alive only
/// while a cast session is.
pub(crate) struct SessionServer {
    /// `http://<ip>:<port>` — the base the receiver fetches from.
    base_url: String,
    key: Arc<str>,
    cancel: CancellationToken,
    task: ReportedTask,
    /// Set once the server panicked: it serves nothing, and the next cast
    /// starts another.
    panicked: Arc<AtomicBool>,
}

impl SessionServer {
    /// Bind on `network` at an OS-assigned port, read the port back, and
    /// serve `records`' tracks and covers until stopped, each cover read
    /// within `files` and each track through `streams`. The base URL names
    /// the address `network` gives, so the receiver can reach it. A request
    /// that panics is answered 500. A server that panics reads as
    /// [`Self::panicked`], and `on_panic` runs, for its owner to end the cast
    /// it served.
    #[expect(
        clippy::disallowed_methods,
        reason = "the server runs on the runtime its caller runs on, and the SessionServer that holds its task cancels it"
    )]
    pub(crate) async fn start(
        records: Records,
        files: coven::FileBudget,
        streams: TrackStreams,
        network: ServingNetwork,
        diagnostics: &Diagnostics,
        on_panic: impl FnOnce() + Send + 'static,
    ) -> Result<Self, String> {
        let key: Arc<str> = random_hex(16).into();
        let (bind_ip, url_ip) = network.addresses()?;
        let listener = tokio::net::TcpListener::bind((bind_ip, 0))
            .await
            .map_err(|e| format!("bind failed: {e}"))?;
        let port = listener
            .local_addr()
            .map_err(|e| format!("reading the bound port failed: {e}"))?
            .port();
        let base_url = format!("http://{url_ip}:{port}");

        let router = router(Serving {
            records,
            files,
            streams,
            key: key.clone(),
            diagnostics: diagnostics.clone(),
        });
        let cancel = CancellationToken::new();
        let server_cancel = cancel.clone();
        let panicked = Arc::new(AtomicBool::new(false));
        let mark_panicked = panicked.clone();
        let task = diagnostics.spawn_reported(
            &Handle::current(),
            "serve audio to a cast receiver",
            async move {
                let served = axum::serve(listener, router)
                    .with_graceful_shutdown(async move { server_cancel.cancelled_owned().await })
                    .await;
                if let Err(e) = served {
                    warn!("the cast session's server stopped with error: {e}");
                }
            },
            move |_| {
                mark_panicked.store(true, Ordering::Release);
                on_panic();
            },
        );

        Ok(Self { base_url, key, cancel, task, panicked })
    }

    /// Whether the server panicked and serves nothing.
    pub(crate) fn panicked(&self) -> bool {
        self.panicked.load(Ordering::Acquire)
    }

    /// Where a receiver of `flavor` fetches each track, in the form the
    /// playback service asks for, and each cover: this server's URLs.
    pub(crate) fn media_source(&self, flavor: RendererFlavor) -> RendererMediaSource {
        RendererMediaSource::new(
            stream_url_provider(self.base_url.clone(), self.key.clone()),
            cover_url_provider(self.base_url.clone(), self.key.clone()),
            flavor,
        )
    }

    /// Tell the server to stop, without waiting for it to.
    pub(crate) fn cancel(&self) {
        self.cancel.cancel();
    }

    pub(crate) async fn stop(self) {
        self.cancel();
        self.task.ended().await;
    }
}

/// The server's routes over `serving`, behind the key check, with a panic in
/// a request answered 500.
fn router(serving: Serving) -> Router {
    Router::new()
        .route("/track/{track_id}", get(track))
        .route("/cover/{release_id}", get(cover))
        .layer(axum::middleware::from_fn_with_state(serving.clone(), require_key))
        .layer(axum::middleware::from_fn_with_state(serving.clone(), answer_panics))
        .with_state(serving)
}

/// Refuse a request whose `key` is not the server's with 401.
async fn require_key(
    State(serving): State<Serving>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let key = Query::<HashMap<String, String>>::try_from_uri(request.uri())
        .ok()
        .and_then(|Query(mut query)| query.remove("key"));
    match key {
        Some(key) if same_key(key.as_bytes(), serving.key.as_bytes()) => next.run(request).await,
        _ => StatusCode::UNAUTHORIZED.into_response(),
    }
}

/// Whether `given` is `key`, compared in a time that depends on neither's
/// bytes, so the comparison's time tells nothing of the key.
fn same_key(given: &[u8], key: &[u8]) -> bool {
    given.len() == key.len()
        && given.iter().zip(key).fold(0, |differs, (given, key)| differs | (given ^ key)) == 0
}

/// Answer a request whose handling panicked with 500: the server goes on
/// serving the next request. The panic hook reported the panic.
async fn answer_panics(
    State(serving): State<Serving>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    match bae_util::task_failure::caught("answer a cast receiver", next.run(request)).await {
        Ok(response) => response,
        Err(bug) => {
            let bug = serving.diagnostics.panicked(bug);
            (StatusCode::INTERNAL_SERVER_ERROR, bug.to_string()).into_response()
        }
    }
}

/// The form a track URL asks for.
#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum TrackForm {
    /// The track as stored.
    Raw,
    /// MP3 at [`TRANSCODE_BITRATE_KBPS`].
    Mp3,
    /// Uncompressed WAV at the track's stored depth.
    Wav,
}

#[derive(serde::Deserialize)]
struct TrackQuery {
    form: TrackForm,
}

/// Serve the track `track_id` in the form its URL asks for, honoring a byte
/// range for a stored file. A track the library doesn't hold answers 404,
/// and one whose files this device can't read answers 503 with the reason.
/// Audio the library can't resolve for a track it holds is a bug, reported
/// to `diagnostics` and answered 500.
async fn track(
    State(serving): State<Serving>,
    Path(track_id): Path<String>,
    Query(query): Query<TrackQuery>,
    headers: HeaderMap,
) -> Response {
    let audio = match serving.records.track_audio(&track_id).await {
        Ok(audio) => audio,
        Err(TrackAudioError::TrackNotFound(_)) => return StatusCode::NOT_FOUND.into_response(),
        Err(TrackAudioError::Database(error)) => {
            serving.diagnostics.report_failure("read a cast track's audio", &error);
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
        }
        Err(broken) => {
            serving.diagnostics.report_bug("read a cast track's audio", &broken);
            return (StatusCode::INTERNAL_SERVER_ERROR, broken.to_string()).into_response();
        }
    };
    let form = match query.form {
        TrackForm::Raw => StreamForm::Original,
        TrackForm::Mp3 => StreamForm::Encoded {
            format: bae_audio_http::mp3_stream_format(Some(i64::from(TRANSCODE_BITRATE_KBPS))),
            estimate_length: false,
        },
        TrackForm::Wav => StreamForm::Encoded {
            format: bae_audio_http::wav_stream_format(audio.bits_per_sample),
            estimate_length: false,
        },
    };
    let served =
        bae_audio_http::serve_track(&serving.streams, &serving.diagnostics, &audio, form, &headers)
            .await;
    match served {
        Ok(response) => response,
        Err(refused) => {
            warn!("a cast receiver's track {track_id} can't be served: {refused}");
            (StatusCode::SERVICE_UNAVAILABLE, refused.to_string()).into_response()
        }
    }
}

/// Serve the cover of the release `release_id`. A release with no cover
/// answers 404, and a cover whose file coven can't read, such as over the
/// network, answers 503 with the reason. A cover row the library can't read
/// is a bug, reported to `diagnostics` and answered 500.
async fn cover(State(serving): State<Serving>, Path(release_id): Path<String>) -> Response {
    let read = serving
        .records
        .read_library_image(&release_id, &LibraryImageType::Cover, &serving.files)
        .await;
    match read {
        Ok(Some(image)) => bae_audio_http::image_response(image),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(error @ (ImageReadError::Database(_) | ImageReadError::CopySize { .. })) => {
            serving.diagnostics.report_failure("read a cast cover", &error);
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
        Err(unread @ ImageReadError::FileRead { .. }) => {
            warn!("a cast receiver's cover of {release_id} can't be read: {unread}");
            (StatusCode::SERVICE_UNAVAILABLE, unread.to_string()).into_response()
        }
    }
}

/// The stream-URL provider over a fixed base and key. The playback service
/// decides the form (it knows the track's codec) and passes it in; this only
/// renders the URL.
fn stream_url_provider(base_url: String, key: Arc<str>) -> MediaUrlProvider {
    Arc::new(move |track_id: &str, format: &RendererStreamFormat| {
        let form = match format {
            RendererStreamFormat::Raw(_) => "raw",
            RendererStreamFormat::TranscodeMp3 => "mp3",
            RendererStreamFormat::TranscodeWav => "wav",
        };
        Ok(format!("{base_url}/track/{track_id}?form={form}&key={key}"))
    })
}

/// The cover-URL provider over a fixed base and key. The URL carries the
/// cover's version, so a replaced cover has a new URL, which a receiver that
/// cached the old art fetches again.
fn cover_url_provider(base_url: String, key: Arc<str>) -> CoverUrlProvider {
    Arc::new(move |cover: &bae_records::ImageRef| {
        format!(
            "{base_url}/cover/{id}?v={version}&key={key}",
            id = cover.id,
            version = cover.version
        )
    })
}

/// `n` random bytes as lowercase hex (a 2n-char string).
fn random_hex(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

#[cfg(test)]
#[path = "session_server_tests.rs"]
mod tests;
