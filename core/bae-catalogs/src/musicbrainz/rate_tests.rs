//! MusicBrainz's rate as the client reads it: refusals its rate limiter
//! sends, failures that are not, and the window under sustained load.

use super::*;
use crate::musicbrainz::tests::served_by;
use crate::musicbrainz::*;
use crate::test_fixtures::{raw_server, response_server};
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// A 503 from MusicBrainz's rate limiter, naming the zone that refused.
fn refusal(zone: &str, extra_headers: &str) -> String {
    format!(
        "HTTP/1.1 503 Service Unavailable\r\nx-ratelimit-zone: {zone}\r\n{extra_headers}\
         Content-Length: 0\r\n\r\n"
    )
}

/// A refusal of this address for its own rate.
fn rate_refusal(extra_headers: &str) -> String {
    refusal("per-ip", extra_headers)
}

/// The waits a lookup of each of `ids` takes on a clock that passes each as
/// it is armed, over a client with no request interval, against a server
/// answering `script`.
async fn waits_over(script: Vec<String>, ids: &[&str]) -> Vec<Duration> {
    let (url, _, _) = raw_server(script).await;
    let clock =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let musicbrainz = MusicBrainz::for_test(
        Http::for_test().serve("musicbrainz.org", &url).on_clock(clock.clone()),
    );
    for id in ids {
        musicbrainz
            .fetch_release_group_json(id, CallClass::REQUESTED)
            .await
            .expect("the lookup answers");
    }
    clock.waited()
}

/// While the servers turn everyone away, each further refusal in a row holds
/// longer, up to a minute, jittered within the upper half of its doubled
/// span; the first answer ends the row, so the next refusal holds as the
/// first did.
async fn assert_refusals_in_a_row_hold_longer(zone: &str) {
    let busy = refusal(zone, "retry-after: 1\r\n");
    let mut script = vec![busy.clone(); 9];
    script.extend([release_group_ok("rg-first"), busy, release_group_ok("rg-second")]);

    let waits = waits_over(script, &["rg-first", "rg-second"]).await;

    assert_eq!(waits.len(), 10, "{waits:?}");
    assert_eq!(waits[0], Duration::from_secs(1), "the first holds as asked");
    for (doublings, wait) in waits[..9].iter().enumerate().skip(1) {
        let span = Duration::from_secs(1 << doublings);
        let least = (span / 2).min(Duration::from_secs(30));
        let most = span.min(Duration::from_secs(60));
        assert!(
            (least..=most).contains(wait),
            "refusal {} held {wait:?}, not {least:?} to {most:?}",
            doublings + 1
        );
    }
    assert_eq!(waits[9], Duration::from_secs(1), "the answer ended the row");
}

#[tokio::test]
async fn each_global_refusal_in_a_row_holds_longer_until_an_answer() {
    assert_refusals_in_a_row_hold_longer("global").await;
}

#[tokio::test]
async fn each_search_refusal_in_a_row_holds_longer_until_an_answer() {
    assert_refusals_in_a_row_hold_longer("search").await;
}

/// A server error that names no zone is no answer: the refusal after it goes
/// on with the row, so it holds longer than the first did.
#[tokio::test]
async fn a_server_error_does_not_end_a_row_of_refusals() {
    let busy = refusal("global", "retry-after: 4\r\n");
    let failing = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n".to_string();
    let script = vec![busy.clone(), failing, busy, release_group_ok("rg-failing")];

    let waits = waits_over(script, &["rg-failing"]).await;

    // The first hold, the repeat's backoff, then the second refusal's hold.
    let [first, _backoff, second] = waits[..] else {
        panic!("two holds around one backoff: {waits:?}");
    };
    assert_eq!(first, Duration::from_secs(4));
    assert!(second > first, "the row went on: {waits:?}");
}

/// A refusal of this address holds as long as it asks, however many there
/// are.
#[tokio::test]
async fn refusals_of_this_address_hold_what_they_ask_each_time() {
    let mut script = vec![rate_refusal("retry-after: 3\r\n"); 4];
    script.push(release_group_ok("rg-paced"));

    let waits = waits_over(script, &["rg-paced"]).await;

    assert_eq!(waits, [Duration::from_secs(3); 4]);
}

