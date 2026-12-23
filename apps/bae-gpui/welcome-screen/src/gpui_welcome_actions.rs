use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, ButtonKind, ButtonSize, GpuiButton};
use gpui::{div, px, App, Entity, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window};

use crate::{failure_notice::focus_of, WelcomeChoice, WelcomeChoose};

/// The width the buttons share.
const WIDTH: Pixels = px(240.);

/// The welcome window's actions: Create new library… as the default action.
#[derive(IntoElement)]
pub struct GpuiWelcomeActions {
    pub disabled: bool,
    pub choose: WelcomeChoose,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = text!(self.strings.read(cx), Localizable, "Create new library…");
        let focus = focus_of("welcome-create", window, cx);
        let choose = self.choose;
        div().w(WIDTH).flex().flex_col().child(
            GpuiButton {
                kind: ButtonKind::Primary,
                size: ButtonSize::Large,
                fills_width: true,
                ..Default::default()
            }
            .element(
                Control::new("welcome-create", label, &focus).enabled(!self.disabled),
                self.theme,
                ButtonAction::Default,
                move |window, cx| choose(WelcomeChoice::Create, window, cx),
                cx,
            ),
        )
    }
}
