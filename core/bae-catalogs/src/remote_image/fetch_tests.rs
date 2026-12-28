use super::*;
use crate::remote_image::tests::*;
use bae_util::test_channels::HANG_GUARD;

/// What the download answers for `url`, asked through the direct transport.
async fn download(url: &str) -> Result<ImageResponse, RemoteImageError> {
    send_image_request(&direct_http(), url, "Cover art download", &|_| {}).await
}

/// The image the download gives for `url`, where its host serves one.
async fn downloaded(url: &str) -> (Vec<u8>, ContentType) {
    match download(url).await {
        Ok(ImageResponse::Body { bytes, content_type }) => (bytes, content_type),
        Ok(ImageResponse::Nothing) => panic!("{url} serves no image"),
        Err(error) => panic!("{url} fails: {error}"),
    }
}

/// Why the download of `url` fails.
async fn failure(url: &str) -> RemoteImageError {
    match download(url).await {
        Err(error) => error,
        Ok(_) => panic!("the download of {url} succeeds"),
    }
}

#[tokio::test]
async fn download_rejects_short_non_image_response() {
    let url = start_mock(vec![(200, vec![0u8; 50])]).await;
    let error = failure(&url).await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Unusable { detail } if detail.contains("valid image")),
        "got: {error}"
    );
}

#[tokio::test]
async fn download_rejects_bytes_that_are_not_an_image() {
    let url = start_mock(vec![(200, vec![b'x'; 256])]).await;
    let error = failure(&url).await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Unusable { detail } if detail.contains("valid image")),
        "got: {error}"
    );
}

#[tokio::test]
async fn download_rejects_declared_over_cap_response() {
    let url = start_declared_length_response(bae_util::http::MAX_IMAGE_BYTES + 1).await;
    let error = tokio::time::timeout(HANG_GUARD, failure(&url))
        .await
        .expect("oversized response should fail before reading the body");
    assert!(
        matches!(&error.failure, RemoteImageFailure::Unusable { detail } if detail.contains("too large")),
        "got: {error}"
    );
}

#[tokio::test]
async fn download_retries_transient_then_succeeds() {
    let body = test_png();
    let url = start_mock(vec![(503, vec![]), (200, body.clone())]).await;
    assert_eq!(downloaded(&url).await.0, body);
}

/// A host that answers `status` is asked `attempts` times, and the failure
/// keeps the status.
async fn status_kept_after(status: u16, attempts: usize) {
    let (host, url) = start_counting_host(status, Vec::new()).await;
    let error = failure(&url).await;
    assert_eq!(host.hits(), attempts, "status {status}");
    assert!(
        matches!(error.failure, RemoteImageFailure::Status { status: answered, .. } if answered == status),
        "{error}"
    );
}

#[tokio::test]
async fn a_bad_request_is_asked_once_and_keeps_its_status() {
    status_kept_after(400, 1).await;
}

#[tokio::test]
async fn an_unauthorized_answer_is_asked_once_and_keeps_its_status() {
    status_kept_after(401, 1).await;
}

#[tokio::test]
async fn too_many_requests_is_retried_and_keeps_its_status() {
    status_kept_after(429, 4).await;
}

#[tokio::test]
async fn a_server_error_is_retried_and_keeps_its_status() {
    status_kept_after(500, 4).await;
}

#[tokio::test]
async fn artwork_interrupted_body_is_a_transport_failure() {
    let url = truncated_body_url().await;
    let error = failure(&url).await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Transport { error, .. } if error.is_decode()),
        "{error}"
    );
}

/// A body that stops coming is a timeout. The headers arrive and the body
/// never does; once the headers are in, the clock is paused, so the body's
/// read timeout passes as soon as nothing else is left to run, however long
/// the headers took.
#[tokio::test]
async fn artwork_stalled_body_is_a_timeout() {
    let url = start_declared_length_response(256).await;
    let client = bae_util::http::client_builder().read_timeout(HANG_GUARD).build().unwrap();
    let response = client.get(&url).send().await.unwrap();
    tokio::time::pause();
    let error = match read_image_response(response, &|_| {}).await {
        Err(error) => error,
        Ok(_) => panic!("stalled body should time out"),
    };
    assert!(
        matches!(&error, RemoteImageFailure::Transport { error, .. } if error.is_timeout()),
        "{error}"
    );
}

