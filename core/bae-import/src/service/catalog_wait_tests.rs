//! What an import shows while MusicBrainz refuses the lookups of the people
//! it creates: that MusicBrainz is busy while the servers turn everyone away,
//! its step while they refuse this address for its own rate, and nothing once
//! it is cancelled in the middle.

use crate::handle::tests::{
    await_import_outcome, picked_stored_candidate_with, shut_down, StoredCandidate,
};
use crate::{ImportEvent, ImportProgress, ImportServiceHandle, ImportStep, PrepareStep};
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_host::FakeHost;
use std::sync::Arc;

/// The request for the person the picked release credits.
const ARTIST: &str = "artist/mb-artist-1";

/// A candidate picked from a MusicBrainz release crediting one person, whose
/// document MusicBrainz has not been asked for.
struct MusicBrainzPick {
    handle: ImportServiceHandle,
    key: crate::CandidateKey,
    host: FakeHost,
    /// The clock the waits between requests pass on: each passes as it is
    /// armed until the test holds them.
    waits: Arc<coven::PollingClock>,
    _tmp: TestFolder,
}

async fn picked_musicbrainz_release() -> MusicBrainzPick {
    let host = FakeHost::start().await;
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("coverartarchive.org", host.base_url())
        .on_clock(waits.clone());
    let release = bae_catalogs::musicbrainz::MbReleaseResponse {
        media: vec![bae_catalogs::test_releases::mb_medium(vec![
            bae_catalogs::test_releases::mb_track(1, "Track One"),
            bae_catalogs::test_releases::mb_track(2, "Track Two"),
        ])],
        ..bae_catalogs::test_releases::mb_release("release-1", "group-1", "Album Title")
    };
    host.route("ws/2/release-group/group-1", 200, r#"{"id":"group-1"}"#);
    host.route("ws/2/release/release-1", 200, serde_json::to_vec(&release).unwrap());

    let providers = FakeCatalogs::over(http.clone()).providers();
    let StoredCandidate { handle, key, tmp, .. } =
        picked_stored_candidate_with(providers, http).await;
    handle
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    bae_catalogs::catalog::LookupCatalog::MusicBrainz,
                    "release-1".to_string(),
                ),
                partners: vec![],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .expect("the pick reads the release");
    assert_eq!(host.count_containing(ARTIST), 0, "the pick asks for no person");
    MusicBrainzPick { handle, key, host, waits, _tmp: tmp }
}

impl MusicBrainzPick {
    /// Have MusicBrainz turn every later request for the person away, naming
    /// `zone`.
    fn refuse_person(&self, zone: &str) {
        let headers = format!("x-ratelimit-zone: {zone}\r\nretry-after: 1\r\n");
        self.host.reroute_with_headers(ARTIST, 503, &headers);
    }

    /// Have MusicBrainz answer every later request for the person.
    fn answer_person(&self) {
        self.host.reroute(ARTIST, 200, r#"{"id":"mb-artist-1","name":"Artist Name"}"#);
    }

    async fn standing_step(&self) -> Option<ImportStep> {
        let runtime = self.handle.candidate_runtime(&self.key).await.unwrap();
        runtime.and_then(|runtime| runtime.import).map(|import| import.step)
    }
}

/// The preparation steps `import_id` reports, up to the first that is `last`.
async fn steps_until(
    events: &mut crate::ImportEvents,
    import_id: &str,
    last: PrepareStep,
) -> Vec<PrepareStep> {
    let mut steps = Vec::new();
    while steps.last() != Some(&last) {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the step is reported")
            .expect("the import event stream remains open");
        match event {
            ImportEvent::ImportProgress {
                progress: ImportProgress::Preparing { import_id: reported, step },
                ..
            } if reported == import_id => steps.push(step),
            _ => {}
        }
    }
    steps
}

/// While the servers turn everyone away the import says MusicBrainz is busy,
/// once for the row, and says its step again once they answer.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_says_musicbrainz_is_busy_while_a_row_of_refusals_lasts() {
    let pick = picked_musicbrainz_release().await;
    pick.refuse_person("global");
    pick.host.hold(ARTIST);
    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();

    // The first refusal begins the row, and the second goes on with it.
    pick.host.wait_for_request(ARTIST, 1).await;
    pick.host.let_one_through();
    pick.host.wait_for_request(ARTIST, 2).await;
    assert_eq!(
        steps_until(&mut events, &import_id, PrepareStep::MusicBrainzBusy).await,
        [
            PrepareStep::ValidatingSourceFiles,
            PrepareStep::LookingUpPeople,
            PrepareStep::MusicBrainzBusy
        ],
    );
    assert_eq!(
        pick.standing_step().await,
        Some(ImportStep::Preparing(PrepareStep::MusicBrainzBusy))
    );

    pick.answer_person();
    pick.host.let_one_through();
    pick.host.wait_for_request(ARTIST, 3).await;
    pick.host.release();

    assert_eq!(
        steps_until(&mut events, &import_id, PrepareStep::LookingUpPeople).await,
        [PrepareStep::LookingUpPeople],
        "the row is said once, and the step follows it"
    );
    await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("import failed: {error}"));
    shut_down(pick.handle).await;
}

/// A refusal of this address for its own rate is waited out under the step's
/// own words.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_keeps_its_step_while_this_address_is_over_its_rate() {
    let pick = picked_musicbrainz_release().await;
    pick.refuse_person("per-ip");
    pick.host.hold(ARTIST);
    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();

    pick.host.wait_for_request(ARTIST, 1).await;
    pick.host.let_one_through();
    pick.host.wait_for_request(ARTIST, 2).await;
    pick.answer_person();
    pick.host.let_one_through();
    pick.host.wait_for_request(ARTIST, 3).await;
    pick.host.release();

    let mut busy = false;
    loop {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the import reports its result")
            .expect("the import event stream remains open");
        let ImportEvent::ImportProgress { progress, .. } = event else {
            continue;
        };
        match progress {
            ImportProgress::Preparing { step: PrepareStep::MusicBrainzBusy, .. } => busy = true,
            ImportProgress::Complete { import_id: completed, .. } if completed == import_id => {
                break
            }
            ImportProgress::Failed { error, .. } => panic!("import failed: {error}"),
            _ => {}
        }
    }
    assert!(!busy, "MusicBrainz is not busy when it refuses this address's rate");
    shut_down(pick.handle).await;
}

/// Cancel ends an import that waits out a refusal of everyone: nothing more
/// is asked, and the candidate is no longer importing.
#[tokio::test(flavor = "multi_thread")]
async fn cancelling_ends_an_import_waiting_on_a_busy_musicbrainz() {
    let pick = picked_musicbrainz_release().await;
    pick.refuse_person("global");
    // The wait the refusal asks for never passes.
    pick.waits.hold_waits();
    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();
    steps_until(&mut events, &import_id, PrepareStep::MusicBrainzBusy).await;

    pick.handle.cancel_import(&pick.key).await.unwrap();

    loop {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the cancelled import says it ended")
            .expect("the import event stream remains open");
        if let ImportEvent::ImportProgress {
            progress: ImportProgress::Cancelled { import_id: cancelled },
            ..
        } = event
        {
            assert_eq!(cancelled, import_id);
            break;
        }
    }
    assert_eq!(pick.standing_step().await, None);
    assert_eq!(pick.host.count_containing(ARTIST), 1, "the refused request is not sent again");
    shut_down(pick.handle).await;
}
