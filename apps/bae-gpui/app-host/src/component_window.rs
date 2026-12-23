//! The window a component's interaction test opens.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    theme::{AccentChoice, GpuiTheme, SurfaceTone},
};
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
}

impl<View: Render> ComponentWindow<View> {
    pub(crate) async fn open(
        build: impl FnOnce(&mut Window, &mut Context<View>) -> View + 'static,
    ) -> Self {
        Self::open_in(FakeApp::open(FakeBridgeHost::empty_device()).await, build).await
    }

    /// [`Self::open`] in an app whose fake core the test has taken answers from.
    pub(crate) async fn open_in(
        app: FakeApp,
        build: impl FnOnce(&mut Window, &mut Context<View>) -> View + 'static,
    ) -> Self {
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| cx.new(|cx| build(window, cx)))
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window }
    }

    /// Send the person's input and hold the work it causes to a discrete input's budget.
    pub(crate) fn input(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counted(WorkBudget::discrete(label), action);
    }

    /// [`FakeApp::counted`] for input to this window.
    pub(crate) fn counted(&mut self, budget: WorkBudget, action: impl FnOnce(&mut HarnessWindow)) {
        let input = &mut self.input;
        self.app.counted(budget, |_| action(input));
    }

    /// Change the view as its caller would, within a discrete input's budget.
    pub(crate) fn update(
        &mut self,
        label: &'static str,
        change: impl FnOnce(&mut View, &mut Window, &mut Context<View>),
    ) {
        let window = self.window;
        self.app.counted(WorkBudget::discrete(label), |app| {
            app.cx.update(|cx| window.update(cx, change)).unwrap();
        });
    }

    pub(crate) fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}
