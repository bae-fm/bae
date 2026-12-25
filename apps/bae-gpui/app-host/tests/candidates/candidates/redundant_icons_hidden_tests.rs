use bae_gpui_import_window::ImportFolderNameLine;
use gpui::{IntoElement, TestAppContext};

use crate::{stage, FakeApp};
use bae_gpui_fake_core::FakeBridgeHost;

#[gpui::test]
async fn folder_name_line(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let mut window = stage::stage(&app, |_, cx| {
        ImportFolderNameLine { folder_name: "Blue Room".into(), theme: stage::theme() }
            .element(cx)
            .into_any_element()
    })
    .await;
    window.activate_accessibility();
    window.visual.update(|window, _| window.refresh());
    app.cx.run_until_parked();
    let images: Vec<_> =
        window.read_in_order().into_iter().filter(|node| node["aria"]["role"] == "Image").collect();
    assert!(images.is_empty(), "the folder glyph is listed: {images:?}");
    stage::close(window);
    app.finish();
}
