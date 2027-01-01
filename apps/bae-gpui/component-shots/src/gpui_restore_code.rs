use std::sync::Arc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeError, BridgeRestoreCodeShare};
use bae_gpui_bae_kit_services::{RestoreCodeCalls, RestoreCodeReveal};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::GpuiRestoreCode;
use bae_gpui_fixtures::settings::sync_page::{drawn_restore_code, s3_location};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.restore-code.hidden", |w, cx| draw(false, false, w, cx)),
    component("gpui.component.restore-code.shown", |w, cx| draw(true, false, w, cx)),
    component("gpui.component.restore-code.s3", |w, cx| draw(false, true, w, cx)),
];

struct Share;

impl RestoreCodeCalls for Share {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        Ok(drawn_restore_code())
    }
}

fn draw(shown: bool, s3: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let code = window.use_keyed_state("restore-code", cx, |_, cx| {
        let reveal = cx.new(|_| RestoreCodeReveal::default());
        reveal.update(cx, |reveal, cx| {
            reveal.open(Arc::new(Share), &UnansweredCount::default(), cx);
        });
        let strings = cx.new(|_| BaeShotLook::strings());
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        let shared = reveal.clone();
        let view = cx.new(|cx| {
            let mut view =
                GpuiRestoreCode::new(shared, strings, theme, |_, _, _| (), |_, _, _| (), cx);
            view.location = s3.then(s3_location);
            view
        });
        (reveal, view)
    });
    let (reveal, view) = code.read(cx).clone();
    if shown {
        reveal.update(cx, |reveal, cx| reveal.show(cx));
    }
    preview(view.into_any_element())
}
