use bae_gpui_app_host::import_fixtures::live;
use bae_gpui_bae_kit::{
    BridgeImportPhase, BridgeImportStep, BridgePrepareStep, BridgeTriageRowStatus,
    BridgeTriageStateLine,
};
use gpui::TestAppContext;

use super::import_rows::{done_from_tags_row, line, ImportRows};

#[gpui::test]
async fn queued_done_row(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.input.activate_accessibility();
    let view = rows.row(done_from_tags_row());
    let drawn = |rows: &mut ImportRows, status| {
        let mut row = done_from_tags_row();
        row.live = live(status);
        rows.show(&view, row, false);
        let height = rows.app.cx.read(|cx| view.read(cx).height());
        (rows.names("ProgressIndicator").len(), height)
    };
    let idle = drawn(&mut rows, None);
    let queued = drawn(&mut rows, Some(BridgeTriageRowStatus::QueuedToImport));
    let step = BridgeImportStep::Running { phase: BridgeImportPhase::ReadingFiles };
    let running = drawn(&mut rows, line(BridgeTriageStateLine::Importing { step }));

    assert_eq!(queued.0, 0);
    assert_eq!(queued.1, idle.1);
    assert_eq!(running.0, 1);
    rows.finish();
}

/// An import or an identification kept waiting says MusicBrainz is busy: the import on its
/// step's line, which has a bar, and the identification on a line of words.
#[gpui::test]
async fn busy_musicbrainz_row(_cx: &mut TestAppContext) {
    let busy = "MusicBrainz is busy. Waiting…";
    let mut rows = ImportRows::open().await;
    rows.input.activate_accessibility();
    let view = rows.row(done_from_tags_row());
    let step = BridgeImportStep::Preparing { step: BridgePrepareStep::MusicBrainzBusy };
    let mut row = done_from_tags_row();
    row.live = live(line(BridgeTriageStateLine::Importing { step }));
    rows.show(&view, row, false);
    assert_eq!(rows.names("ProgressIndicator"), [busy]);

    let mut row = done_from_tags_row();
    row.live = live(line(BridgeTriageStateLine::MusicBrainzBusy));
    rows.show(&view, row, false);
    assert!(rows.names("ProgressIndicator").is_empty());
    assert!(rows.input.painted_words().iter().any(|words| words == busy));
    rows.finish();
}
