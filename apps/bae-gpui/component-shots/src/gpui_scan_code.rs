use std::rc::Rc;

use bae_gpui_components::GpuiScanCode;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.scan-code.default", |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let code = GpuiScanCode {
            instruction: "Scan the QR code on their device, or share the code.".into(),
            qr: "bae-pairing-4F7K-2M9Q".into(),
            code: "4F7K-2M9Q".into(),
            share: Some(Rc::new(|_, _, _| ())),
            report_bug: Rc::new(|bug| panic!("{bug}")),
        };
        preview(code.element(look.theme(), &look.strings(), window, cx))
    })];
