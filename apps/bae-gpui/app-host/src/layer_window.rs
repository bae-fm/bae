//! A test window whose view opens menus, popovers and alerts.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, FocusHandle, Render, Window};

use crate::{test_strings::strings_in, FakeApp};

/// What a view under test takes from its window.
pub(crate) struct LayerParts {
    /// The window root's focus, which has the keys until the view moves them.
    pub root: FocusHandle,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

/// A started app over the fake core, with an active window that draws `view`.
pub(crate) struct LayerWindow<V> {
    pub view: Entity<V>,
    pub window: HarnessWindow,
    pub counter: ViewWorkCounter,
    pub app: FakeApp,
}

impl<V: Render + 'static> LayerWindow<V> {
    /// Open a window in `language` that draws the view `view` makes of the window's parts.
    pub(crate) async fn open(
        language: &'static str,
        view: impl FnOnce(LayerParts, &mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let (counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                    let theme = GpuiWindowTheme::fixed(theme, cx);
                    let strings = cx.new(|_| strings_in(language));
                    let root = cx.focus_handle();
                    window.focus(&root, cx);
                    let stack = cx.new(|cx| {
                        Presentations::new(
                            root.clone(),
                            theme.clone(),
                            strings.clone(),
                            true,
                            window,
                            cx,
                        )
                    });
                    view(LayerParts { root, stack, theme, strings }, window, cx)
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let handle = opening.await.unwrap();
        let view = app
            .cx
            .update(|cx| handle.update(cx, |_, _, cx| cx.entity()))
            .expect("the window is open");
        let mut window = HarnessWindow::new(handle.into(), &app.cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        app.settle().unwrap();
        counter.take();
        Self { view, window, counter, app }
    }

    /// Run `input`, which takes at most `draws` draws, for the reason `why`.
    pub(crate) fn input(
        &mut self,
        name: &'static str,
        draws: usize,
        why: &'static str,
        input: impl FnOnce(&mut HarnessWindow),
    ) {
        self.app.settle().unwrap();
        self.counter.take();
        input(&mut self.window);
        self.app.settle().unwrap();
        WorkBudget::discrete(name).allow_draws(draws, why).check(&self.counter.take()).unwrap();
    }

    pub(crate) fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}
