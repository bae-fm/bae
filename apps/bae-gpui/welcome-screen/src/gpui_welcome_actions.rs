use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, ButtonKind, ButtonSize, GpuiButton};
use gpui::{
    div, px, AnyElement, App, Entity, IntoElement, ParentElement, Pixels, RenderOnce, Styled,
    Window,
};

use crate::{failure_notice::focus_of, WelcomeChoice, WelcomeChoose};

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
        let create = Self::button(
            "welcome-create",
            create,
            WelcomeChoice::Create,
            ButtonKind::Primary,
            ButtonAction::Default,
            self.disabled,
            &self.choose,
            self.theme,
            window,
            cx,
        );
        let mut beside = |id, label, choice| {
            div().flex_1().child(Self::button(
                id,
                label,
                choice,
                ButtonKind::Secondary,
                ButtonAction::Press,
                self.disabled,
                &self.choose,
                self.theme,
                window,
                cx,
            ))
        };
        let scan = beside("welcome-scan-code", scan, WelcomeChoice::ScanCode);
        let enter = beside("welcome-enter-code", enter, WelcomeChoice::EnterCode);
        div()
            .w(WIDTH)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(create)
            .child(div().flex().gap(ThemeSpace::RELATED).child(scan).child(enter))
    }
}

impl GpuiWelcomeActions {
    #[allow(clippy::too_many_arguments)]
    fn button(
        id: &'static str,
        label: String,
        choice: WelcomeChoice,
        kind: ButtonKind,
        action: ButtonAction,
        disabled: bool,
        choose: &WelcomeChoose,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let focus = focus_of(id, window, cx);
        let choose = choose.clone();
        GpuiButton { kind, size: ButtonSize::Large, fills_width: true, ..Default::default() }
            .element(
                Control::new(id, label, &focus).enabled(!disabled),
                theme,
                action,
                move |window, cx| choose(choice.clone(), window, cx),
                cx,
            )
    }
}