fn release_group_ok(id: &str) -> String {
    let body = format!(r#"{{"id":"{id}"}}"#);
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

/// A 503 from MusicBrainz's rate limiter is its rate, not its answer: the
/// request is sent again, however many times that takes — more than the retry
/// policy would ever repeat a failure — and the lookup answers.
#[tokio::test]
async fn a_rate_refusal_is_sent_again_until_it_answers_never_failed() {
    let refusals = RETRY.attempts() as usize + 2;
    let mut script = vec![rate_refusal("retry-after: 0\r\n"); refusals];
    script.push(release_group_ok("rg-after-refusals"));
    let (url, requests, _) = raw_server(script).await;

    let json = served_by(&url)
        .fetch_release_group_json("rg-after-refusals", CallClass::REQUESTED)
        .await
        .expect("a rate refusal is waited out, not failed");

    assert_eq!(json, r#"{"id":"rg-after-refusals"}"#);
    assert_eq!(requests.load(Ordering::SeqCst), refusals + 1);
}

/// A 503 that names no rate-limit zone is the servers failing: retried, then
/// the lookup's failure.
#[tokio::test]
async fn a_503_without_a_zone_is_a_failure() {
    let attempts = RETRY.attempts() as usize;
    let (url, requests) = response_server(vec![(503, String::new()); attempts]).await;

    let error = served_by(&url)
        .fetch_release_group_json("rg-down", CallClass::REQUESTED)
        .await
        .expect_err("a failing server fails the lookup");

    assert!(matches!(error, MusicBrainzError::Provider { status: Some(503), .. }));
    assert_eq!(requests.load(Ordering::SeqCst), attempts);
}

/// Back-to-back lookups leave a request interval apart on the transport's
/// clock: the first at once, each after it once the interval since the last
/// has passed.
#[tokio::test]
async fn back_to_back_lookups_wait_the_request_interval_between_them() {
    let ids = ["rg-1", "rg-2", "rg-3"];
    let (url, requests) =
        response_server(ids.iter().map(|id| (200, format!(r#"{{"id":"{id}"}}"#))).collect()).await;
    let clock =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let musicbrainz = MusicBrainz::new(
        Http::for_test().serve("musicbrainz.org", &url).on_clock(clock.clone()),
        bae_diagnostics::Diagnostics::noop(),
    );

    for id in ids {
        musicbrainz
            .fetch_release_group_json(id, CallClass::REQUESTED)
            .await
            .expect("the lookup answers");
    }

    assert_eq!(requests.load(Ordering::SeqCst), 3);
    assert_eq!(clock.waited(), [REQUEST_INTERVAL; 2]);
}

/// A rate refusal holds the whole limiter until the refusing window starts
/// over, so every other MusicBrainz request waits with the refused one.
#[tokio::test]
async fn a_rate_refusal_holds_every_musicbrainz_request_until_its_reset() {
    // The reset is measured from the refusal's own `Date`, so the wait is
    // thirty seconds whatever this machine's clock says.
    const DATE: &str = "Sat, 26 Sep 2026 06:51:00 GMT";
    let reset = time::OffsetDateTime::parse(DATE, &time::format_description::well_known::Rfc2822)
        .expect("the date parses")
        .unix_timestamp()
        + 30;
    let (url, requests, _) =
        raw_server(vec![rate_refusal(&format!("Date: {DATE}\r\nx-ratelimit-reset: {reset}\r\n"))])
            .await;
    // A clock only the test moves, so the hold stays until the test ends.
    let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let musicbrainz = Arc::new(MusicBrainz::for_test(
        Http::for_test().serve("musicbrainz.org", &url).on_clock(clock),
    ));
    let asking = Arc::clone(&musicbrainz);
    let asked = bae_util::test_spawn::task(async move {
        asking.fetch_release_group_json("rg-held", CallClass::REQUESTED).await
    });

    let opens_at =
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, musicbrainz.limiter.held_until())
            .await
            .expect("the refusal reaches the limiter");
    asked.abort();

    // The limiter held itself for thirty seconds from the refusal, on a
    // clock that had not moved since the request was asked.
    assert_eq!(opens_at, Duration::from_secs(30));
    assert_eq!(requests.load(Ordering::SeqCst), 1);
}

/// MusicBrainz's count of one address, read strictly: a request arriving
/// within a second of the last one let through is turned away with a 503
/// naming the `per-ip` zone. Every response also counts the servers' shared
/// window, here with room to spare, and states the server's clock in `Date`.
struct MusicBrainzSecond {
    start: tokio::time::Instant,
    /// The server's clock at `start`, in seconds since the epoch.
    epoch_at_start: i64,
    last: Option<tokio::time::Instant>,
}

impl crate::rate_limiter::load_model::Window for MusicBrainzSecond {
    fn arrive(
        &mut self,
        at: tokio::time::Instant,
    ) -> (reqwest::StatusCode, reqwest::header::HeaderMap) {
        let seconds = self.epoch_at_start + (at - self.start).as_secs() as i64;
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::DATE,
            time::UtcDateTime::from_unix_timestamp(seconds)
                .unwrap()
                .format(&time::format_description::well_known::Rfc2822)
                .unwrap()
                .parse()
                .unwrap(),
        );
        headers.insert("x-ratelimit-limit", 1900.into());
        headers.insert("x-ratelimit-remaining", 1500.into());
        headers.insert("x-ratelimit-reset", (seconds + 2 - seconds % 2).into());
        if self.last.is_some_and(|last| at - last < Duration::from_secs(1)) {
            headers.insert(RATE_ZONE, "per-ip".parse().unwrap());
            headers.insert(reqwest::header::RETRY_AFTER, 0.into());
            return (reqwest::StatusCode::SERVICE_UNAVAILABLE, headers);
        }
        self.last = Some(at);
        (reqwest::StatusCode::OK, headers)
    }
}

/// Requests spaced as MusicBrainz's limiter spaces them, reaching it after
/// trips that differ by up to 190 ms, arrive a second apart or more — and the
/// servers' shared count does not slow them while it has room.
#[tokio::test(start_paused = true)]
async fn sustained_load_keeps_a_second_between_arrivals() {
    let musicbrainz = MusicBrainz::new(
        Http::for_test().on_clock(Arc::new(crate::rate_limiter::tokio_clock::TokioClock::new())),
        bae_diagnostics::Diagnostics::noop(),
    );
    let limiter = Arc::new(musicbrainz.limiter);
    let requests = 200;

    let outcome = crate::rate_limiter::load_model::sustain(
        limiter,
        MusicBrainzSecond {
            start: tokio::time::Instant::now(),
            epoch_at_start: 1_790_000_000,
            last: None,
        },
        mb_rate_answer,
        crate::rate_limiter::load_model::Load {
            requests,
            latency: Duration::from_millis(40)..Duration::from_millis(230),
            others: Vec::new(),
            seed: 27,
        },
    )
    .await;

    assert_eq!(outcome.refused, 0, "MusicBrainz turned requests away");
    assert!(
        outcome.elapsed <= REQUEST_INTERVAL * requests as u32 + Duration::from_secs(1),
        "took {:?}: the shared count slowed requests while it had room",
        outcome.elapsed
    );
}

/// Only a failure a retry could fix is retried. A `NotFound` is the ordinary
/// answer for a disc MusicBrainz doesn't have, and each extra attempt costs
/// another round trip plus a 1s rate-limit wait; the "at least one search field"
/// error is raised before a request is even built.
#[tokio::test]
async fn only_transient_musicbrainz_failures_are_retried() {
    let provider = |status: Option<u16>, told_wait: Option<Duration>| {
        repeat_mb(&MusicBrainzError::Provider { status, told_wait })
    };
    assert_eq!(repeat_mb(&MusicBrainzError::Timeout), Repeat::AfterBackoff);
    assert_eq!(
        repeat_mb(&MusicBrainzError::Network(bae_util::http::refused_request_error().await)),
        Repeat::AfterBackoff
    );
    assert_eq!(provider(Some(503), None), Repeat::AfterBackoff);
    assert_eq!(
        provider(Some(503), Some(Duration::from_secs(3))),
        Repeat::AfterToldWait(Duration::from_secs(3)),
        "a stated wait replaces the backoff"
    );
    assert_eq!(provider(Some(429), None), Repeat::AfterBackoff);

    assert_eq!(repeat_mb(&MusicBrainzError::NotFound("disc".into())), Repeat::Never);
    assert_eq!(provider(Some(404), None), Repeat::Never);
    assert_eq!(provider(Some(400), None), Repeat::Never);
    assert_eq!(repeat_mb(&MusicBrainzError::Other("Failed to parse JSON".into())), Repeat::Never);
    assert_eq!(
        repeat_mb(&MusicBrainzError::NothingAsked("At least one search field must be provided")),
        Repeat::Never
    );
    assert_eq!(
        repeat_mb(&MusicBrainzError::Request(bae_util::http::unbuildable_request_error())),
        Repeat::Never
    );
}
