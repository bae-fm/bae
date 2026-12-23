use std::sync::Arc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeError, BridgeRestoreCodeShare};
use bae_gpui_bae_kit_services::{RestoreCodeCalls, RestoreCodeReveal};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::GpuiRestoreCode;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

/// The fixed code the design system draws.
const CODE: &str = "CVR1-\
    UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XTPLPFT7V4SEH2KVJ72C\
    EUVW75EFR6EDT4SYWB5WKH7DNSIPZZ7FK4ZRI3R2WYOJFLJOOA7LQSAJ2XUID5ZZ\
    ZZG6ZDMEN4KHVDGAJGXBENYJQWX6HH7566TFJGVQ6KBNXJBTFQXKWOVOMPZOM7WB\
    BR6QMW4WXFOGO6MVN6A6WFHYM6L3VFZ5ZFKKIBJ5J6WJIBAGI3MNB";

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.restore-code.hidden", |w, cx| draw(false, false, w, cx)),
    component("gpui.component.restore-code.shown", |w, cx| draw(true, false, w, cx)),
    component("gpui.component.restore-code.s3", |w, cx| draw(false, true, w, cx)),
];

struct Share;

impl RestoreCodeCalls for Share {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        // The prefix is its own group, and the rest run in fours.
        let (prefix, rest) = CODE.split_at(5);
        let mut groups = vec![prefix.trim_end_matches('-').to_owned()];
        groups.extend(
            rest.as_bytes().chunks(4).map(|group| String::from_utf8_lossy(group).into_owned()),
        );
        let last = groups.len() - 1;
        let masked_groups =
            groups
                .iter()
                .enumerate()
                .map(|(index, group)| {
                    if index < 2 || index == last {
                        group.clone()
                    } else {
                        "••••".to_owned()
                    }
                })
                .collect();
        Ok(BridgeRestoreCodeShare { code: groups.join(" "), masked_groups, qr_text: CODE.into() })
    }
}

fn draw(shown: bool, s3: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let code = window.use_keyed_state("restore-code", cx, |_, cx| {
        let reveal = cx.new(|_| RestoreCodeReveal::default());
        reveal.update(cx, |reveal, cx| {
            reveal.open(Arc::new(Share), &UnansweredCount::default(), cx);
        });
        let strings = cx.new(|_| look.strings());
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let shared = reveal.clone();
        let view = cx.new(|cx| {
            let mut view =
                GpuiRestoreCode::new(shared, strings, theme, |_, _, _| (), |_, _, _| (), cx);
            view.needs_s3_key = s3;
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
