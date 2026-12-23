use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeCastReceiver, BridgeListedCastReceiver, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::cast_start::Connecting;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_now_playing::{CastRowPlace, GpuiCastRows};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement,
    Render, Styled, TestAppContext, Window,
};

use crate::{test_strings::strings_in, FakeApp};

type Calls = Rc<RefCell<Vec<String>>>;

#[derive(Clone, Copy)]
enum Place {
    Picker,
    Page,
}

struct Rows {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    place: Place,
    receivers: Vec<BridgeListedCastReceiver>,
    connecting: Option<Connecting>,
    calls: Calls,
}

impl Render for Rows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (casts, disconnects) = (self.calls.clone(), self.calls.clone());
        let rows = GpuiCastRows {
            place: match self.place {
                Place::Picker => CastRowPlace::Picker,
                Place::Page => CastRowPlace::Page { stack: self.stack.clone() },
            },
            receivers: &self.receivers,
            connecting: self.connecting.as_ref(),
            on_cast: Rc::new(move |receiver, _, _| {
                casts.borrow_mut().push(format!("cast {}", receiver.id))
            }),
            on_disconnect: Rc::new(move |_, _| {
                disconnects.borrow_mut().push("disconnect".to_owned())
            }),
            theme: self.theme.clone(),
            strings: self.strings.clone(),
        }
        .elements();
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_start()
            .child(div().w(px(260.)).flex().flex_col().children(rows))
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Stage {
    view: Entity<Rows>,
    window: HarnessWindow,
    counter: ViewWorkCounter,
    calls: Calls,
    app: FakeApp,
}

impl Stage {
    async fn open(place: Place, receivers: Vec<BridgeListedCastReceiver>) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let calls = Calls::default();
        let seen = calls.clone();
        let (counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                    let theme = GpuiWindowTheme::fixed(theme, cx);
                    let strings = cx.new(|_| strings_in("en-US"));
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
                    Rows {
                        root,
                        stack,
                        theme,
                        strings,
                        place,
                        receivers,
                        connecting: None,
                        calls: seen,
                    }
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
        Self { view, window, counter, calls, app }
    }

    /// Run `input`, which takes at most `draws` draws.
    fn input(&mut self, name: &'static str, draws: usize, input: impl FnOnce(&mut HarnessWindow)) {
        self.app.settle().unwrap();
        self.counter.take();
        input(&mut self.window);
        self.app.settle().unwrap();
        WorkBudget::discrete(name)
            .allow_draws(draws, "the press, the release, and a menu or popover that opens")
            .check(&self.counter.take())
            .unwrap();
    }

    fn connect(&mut self, connecting: Option<Connecting>) {
        let view = self.view.clone();
        self.window.visual.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.connecting = connecting;
                cx.notify();
            })
        });
        self.app.settle().unwrap();
    }

    fn calls(&self) -> Vec<String> {
        self.calls.take()
    }

    fn words(&mut self) -> Vec<String> {
        self.window.painted_texts().into_iter().map(|(words, _)| words).collect()
    }

    /// Click where the window paints `words`, which it paints once.
    fn click_words(&mut self, name: &'static str, draws: usize, words: &str) {
        let painted = self.window.painted_texts();
        let mut shown = painted.into_iter().filter(|(shown, _)| shown == words);
        let (_, bounds) = shown.next().unwrap_or_else(|| panic!("the window paints {words}"));
        assert!(shown.next().is_none(), "the window paints {words} twice");
        self.input(name, draws, |window| {
            window.visual.simulate_click(bounds.center(), Modifiers::none())
        });
    }

    /// The names of the window's buttons, sorted.
    fn button_names(&mut self) -> Vec<String> {
        self.window.activate_accessibility();
        self.app.settle().unwrap();
        let tree = self.window.tree();
        let mut names: Vec<_> = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == "Button")
            .map(|node| node["aria"]["label"].as_str().expect("a button has a name").to_owned())
            .collect();
        names.sort();
        names
    }

    fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

fn receiver(id: &str, name: &str, kind: BridgeRendererKind) -> BridgeCastReceiver {
    BridgeCastReceiver {
        id: id.into(),
        name: name.into(),
        kind,
        model: None,
        address: "192.0.2.1".into(),
        takes_volume: true,
    }
}

fn living() -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: receiver("living", "Living Room", BridgeRendererKind::Cast),
        is_casting: true,
    }
}

fn den() -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: receiver("den", "Den receiver", BridgeRendererKind::Dlna),
        is_casting: false,
    }
}

fn kitchen() -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: receiver("kitchen", "Kitchen", BridgeRendererKind::AirPlay),
        is_casting: false,
    }
}

