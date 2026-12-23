use bae_gpui_fake_core::FakeLibrary;
use gpui::TestAppContext;

use super::Settings;

#[gpui::test]
async fn paused_uploads_mark_transfers_in_the_sidebar(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.seed.as_mut().expect("the fake library has a seed").uploads_paused = true;
    let mut settings = Settings::open(library).await;

    settings.node("Tab", "Transfers, Uploads paused");
    settings.finish();
}
