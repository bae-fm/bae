use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeCastReceiver, BridgeListedCastReceiver,
    BridgeRendererKind,
};
use bae_gpui_bae_kit_services::cast_start::Connecting;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_now_playing::{CastRowPlace, GpuiCastRows};
use gpui::{
    div, px, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement, Pixels,
    Render, Styled, TestAppContext, Window,
};

use crate::layer_window::LayerWindow;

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
    layers: LayerWindow<Rows>,
    calls: Calls,
}

impl Stage {
    async fn open(place: Place, receivers: Vec<BridgeListedCastReceiver>) -> Self {
        let calls = Calls::default();
        let seen = calls.clone();
        let layers = LayerWindow::open("en-US", move |parts, _, _| Rows {
            root: parts.root,
            stack: parts.stack,
            theme: parts.theme,
            strings: parts.strings,
            place,
            receivers,
            connecting: None,
            calls: seen,
        })
        .await;
        Self { layers, calls }
    }

    /// Run `input`, which takes at most `draws` draws.
    fn input(&mut self, name: &'static str, draws: usize, input: impl FnOnce(&mut HarnessWindow)) {
        let why = "the press, the release, and a menu or popover that opens";
        self.layers.input(name, draws, why, input);
    }

    fn connect(&mut self, connecting: Option<Connecting>) {
        let view = self.layers.view.clone();
        self.layers.component.input.visual.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.connecting = connecting;
                cx.notify();
            })
        });
        self.layers.component.app.settle().unwrap();
    }

    /// List `receivers` in place of the ones listed, as the receivers' live query does, and draw
    /// the frame after, when a popover whose button left closes.
    fn list(&mut self, receivers: Vec<BridgeListedCastReceiver>) {
        let view = self.layers.view.clone();
        self.layers.component.input.visual.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.receivers = receivers;
                cx.notify();
            })
        });
        self.layers.component.app.settle().unwrap();
        self.layers.component.input.visual.update(|window, cx| {
            window.simulate_next_frame(cx);
        });
        self.layers.component.app.settle().unwrap();
    }

    fn calls(&self) -> Vec<String> {
        self.calls.take()
    }

    fn words(&mut self) -> Vec<String> {
        self.layers.component.input.painted_words()
    }

    /// The words the open details paint, from their title on.
    fn details(&mut self) -> Vec<String> {
        let words = self.words();
        let labels = words.iter().position(|words| words == "Type").expect("the details are open");
        words[labels - 1..].to_vec()
    }

    /// Where the window paints `words`, which it paints once.
    fn painted(&mut self, words: &str) -> Bounds<Pixels> {
        let painted = self.layers.component.input.painted_texts();
        let mut shown = painted.into_iter().filter(|(shown, _)| shown == words);
        let (_, bounds) = shown.next().unwrap_or_else(|| panic!("the window paints {words}"));
        assert!(shown.next().is_none(), "the window paints {words} twice");
        bounds
    }

    /// Click where the window paints `words`.
    fn click_words(&mut self, name: &'static str, draws: usize, words: &str) {
        let at = self.painted(words).center();
        self.input(name, draws, |window| window.visual.simulate_click(at, Modifiers::none()));
    }

    /// Open the details of the row `id` from its menu.
    fn open_details(&mut self, more: &'static str) {
        self.input("Open a row's menu", 3, |window| window.click(more));
        self.click_words("Choose Details", 3, "Details…");
    }

    /// The names of the window's buttons, sorted.
    fn button_names(&mut self) -> Vec<String> {
        self.layers.component.input.activate_accessibility();
        self.layers.component.app.settle().unwrap();
        let tree = self.layers.component.input.tree();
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

    fn close(self) {
        self.layers.close();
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

/// Press the found row of *Den receiver* with the pointer and each key, one cast each.
fn press_the_den(stage: &mut Stage) {
    stage.input("Press a found row", 2, |window| window.click("cast-den"));
    assert_eq!(stage.calls(), ["cast den"]);
    stage.input("Press Enter on a found row", 2, |window| window.shortcut("enter"));
    assert_eq!(stage.calls(), ["cast den"]);
    stage.input("Press Space on a found row", 2, |window| window.press_space());
    assert_eq!(stage.calls(), ["cast den"]);
}

#[gpui::test]
async fn a_press_on_a_found_row_of_the_picker_casts_to_it_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Picker, vec![living(), den()]).await;
    press_the_den(&mut stage);
    stage.close();
}

#[gpui::test]
async fn a_press_on_a_found_row_of_the_page_casts_to_it_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![living(), den()]).await;
    press_the_den(&mut stage);
    stage.input("Open a found row's menu", 3, |window| window.click("more-den"));
    assert!(stage.words().contains(&"Details…".to_owned()));
    assert!(stage.calls().is_empty());
    stage.close();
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

    assert!(stage.layers.component.input.visual.debug_bounds("spinner-den").is_none());
    let spinner = stage
        .layers
        .component
        .input
        .visual
        .debug_bounds("spinner-kitchen")
        .expect("the row shows a spinner");
    let row = stage
        .layers
        .component
        .input
        .visual
        .debug_bounds("cast-kitchen")
        .expect("the row is a button");
    assert!(row.contains(&spinner.center()), "{spinner:?} in {row:?}");

    // The button's name says the wait, so a screen reader reads no spinner beside it.
    stage.layers.component.input.activate_accessibility();
    stage.layers.component.app.settle().unwrap();
    let tree = stage.layers.component.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    assert!(nodes.values().all(|node| node["aria"]["role"] != "ProgressIndicator"), "{tree}");
    stage.close();
}

