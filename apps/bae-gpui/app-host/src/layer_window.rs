//! A test window whose view opens menus, popovers and alerts.

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::test_strings::strings_in;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, FocusHandle, Render, Window};

use crate::{component_window::ComponentWindow, FakeApp};

/// What a view under test takes from its window.
pub struct LayerParts {
    /// The window root's focus, which has the keys until the view moves them.
    pub root: FocusHandle,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

/// A component window whose view takes the window's parts.
pub struct LayerWindow<V: Render> {
    pub view: Entity<V>,
    pub component: ComponentWindow<V>,
}

impl<V: Render> LayerWindow<V> {
    /// Open a window in `language` that draws the view `view` makes of the window's parts.
    pub async fn open(
        language: &'static str,
        view: impl FnOnce(LayerParts, &mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        Self::open_in(app, language, view).await
    }

    /// [`Self::open`] in an app whose fake core the test has taken answers from.
    pub async fn open_in(
        app: FakeApp,
        language: &'static str,
        view: impl FnOnce(LayerParts, &mut Window, &mut Context<V>) -> V + 'static,
    ) -> Self {
        let component = ComponentWindow::open_in(app, move |window, cx| {
            let theme = GpuiTheme::resolve(Default::default(), window.appearance());
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let strings = strings_in(language).into_entity(cx);
            let root = cx.focus_handle();
            window.focus(&root, cx);
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            view(LayerParts { root, stack, theme, strings }, window, cx)
        })
        .await;
        let handle = component.window;
        let view = component
            .app
            .cx
            .update(|cx| handle.update(cx, |_, _, cx| cx.entity()))
            .expect("the window is open");
        Self { view, component }
    }

    /// Run `input`, which takes at most `draws` draws, for the reason `why`.
    pub fn input(
        &mut self,
        name: &'static str,
        draws: usize,
        why: &'static str,
        input: impl FnOnce(&mut HarnessWindow),
    ) {
        self.component.counted(WorkBudget::discrete(name).allow_draws(draws, why), input);
    }

    pub fn close(self) {
        self.component.finish();
    }
}
