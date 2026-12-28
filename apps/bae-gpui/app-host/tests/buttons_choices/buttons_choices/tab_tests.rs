use super::*;
use crate::component_window::ComponentWindow;

struct TabbedControls {
    root: FocusHandle,
    button: FocusHandle,
    checkbox: FocusHandle,
    presses: usize,
    checked: bool,
    changes: usize,
    theme: GpuiTheme,
}

impl Render for TabbedControls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let press = cx.listener(|view, _: &(), _, cx| {
            view.presses += 1;
            cx.notify();
        });
        let button =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("press", "Press", &self.button),
                    self.theme,
                    ButtonAction::Press,
                    move |window, cx| press(&(), window, cx),
                    cx,
                );
        let checkbox = GpuiCheckbox {
            control: Control::new("check", "Check", &self.checkbox),
            checked: self.checked,
            alert: false,
            theme: self.theme,
        }
        .on_change(
            cx.listener(|view, checked: &bool, _, cx| {
                view.checked = *checked;
                view.changes += 1;
                cx.notify();
            }),
            cx,
        );
        ViewWorkCounter::root(
            focus::window_root(div().p_4().flex().gap_4(), &self.root)
                .child(button)
                .child(checkbox),
            cx,
        )
    }
}

fn acted(window: &ComponentWindow<TabbedControls>) -> (usize, usize, bool) {
    window.app.cx.read(|cx| {
        let view = window.window.read(cx).unwrap();
        (view.presses, view.changes, view.checked)
    })
}

#[gpui::test]
async fn space_acts_once_on_the_control_that_tab_reaches(_cx: &mut TestAppContext) {
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let mut window = ComponentWindow::open(move |window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        TabbedControls {
            root,
            button: cx.focus_handle(),
            checkbox: cx.focus_handle(),
            presses: 0,
            checked: false,
            changes: 0,
            theme,
        }
    })
    .await;
    let button = window.input.visual.debug_bounds("press").unwrap();
    let checkbox = window.input.visual.debug_bounds("check").unwrap();
    assert!(quads_around(&mut window.input, button).is_empty());
    assert!(quads_around(&mut window.input, checkbox).is_empty());

    window.input("Tab to the button", |input| input.shortcut("tab"));
    assert!(!quads_around(&mut window.input, button).is_empty());
    assert!(quads_around(&mut window.input, checkbox).is_empty());

    window.input("Press Space on the button", |input| input.press_space());
    assert_eq!(acted(&window), (1, 0, false));

    window.input("Tab to the checkbox", |input| input.shortcut("tab"));
    assert!(quads_around(&mut window.input, button).is_empty());
    assert!(!quads_around(&mut window.input, checkbox).is_empty());

    window.input("Press Space on the checkbox", |input| input.press_space());
    assert_eq!(acted(&window), (1, 1, true));

    window.finish();
}
