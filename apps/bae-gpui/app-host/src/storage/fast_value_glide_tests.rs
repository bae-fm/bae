use std::sync::Arc;

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    RecordingBugReporter,
};
use bae_gpui_bae_kit_store::OutboxStore;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeOutbox;
use bae_gpui_storage_manager::GpuiProgressRing;
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_60_HZ_DRAWS};
use gpui::{
    div, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext,
    Window,
};

use super::inspector_window::push_share;
use crate::component_window::{dark_theme, ComponentWindow};

struct RingWindow {
    ring: Entity<GpuiProgressRing>,
}

impl Render for RingWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.ring.clone()), cx)
    }
}

/// A ring glides its stroke to each pushed share.
#[gpui::test]
async fn a_ring_glides(_cx: &mut TestAppContext) {
    let mut view = ComponentWindow::open(|_, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
        RingWindow { ring: cx.new(|cx| GpuiProgressRing::new(theme, cx)) }
    })
    .await;
    let line = view.app.host.line.clone();
    let FakeOutbox { files, .. } = FakeOutbox::new(&line);
    let shares = files.clone();
    let store = view.app.cx.new(|_| OutboxStore::new(false));
    let feed = store.read_with(&view.app.cx, |store, cx| {
        store.file_shares().fed(
            files,
            Arc::new(RecordingBugReporter::default()),
            |error, _| panic!("{error}"),
            cx,
        )
    });
    view.app.cx.update(|cx| cx.set_reduce_motion(false));
    let source = store.read_with(&view.app.cx, |store, _| store.file_share("file"));
    view.update("Follow one file", |view, _, cx| {
        view.ring.update(cx, |ring, cx| ring.follow(&source, cx));
    });

    let draws = |view: &mut ComponentWindow<RingWindow>, label, share| {
        let budget = WorkBudget::discrete(label)
            .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints");
        let counts = view.app.counted(budget, |_| push_share(&shares, "file", share));
        counts.values().map(|window| window.draws).sum::<usize>()
    };
    assert_eq!(draws(&mut view, "The file appears on the ring", 0.25), 1);
    assert!(draws(&mut view, "The ring glides to a later share", 0.75) > 1);
    assert_eq!(draws(&mut view, "A finished file shows at once", 1.), 1);
    drop(feed);
    view.finish();
}
