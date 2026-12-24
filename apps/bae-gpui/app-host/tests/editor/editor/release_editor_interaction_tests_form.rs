//! A field of the release's facts sends what the person typed when they press Return.

use gpui::TestAppContext;

use super::release_editor_interaction_tests_pressing::{commits_text, sent_field};

#[gpui::test]
async fn commits_pressing_year(_cx: &mut TestAppContext) {
    let sent = sent_field(bae_gpui_bae_kit::BridgeCandidateEditField::PressingYear, "2004");
    commits_text("release-year", "2004", sent).await;
}
