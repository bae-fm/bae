//! A release editor's save while MusicBrainz refuses its lookup of the person
//! it creates: the save's row says that MusicBrainz is busy while the servers
//! turn everyone away, and the person's stop ends the save before it writes.

use super::release_edit_tests::{insert_editable_tracks, make_mb_release_for_re_identify};
use crate::manager::tests::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::records::LookupRef;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_host::FakeHost;
use std::sync::Arc;

/// The request for the person the applied release credits.
const ARTIST: &str = "artist/mb-artist-1";

/// A library release whose editor applied a MusicBrainz release crediting one
/// person the library doesn't hold, not saved yet.
struct AppliedRelease {
    /// Held while the editor runs on it.
    _test: TestManager,
    editor: bae_import::ReleaseEditor,
    form: bae_import::ReleaseEditForm,
    host: FakeHost,
    /// The clock the waits between requests pass on: each passes as it is
    /// armed until the test holds them.
    waits: Arc<coven::PollingClock>,
    _tmp: TestFolder,
}

async fn applied_musicbrainz_release() -> AppliedRelease {
    let host = FakeHost::start().await;
    let waits =
        Arc::new(coven::PollingClock::new(Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH))));
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("coverartarchive.org", host.base_url())
        .on_clock(waits.clone());
    let response = make_mb_release_for_re_identify("release-1", "group-1", 2);
    host.route("ws/2/release-group/group-1", 200, r#"{"id":"group-1"}"#);
    host.route("ws/2/release/release-1", 200, serde_json::to_vec(&response).unwrap());
    let (test, tmp) = setup_test_manager_over(
        Arc::new(coven::SystemClock),
        bae_diagnostics::Diagnostics::noop(),
        FakeCatalogs::over(http.clone()),
        http,
    )
    .await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    insert_editable_tracks(manager, &release.id, 2).await;
    let editor = test.library.release_editor();
    let form = editor.open_release_edit(&release.id).await.unwrap();
    let form = editor
        .apply_release_edit_catalog(
            form,
            &bae_identify::PressingLink {
                record: LookupRef::new(LookupCatalog::MusicBrainz, "release-1"),
                partners: vec![],
            },
            &bae_import::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
    assert_eq!(host.count_containing(ARTIST), 0, "the apply asks for no person");
    AppliedRelease { _test: test, editor, form, host, waits, _tmp: tmp }
}

impl AppliedRelease {
    /// Save the form, the save's wait followed by `wait`.
    fn save(
        &self,
        wait: bae_import::ReleaseSaveWait,
    ) -> tokio::task::JoinHandle<Result<bae_import::ReleaseEditForm, bae_import::ReleaseEditError>>
    {
        let (editor, form) = (self.editor.clone(), self.form.clone());
        bae_util::test_spawn::task(async move {
            editor
                .save_release_edit(
                    form,
                    bae_import::GonePick::Unpick,
                    bae_import::LostTrackData::Refuse,
                    Some(&wait),
                )
                .await
        })
    }

    /// Have MusicBrainz turn every later request for the person away from
    /// everyone.
    fn refuse_person(&self) {
        let headers = "x-ratelimit-zone: global\r\nretry-after: 1\r\n";
        self.host.reroute_with_headers(ARTIST, 503, headers);
    }

    /// The release's album title as the library holds it now.
    async fn held_title(&self) -> String {
        let release_id = &self.form.release_id;
        let held = self.editor.open_release_edit(release_id).await.unwrap();
        held.edit.album_title
    }
}

/// Pull from `waiting` until it says `wanted`.
async fn wait_until(waiting: &bae_store::live_query::LiveValues<bool>, wanted: bool) {
    tokio::time::timeout(HANG_GUARD, async {
        while waiting.next().await.expect("the query reads") != wanted {}
    })
    .await
    .unwrap_or_else(|_| panic!("the save's wait never read {wanted}"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_save_a_busy_musicbrainz_keeps_waiting_says_so_and_stops() {
    let applied = applied_musicbrainz_release().await;
    let before = applied.held_title().await;
    applied.refuse_person();
    // The wait the refusal asks for never passes.
    applied.waits.hold_waits();
    let save = applied.editor.new_release_save();
    let waiting = applied.editor.subscribe_release_save_wait(&save);
    wait_until(&waiting, false).await;
    let wait = bae_import::ReleaseSaveWait::new(save);
    let saving = applied.save(wait.clone());
    wait_until(&waiting, true).await;

    wait.stop();

    let answered = tokio::time::timeout(HANG_GUARD, saving)
        .await
        .expect("the stopped save ends")
        .expect("the save does not panic");
    assert!(matches!(answered, Err(bae_import::ReleaseEditError::Stopped)), "{answered:?}");
    wait_until(&waiting, false).await;
    assert_eq!(applied.held_title().await, before, "the stopped save wrote nothing");
    assert_eq!(applied.host.count_containing(ARTIST), 1, "the refused request is not sent again");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_save_writes_once_a_busy_musicbrainz_answers() {
    let applied = applied_musicbrainz_release().await;
    applied.refuse_person();
    applied.host.hold(ARTIST);
    let save = applied.editor.new_release_save();
    let waiting = applied.editor.subscribe_release_save_wait(&save);
    let saving = applied.save(bae_import::ReleaseSaveWait::new(save));
    applied.host.wait_for_request(ARTIST, 1).await;
    applied.host.let_one_through();
    applied.host.wait_for_request(ARTIST, 2).await;
    wait_until(&waiting, true).await;

    applied.host.reroute(ARTIST, 200, r#"{"id":"mb-artist-1","name":"Artist Name"}"#);
    applied.host.let_one_through();
    applied.host.wait_for_request(ARTIST, 3).await;
    applied.host.release();

    tokio::time::timeout(HANG_GUARD, saving)
        .await
        .expect("the save ends")
        .expect("the save does not panic")
        .expect("the save writes");
    wait_until(&waiting, false).await;
    assert_eq!(applied.held_title().await, "Album Title");
}
