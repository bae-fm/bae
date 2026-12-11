use super::*;
use bae_util::audio_container::AudioContainer;

/// Each stream URL names the track by its id and the form the playback
/// service asks for, and carries the server's key.
#[test]
fn a_stream_url_names_the_track_its_form_and_the_key() {
    let provider = stream_url_provider("http://10.0.0.5:9000".to_string(), "k3y".into());

    let raw = provider("track-1", &RendererStreamFormat::Raw(AudioContainer::Flac)).unwrap();
    assert_eq!(raw, "http://10.0.0.5:9000/track/track-1?form=raw&key=k3y");
    let mp3 = provider("track-2", &RendererStreamFormat::TranscodeMp3).unwrap();
    assert_eq!(mp3, "http://10.0.0.5:9000/track/track-2?form=mp3&key=k3y");
    let wav = provider("track-3", &RendererStreamFormat::TranscodeWav).unwrap();
    assert_eq!(wav, "http://10.0.0.5:9000/track/track-3?form=wav&key=k3y");
}

/// A cover's URL names its release and its version, so a replaced cover has
/// a new URL, and carries the server's key.
#[test]
fn a_cover_url_names_the_release_and_the_covers_version() {
    let provider = cover_url_provider("http://10.0.0.5:9000".to_string(), "k3y".into());
    let url = provider(&bae_records::ImageRef {
        id: "release-1".to_string(),
        version: "v2".to_string(),
        image_type: bae_records::LibraryImageType::Cover,
    });
    assert_eq!(url, "http://10.0.0.5:9000/cover/release-1?v=v2&key=k3y");
}

/// The server binds a real port and answers only a request that carries its
/// key: a minted URL reaches the handler (a missing track answers 404), a
/// URL with another key or none answers 401, and stopping the server frees
/// the port.
#[test]
fn the_server_answers_only_its_key_and_stops() {
    let (runtime, library, _tmp) = crate::test_library::runtime_with_cast_library();

    runtime.block_on(async move {
        let server = SessionServer::start(
            library.records().clone(),
            library.files().clone(),
            library.track_streams().clone(),
            ServingNetwork::Loopback,
            &Diagnostics::noop(),
            || {},
        )
        .await
        .expect("the session server binds a real port");
        assert!(
            server.base_url.starts_with("http://127.0.0.1:"),
            "the test's server stays on loopback: {}",
            server.base_url
        );

        let minted = stream_url_provider(server.base_url.clone(), server.key.clone())(
            "missing-track",
            &RendererStreamFormat::TranscodeWav,
        )
        .unwrap();
        let status = |url: String| async move {
            reqwest::get(&url).await.expect("the server is reachable on its bound port").status()
        };
        assert_eq!(status(minted.clone()).await, reqwest::StatusCode::NOT_FOUND);
        let other_key = minted.replace(&format!("key={}", server.key), "key=0000");
        assert_eq!(status(other_key).await, reqwest::StatusCode::UNAUTHORIZED);
        let no_key = minted.replace(&format!("&key={}", server.key), "");
        assert_eq!(status(no_key).await, reqwest::StatusCode::UNAUTHORIZED);

        server.stop().await;

        assert!(reqwest::get(&minted).await.is_err(), "stopping the session must release the port");
    });
}
