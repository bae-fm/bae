//! The window a component's interaction test opens.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    theme::{AccentChoice, GpuiTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Render, Window, WindowAppearance, WindowHandle};

use crate::FakeApp;

/// The dark theme that component tests draw with, in `accent`.
pub(crate) fn dark_theme(accent: AccentChoice) -> GpuiTheme {
    GpuiTheme::resolve(
        GpuiAppearance { mode: GpuiAppearanceMode::Dark, accent, tone: SurfaceTone::Midnight },
        WindowAppearance::Dark,
    )
}

/// An 800 by 600 window of one view, active and settled, on an empty device.
pub(crate) struct ComponentWindow<View: Render> {
    pub(crate) app: FakeApp,
    pub(crate) input: HarnessWindow,
    pub(crate) window: WindowHandle<View>,
    pub(crate) counter: ViewWorkCounter,
}

impl<View: Render> ComponentWindow<View> {
    pub(crate) async fn open(
        build: impl FnOnce(&mut Window, &mut Context<View>) -> View + 'static,
    ) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let (counter, opening) = app.cx.update(|cx| {
            let counter = ViewWorkCounter::install(cx);
            let opening = cx
                .open_window(Default::default(), move |window, cx| cx.new(|cx| build(window, cx)));
            (counter, opening)
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window, counter }
    }

    /// Send the person's input and hold the work it causes to a discrete input's budget.
    pub(crate) fn input(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counter.take();
        action(&mut self.input);
        self.check(label);
    }

    /// Change the view as its caller would, within a discrete input's budget.
    pub(crate) fn update(
        &mut self,
        label: &'static str,
        change: impl FnOnce(&mut View, &mut Window, &mut Context<View>),
    ) {
        self.counter.take();
        self.app.cx.update(|cx| self.window.update(cx, change)).unwrap();
        self.check(label);
    }

    fn check(&mut self, label: &'static str) {
        self.app.settle().unwrap();
        WorkBudget::discrete(label).check(&self.counter.take()).unwrap();
    }

    pub(crate) fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}
