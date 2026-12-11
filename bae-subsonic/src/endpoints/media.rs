//! Media endpoints: audio streaming (raw or transcoded), cover art, and the
//! scrobble no-op.

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use bae_audio_http::{StreamForm, StreamRefused};
use bae_records::{LibraryImageType, TrackAudioError};
use bae_types::resolved_track_audio::ResolvedTrackAudio;
use tracing::debug;

use crate::envelope::Element;
use crate::error::SubError;
use crate::id::SubId;
use crate::library_map::lib_err;
use crate::params::Params;
use crate::reads;
use crate::AppState;

/// `stream` — serve a track's stream. With `format=raw` (or no transcode
/// parameters) a track stored as one whole file is served as that file's
/// original bytes with HTTP range support; any other track's stream — a window
/// of a CUE image, a pregap read from another file or generated as silence —
/// is decoded from its own segments and served as uncompressed WAV, since no
/// stored file holds exactly its samples. A transcode request encodes the
/// track's stream and streams it chunked. A file this device can't read is
/// refused with core's reason before any response commits to a status and
/// length.
pub(crate) async fn stream(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let params = Params(params);
    let format = params.format();
    match stream_inner(&state, &params, &headers).await {
        Ok(response) => response,
        Err(error) => crate::envelope::error_response(&format, &error),
    }
}

async fn stream_inner(
    state: &AppState,
    params: &Params,
    headers: &HeaderMap,
) -> Result<Response, SubError> {
    let track_id = SubId::parse(params.require("id")?)?.expect_track()?.to_string();
    let audio = match state.library.records.track_audio(&track_id).await {
        Ok(audio) => audio,
        Err(TrackAudioError::TrackNotFound(_)) => return Err(SubError::not_found()),
        Err(error) => return Err(lib_err(error)),
    };
    let form = stream_form(&audio, params)?;
    bae_audio_http::serve_track(&state.library.streams, &state.diagnostics, &audio, form, headers)
        .await
        .map_err(|refused: StreamRefused| lib_err(refused))
}

/// The form a `stream` request asks for. With `format=raw`, or with neither
/// a format nor a `maxBitRate`, the track as stored. Otherwise a conversion:
/// `wav` is the track's stream uncompressed, at its stored depth (what a
/// Cast device set to lossless conversion asks for), `opus` or `ogg` is Opus,
/// and any other or no format is MP3 at 128 kbps — the Subsonic default
/// transcode — each at the bitrate `maxBitRate` asks for.
fn stream_form(audio: &ResolvedTrackAudio, params: &Params) -> Result<StreamForm, SubError> {
    let requested_format = params.get("format");
    let max_bitrate = params.int("maxBitRate")?.filter(|&b| b > 0);
    if requested_format == Some("raw") || (requested_format.is_none() && max_bitrate.is_none()) {
        return Ok(StreamForm::Original);
    }
    let format = match requested_format {
        Some("wav") => bae_audio_http::wav_stream_format(audio.bits_per_sample),
        Some("opus") | Some("ogg") => bae_audio_http::opus_stream_format(max_bitrate),
        _ => bae_audio_http::mp3_stream_format(max_bitrate),
    };
    Ok(StreamForm::Encoded {
        format,
        estimate_length: params.bool_or("estimateContentLength", false),
    })
}

/// `getCoverArt` — serve a release's cover image. Any namespaced id resolves to
/// a release (an album id directly; an artist or track to a release of theirs).
pub(crate) async fn get_cover_art(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let params = Params(params);
    let format = params.format();
    match cover_art_inner(&state, &params).await {
        Ok(response) => response,
        Err(error) => crate::envelope::error_response(&format, &error),
    }
}

async fn cover_art_inner(state: &AppState, params: &Params) -> Result<Response, SubError> {
    let (subject_id, image_type) = cover_subject(state, params.require("id")?).await?;

    // `size` scaling isn't applied: images are stored pre-resized, so the largest
    // stored copy is served at its stored size.
    if params.get("size").is_some() {
        debug!("getCoverArt: size scaling is not applied; serving the stored image");
    }

    let image = state
        .library
        .records
        .read_library_image(&subject_id, &image_type, &state.library.files)
        .await
        .map_err(lib_err)?
        .ok_or_else(SubError::not_found)?;
    Ok(bae_audio_http::image_response(image))
}

/// The image a `getCoverArt` id names: an album's or a song's release cover,
/// or an artist's own image.
async fn cover_subject(
    state: &AppState,
    raw_id: &str,
) -> Result<(String, LibraryImageType), SubError> {
    match SubId::parse_cover_art(raw_id)? {
        SubId::Album(release_id) => Ok((release_id, LibraryImageType::Cover)),
        SubId::Track(track_id) => {
            let release_id = reads::track_release(&state.library.store, &track_id)
                .await
                .map_err(lib_err)?
                .ok_or_else(SubError::not_found)?;
            Ok((release_id, LibraryImageType::Cover))
        }
        SubId::Artist(artist_id) => Ok((artist_id, LibraryImageType::Artist)),
    }
}

/// `scrobble` — accepted and ignored. bae keeps no play counts, so there is
/// nothing to record; returning ok keeps clients that scrobble on play happy.
pub(crate) async fn scrobble(_: AppState, params: Params) -> Result<Option<Element>, SubError> {
    params.require("id")?;
    debug!("scrobble accepted and ignored (no play-count store)");
    Ok(None)
}