#[gpui::test]
async fn a_press_on_a_found_row_casts_to_it_once(_cx: &mut TestAppContext) {
    for place in [Place::Picker, Place::Page] {
        let mut stage = Stage::open(place, vec![living(), den()]).await;

        stage.input("Press a found row", 2, |window| window.click("cast-den"));
        assert_eq!(stage.calls(), ["cast den"]);
        stage.input("Press Enter on a found row", 2, |window| window.shortcut("enter"));
        assert_eq!(stage.calls(), ["cast den"]);
        stage.input("Press Space on a found row", 2, |window| window.press_space());
        assert_eq!(stage.calls(), ["cast den"]);

        if let Place::Page = place {
            stage.input("Open a found row's menu", 3, |window| window.click("more-den"));
            assert!(stage.words().contains(&"Details…".to_owned()));
            assert!(stage.calls().is_empty());
        }
        stage.close();
    }
}

#[gpui::test]
async fn a_row_says_what_it_waits_on(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Picker, vec![living(), den(), kitchen()]).await;
    assert_eq!(
        stage.words(),
        ["Living Room", "Playing", "Disconnect", "Den receiver", "UPnP", "Kitchen", "AirPlay"]
    );
    assert_eq!(stage.button_names(), ["Den receiver, UPnP", "Disconnect", "Kitchen, AirPlay"]);

    stage.connect(Some(Connecting { receiver: den().receiver, owner_deciding: false }));
    assert!(stage.words().contains(&"Connecting…".to_owned()));
    assert_eq!(
        stage.button_names(),
        ["Den receiver, Connecting…", "Disconnect", "Kitchen, AirPlay"]
    );

    stage.connect(Some(Connecting { receiver: kitchen().receiver, owner_deciding: true }));
    assert!(stage.words().contains(&"Accept on Kitchen…".to_owned()));
    assert_eq!(
        stage.button_names(),
        ["Den receiver, UPnP", "Disconnect", "Kitchen, Accept on Kitchen…"]
    );
    stage.close();
}

#[gpui::test]
async fn the_wait_shows_on_the_row_of_its_receiver(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Picker, vec![den(), kitchen()]).await;
    stage.connect(Some(Connecting { receiver: kitchen().receiver, owner_deciding: false }));
    assert_eq!(stage.words(), ["Den receiver", "UPnP", "Kitchen", "Connecting…"]);

    assert!(stage.window.visual.debug_bounds("spinner-den").is_none());
    let spinner =
        stage.window.visual.debug_bounds("spinner-kitchen").expect("the row shows a spinner");
    let row = stage.window.visual.debug_bounds("cast-kitchen").expect("the row is a button");
    assert!(row.contains(&spinner.center()), "{spinner:?} in {row:?}");

    // The button's name says the wait, so a screen reader reads no spinner beside it.
    stage.window.activate_accessibility();
    stage.app.settle().unwrap();
    let tree = stage.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    assert!(nodes.values().all(|node| node["aria"]["role"] != "ProgressIndicator"), "{tree}");
    stage.close();
}

#[gpui::test]
async fn disconnect_runs_its_action_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Picker, vec![living(), den()]).await;
    stage.input("Press Disconnect", 2, |window| window.click("disconnect-living"));
    assert_eq!(stage.calls(), ["disconnect"]);
    stage.close();

    let mut stage = Stage::open(Place::Page, vec![living(), den()]).await;
    stage.input("Open the casting row's menu", 3, |window| window.click("more-living"));
    stage.click_words("Choose Disconnect", 3, "Disconnect");
    assert_eq!(stage.calls(), ["disconnect"]);
    stage.close();
}

#[gpui::test]
async fn details_shows_the_receiver(_cx: &mut TestAppContext) {
    let mut with_model = kitchen();
    with_model.receiver.model = Some("Speaker 2".into());
    with_model.receiver.address = "192.0.2.3".into();
    let mut stage = Stage::open(Place::Page, vec![with_model, den()]).await;

    stage.input("Open a row's menu", 3, |window| window.click("more-kitchen"));
    stage.click_words("Choose Details", 3, "Details…");
    let words = stage.words();
    let details = words.iter().position(|words| words == "Type").expect("the details show a type");
    assert_eq!(words[details - 1], "Kitchen");
    assert_eq!(words[details..], ["Type", "AirPlay", "Model", "Speaker 2", "Address", "192.0.2.3"]);

    stage.input("Close the details with Escape", 2, |window| window.shortcut("escape"));
    assert!(!stage.words().contains(&"Type".to_owned()));
    // Focus is back on the ⋯ button, which Space presses.
    stage.input("Press Space on the ⋯ button", 3, |window| window.press_space());
    assert!(stage.words().contains(&"Details…".to_owned()));
    stage.input("Close the menu with Escape", 2, |window| window.shortcut("escape"));

    stage.input("Open the other row's menu", 3, |window| window.click("more-den"));
    stage.click_words("Choose Details", 3, "Details…");
    let words = stage.words();
    let details = words.iter().position(|words| words == "Type").expect("the details show a type");
    assert_eq!(words[details..], ["Type", "UPnP", "Address", "192.0.2.1"]);
    assert!(stage.calls().is_empty());
    stage.close();
}