/// Connect to *Den receiver*, then list it as the receiver playback is on before the call that
/// connects returns, as the receivers' read can.
async fn play_on_the_den_while_it_connects(place: Place) -> Stage {
    let mut stage = Stage::open(place, vec![den()]).await;
    stage.connect(Some(Connecting { receiver: den().receiver, owner_deciding: false }));
    let mut playing = den();
    playing.is_casting = true;
    stage.list(vec![playing]);
    stage
}

#[gpui::test]
async fn a_receiver_that_plays_says_so_while_the_connection_ends(_cx: &mut TestAppContext) {
    let mut stage = play_on_the_den_while_it_connects(Place::Picker).await;
    assert_eq!(stage.words(), ["Den receiver", "Playing", "Disconnect"]);
    assert!(stage.layers.component.input.visual.debug_bounds("spinner-den").is_none());
    stage.close();
}

#[gpui::test]
async fn a_settings_row_that_plays_says_so_while_the_connection_ends(_cx: &mut TestAppContext) {
    let mut stage = play_on_the_den_while_it_connects(Place::Page).await;
    assert_eq!(stage.words(), ["Den receiver", "Playing"]);
    assert!(stage.layers.component.input.visual.debug_bounds("spinner-den").is_none());
    stage.close();
}

#[gpui::test]
async fn the_pickers_disconnect_runs_its_action_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Picker, vec![living(), den()]).await;
    stage.input("Press Disconnect", 2, |window| window.click("disconnect-living"));
    assert_eq!(stage.calls(), ["disconnect"]);
    stage.close();
}

#[gpui::test]
async fn the_menus_disconnect_runs_its_action_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![living(), den()]).await;
    stage.input("Open the casting row's menu", 3, |window| window.click("more-living"));
    stage.click_words("Choose Disconnect", 3, "Disconnect");
    assert_eq!(stage.calls(), ["disconnect"]);
    stage.close();
}

/// *Kitchen*, which states its model.
fn kitchen_with_model() -> BridgeListedCastReceiver {
    let mut kitchen = kitchen();
    kitchen.receiver.model = Some("Speaker 2".into());
    kitchen.receiver.address = "192.0.2.3".into();
    kitchen
}

#[gpui::test]
async fn details_shows_the_receiver(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![kitchen_with_model(), den()]).await;

    stage.open_details("more-kitchen");
    assert_eq!(
        stage.details(),
        ["Kitchen", "Type", "AirPlay", "Model", "Speaker 2", "Address", "192.0.2.3"]
    );

    stage.input("Close the details with Escape", 2, |window| window.shortcut("escape"));
    assert!(!stage.words().contains(&"Type".to_owned()));
    // Focus is back on the ⋯ button, which Space presses.
    stage.input("Press Space on the ⋯ button", 3, |window| window.press_space());
    assert!(stage.words().contains(&"Details…".to_owned()));
    assert!(stage.calls().is_empty());
    stage.close();
}

#[gpui::test]
async fn details_leave_out_a_model_the_receiver_does_not_state(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![den()]).await;
    stage.open_details("more-den");
    assert_eq!(stage.details(), ["Den receiver", "Type", "UPnP", "Address", "192.0.2.1"]);
    stage.close();
}

#[gpui::test]
async fn details_follow_the_receiver_while_open(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![kitchen_with_model(), den()]).await;
    stage.open_details("more-kitchen");

    let mut renamed = kitchen_with_model();
    renamed.receiver.name = "Pantry".into();
    renamed.receiver.model = None;
    renamed.receiver.address = "192.0.2.9".into();
    stage.list(vec![renamed, den()]);
    assert_eq!(stage.details(), ["Pantry", "Type", "AirPlay", "Address", "192.0.2.9"]);
    stage.close();
}

#[gpui::test]
async fn details_close_when_the_receiver_leaves_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(Place::Page, vec![kitchen(), den()]).await;
    stage.open_details("more-kitchen");

    stage.list(vec![den()]);
    assert!(stage.layers.component.input.visual.debug_bounds("cast-receiver-details").is_none());
    assert_eq!(stage.words(), ["Den receiver", "UPnP"]);
    stage.close();
}

#[gpui::test]
async fn details_wrap_a_long_model_and_address(_cx: &mut TestAppContext) {
    let model = "A model name that goes on much longer than the details box is wide";
    let address = "a-receiver-with-a-long-host-name.on-a-network-with-a-long-name.example";
    let mut long = kitchen();
    long.receiver.model = Some(model.into());
    long.receiver.address = address.into();
    let mut stage = Stage::open(Place::Page, vec![long]).await;
    stage.open_details("more-kitchen");

    let line = stage.painted("Type").size.height;
    let labels = [stage.painted("Model"), stage.painted("Address")];
    let values = [stage.painted(model), stage.painted(address)];
    let details = stage
        .layers
        .component
        .input
        .visual
        .debug_bounds("cast-receiver-details")
        .expect("the details are open");
    // The model has the room that its label leaves, not half the row.
    assert!(values[0].size.width > details.size.width / 2., "{:?} in {details:?}", values[0]);
    for (label, value) in labels.into_iter().zip(values) {
        assert!(label.size.width > px(0.), "{label:?}");
        assert!(label.right() <= value.left(), "{label:?} beside {value:?}");
        assert!(value.right() <= details.right(), "{value:?} in {details:?}");
        assert!(value.size.height > line, "{value:?} wraps");
    }
    stage.close();
}
