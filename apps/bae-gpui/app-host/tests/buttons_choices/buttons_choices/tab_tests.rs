use super::*;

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
        let button = GpuiButton::default().element(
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

#[gpui::test]
async fn space_acts_once_on_the_control_that_tab_reaches(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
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
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    let button = input.visual.debug_bounds("press").unwrap();
    let checkbox = input.visual.debug_bounds("check").unwrap();
    let acted = || {
        app.cx.read(|cx| {
            let view = window.read(cx).unwrap();
            (view.presses, view.changes, view.checked)
        })
    };
    assert!(quads_around(&mut input, button).is_empty());
    assert!(quads_around(&mut input, checkbox).is_empty());

    counter.take();
    input.shortcut("tab");
    app.settle().unwrap();
    WorkBudget::discrete("Tab to the button").check(&counter.take()).unwrap();
    assert!(!quads_around(&mut input, button).is_empty());
    assert!(quads_around(&mut input, checkbox).is_empty());

    input.press_space();
    app.settle().unwrap();
    WorkBudget::discrete("Press Space on the button").check(&counter.take()).unwrap();
    assert_eq!(acted(), (1, 0, false));

    input.shortcut("tab");
    app.settle().unwrap();
    WorkBudget::discrete("Tab to the checkbox").check(&counter.take()).unwrap();
    assert!(quads_around(&mut input, button).is_empty());
    assert!(!quads_around(&mut input, checkbox).is_empty());

    input.press_space();
    app.settle().unwrap();
    WorkBudget::discrete("Press Space on the checkbox").check(&counter.take()).unwrap();
    assert_eq!(acted(), (1, 1, true));

    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