#[tokio::test]
async fn artwork_invalid_request_is_a_request_bae_could_not_build() {
    let error = failure("not a URL").await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Transport { error, .. } if error.is_builder()),
        "{error}"
    );
    assert!(error.to_string().contains("relative URL without a base"), "{error}");
}

/// An image request to a host no resolver knows names the DNS failure in its
/// text, where reqwest's own text says only that sending failed.
#[tokio::test]
async fn artwork_unresolvable_host_names_its_dns_failure() {
    let error = tokio::time::timeout(HANG_GUARD, failure("http://bae-test.invalid/cover.jpg"))
        .await
        .expect("the resolver answers");
    assert!(
        matches!(&error.failure, RemoteImageFailure::Transport { error, .. } if error.is_connect()),
        "{error}"
    );
    assert!(error.to_string().contains("dns error"), "{error}");
}

/// A download of `bytes` keeps them as the host sent them, with `content_type`.
async fn kept_as_sent(bytes: &[u8], content_type: ContentType) {
    let url = start_mock(vec![(200, bytes.to_vec())]).await;
    assert_eq!(downloaded(&url).await, (bytes.to_vec(), content_type));
}

#[tokio::test]
async fn a_gif_keeps_its_bytes_and_type() {
    assert!(bae_util::test_cover_art::SOLID_GIF.len() < 100);
    kept_as_sent(bae_util::test_cover_art::SOLID_GIF, ContentType::Gif).await;
}

#[tokio::test]
async fn a_webp_keeps_its_bytes_and_type() {
    assert!(bae_util::test_cover_art::SOLID_WEBP.len() < 100);
    kept_as_sent(bae_util::test_cover_art::SOLID_WEBP, ContentType::Webp).await;
}

#[tokio::test]
async fn an_animated_gif_keeps_its_bytes_and_type() {
    kept_as_sent(bae_util::test_cover_art::ANIMATED_GIF, ContentType::Gif).await;
}

#[tokio::test]
async fn an_animated_webp_keeps_its_bytes_and_type() {
    kept_as_sent(bae_util::test_cover_art::ANIMATED_WEBP, ContentType::Webp).await;
}

#[tokio::test]
async fn remote_cover_dimensions_are_bounded() {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(8193, 1).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let url = start_mock(vec![(200, bytes.into_inner())]).await;
    let error = failure(&url).await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Unusable { detail } if detail.contains("limit")),
        "{error}"
    );
}

/// A download is checked where it arrives, without decoding it: its header says
/// the format and size, and its end says it is whole. One cut off after its
/// header is refused, so no caller keeps bytes that cannot be drawn.
async fn refused_as_cut_off(bytes: Vec<u8>) {
    let url = start_mock(vec![(200, bytes)]).await;
    let error = failure(&url).await;
    assert!(
        matches!(&error.failure, RemoteImageFailure::Unusable { detail } if detail.contains("cut off")),
        "{error}"
    );
}

#[tokio::test]
async fn a_gif_cut_off_after_its_header_is_refused() {
    refused_as_cut_off(bae_util::test_cover_art::SOLID_GIF[..45].to_vec()).await;
}

#[tokio::test]
async fn a_webp_cut_off_after_its_header_is_refused() {
    refused_as_cut_off(bae_util::test_cover_art::SOLID_WEBP[..30].to_vec()).await;
}

#[tokio::test]
async fn a_png_cut_off_before_its_end_is_refused() {
    let png = test_png();
    refused_as_cut_off(png[..png.len() - 8].to_vec()).await;
}

/// Bytes after the picture's end, which some encoders and servers add, do not
/// make a download unusable.
#[tokio::test]
async fn a_download_with_trailing_bytes_is_kept() {
    let mut png = test_png();
    png.extend_from_slice(&[0; 16]);
    let url = start_mock(vec![(200, png.clone())]).await;
    assert_eq!(downloaded(&url).await.0, png);
}

/// An address its host answers 404 at serves no image, which is an answer,
/// not a failure.
#[tokio::test]
async fn an_address_with_no_image_is_no_failure() {
    let (host, url) = start_counting_host(404, Vec::new()).await;
    assert!(matches!(download(&url).await, Ok(ImageResponse::Nothing)));
    assert_eq!(host.hits(), 1);
}
