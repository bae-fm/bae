use bae_gpui_bae_kit::{BridgeDownloadQueueActivity, BridgeTransferBatch};
use gpui::TestAppContext;

use super::Activity;

#[gpui::test]
async fn the_panel_names_a_move_to_this_computer(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.push("Deliver the Moving line", |sync| {
        sync.moving.owe(Ok(Some(BridgeDownloadQueueActivity {
            batch: BridgeTransferBatch { done: 0, total: 1 },
            wait: None,
            paused: false,
        })))
    });
    activity.open_panel();
    assert!(activity.words().contains(&"Moving to This computer".to_owned()));
    activity.finish();
}
