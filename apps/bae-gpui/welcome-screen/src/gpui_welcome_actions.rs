use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton,
};
use gpui::{
    div, px, AnyElement, App, Entity, IntoElement, ParentElement, Pixels, RenderOnce, Styled,
    Window,
};

use crate::{WelcomeChoice, WelcomeChoose};

/// The width the buttons share.
const WIDTH: Pixels = px(240.);

/// The welcome window's actions: Create new library… as the default action over Scan code and
/// Enter code.
#[derive(IntoElement)]
pub struct GpuiWelcomeActions {
    pub disabled: bool,
    pub choose: WelcomeChoose,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let create = text!(strings, Localizable, "Create new library…").into_owned();
        let scan = text!(strings, Localizable, "Scan code").into_owned();
        let enter = text!(strings, Localizable, "Enter code").into_owned();
        let create = ActionButton {
            id: "welcome-create",
            label: create,
            choice: WelcomeChoice::Create,
            kind: ButtonKind::Primary,
            action: ButtonAction::Default,
        };
        let code = |id, label, choice| ActionButton {
            id,
            label,
            choice,
            kind: ButtonKind::Secondary,
            action: ButtonAction::Press,
        };
        let scan = code("welcome-scan-code", scan, WelcomeChoice::ScanCode);
        let enter = code("welcome-enter-code", enter, WelcomeChoice::EnterCode);
        // A block around it, since a button that fills its width also grows along a column.
        let create = div().child(self.button(create, window, cx));
        let scan = div().flex_1().child(self.button(scan, window, cx));
        let enter = div().flex_1().child(self.button(enter, window, cx));
        div()
            .w(WIDTH)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(create)
            .child(div().flex().gap(ThemeSpace::RELATED).child(scan).child(enter))
    }
}

/// One of the actions, as its button shows it.
struct ActionButton {
    id: &'static str,
    label: String,
    choice: WelcomeChoice,
    kind: ButtonKind,
    action: ButtonAction,
}

impl GpuiWelcomeActions {
    fn button(&self, button: ActionButton, window: &mut Window, cx: &mut App) -> AnyElement {
        let ActionButton { id, label, choice, kind, action } = button;
        let focus = kept_focus(id, window, cx);
        let choose = self.choose.clone();
        GpuiButton {
            fills_width: true,
            ..GpuiButton::new(kind, ButtonSize::Large, ButtonTone::Inherited)
        }
        .element(
            Control::new(id, label, &focus).enabled(!self.disabled),
            self.theme,
            action,
            move |window, cx| choose(choice.clone(), window, cx),
            cx,
        )
    }
}
