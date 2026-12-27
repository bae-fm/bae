use std::{
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    theme::GpuiWindowTheme,
    BridgeError, BridgeErrorCategory, BridgeOutputKind, BridgeOutputOp, BridgeOutputState,
    BridgeQueuedRelease, BridgeTransfersFastValue, RecordingBugReporter,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::output_store::OutputStore;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{ExportPercentLabel, GpuiOutputRow};
use gpui::{div, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::{
    gpui_transfer_queue_rate::answered,
    scenes::{component, preview, ComponentDraw},
};

const RELEASE: &str = "rel-glass-harbor";

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.output-row.queued", |window, cx| {
        draw(BridgeOutputState::Queued, BridgeOutputKind::Export, window, cx)
    }),
    component("gpui.component.output-row.exporting", |window, cx| {
        draw(BridgeOutputState::Active, BridgeOutputKind::Export, window, cx)
    }),
    component("gpui.component.output-row.failed", |window, cx| {
        let error = BridgeError::diagnostic(
            BridgeErrorCategory::Internal,
            "The destination folder is not writable.",
        );
        let failed = BridgeOutputState::Failed { error };
        draw(failed, BridgeOutputKind::Export, window, cx)
    }),
    component("gpui.component.output-row.save", |window, cx| {
        let save = BridgeOutputKind::Save { preset_name: "FLAC".into() };
        draw(BridgeOutputState::Queued, save, window, cx)
    }),
];

fn draw(
    state: BridgeOutputState,
    kind: BridgeOutputKind,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let shown = window.use_keyed_state("output-row", cx, |window, cx| {
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let outputs = cx.new(|_| OutputStore::default());
        let feed = outputs.read(cx).percents().fed(
            answered(RELEASE, BridgeTransfersFastValue::ExportPercent { percent: 62 }),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            |error, _: &mut App| panic!("{error}"),
            cx,
        );
        let source = outputs.read(cx).export_progress(RELEASE);
        let report_bug: Rc<dyn Fn(AppBug)> = Rc::new(|bug| panic!("{bug}"));
        let percent: Entity<ExportPercentLabel> = cx.new(|cx| {
            ExportPercentLabel::new(&source, theme.clone(), strings.clone(), report_bug, cx)
        });
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme, strings.clone(), true, window, cx));
        let focus = [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()];
        (Rc::new(feed), percent, stack, strings, focus)
    });
    let (_, percent, presentations, strings, focus) = shown.read(cx).clone();
    let [cancel_focus, details_focus, failure_cancel_focus] = focus;
    let percent = matches!(state, BridgeOutputState::Active).then_some(percent);
    let op = BridgeOutputOp {
        release_id: RELEASE.into(),
        target_dir: "/Music/Exports".into(),
        file_count: 9,
        total_size: 356_000_000,
        release: Some(BridgeQueuedRelease { title: "Glass Harbor".into() }),
        created_at: 0,
        state,
        kind,
    };
    let row = GpuiOutputRow {
        op: &op,
        now: SystemTime::UNIX_EPOCH + Duration::from_secs(60),
        percent,
        cancel_focus,
        details_focus,
        failure_cancel_focus,
        on_cancel: Rc::new(|_, _| ()),
        presentations,
    }
    .element(look.theme(), &strings, window, cx);
    preview(div().w_full().child(row))
}
