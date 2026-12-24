//! The Play on button and its popover over a fake cast service and fake reads.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCastReceiver, BridgeError, BridgeListedCastReceiver, BridgePlaybackValueState,
    BridgePlaybackValues, BridgeRemotePlayback, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{CastStart, PlaybackSources};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeCast, OwedAnswers, PullQueue, RecordedCall};
use bae_gpui_now_playing::{CastControls, GpuiCastButton};
use bae_gpui_test_support::Settling;
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers,
    ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::{
    followed_stores::{follow_playback, stopped_sources, Followed},
    layer_window::LayerWindow,
};

/// The Play on button as the now-playing bar hosts it.
struct Output {
    controls: CastControls<FakeCast>,
    /// Whether the bar has the button, which it drops as casting turns off.
    shown: bool,
    stack: Entity<Presentations>,
    root: FocusHandle,
    /// The stores, and what keeps the reads of the receivers running.
    _followed: Followed,
}

impl Render for Output {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .justify_end()
            .items_start()
            .when(self.shown, |bar| bar.child(GpuiCastButton::new(self.controls.clone())))
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

type Receivers = Arc<PullQueue<Vec<BridgeListedCastReceiver>>>;

struct Stage {
    layers: LayerWindow<Output>,
    /// What the button and popover ask of the cast service.
    calls: OwedAnswers,
    /// Hands on the cast service's answers.
    settling: Settling,
    /// The line of the reads, which hands on one answer at a time.
    reads: OwedAnswers,
    start: Entity<CastStart>,
    receivers: Receivers,
    lists_nothing: Arc<PullQueue<bool>>,
    /// Core's playback values, which say where playback is.
    values: Arc<PullQueue<BridgePlaybackValues>>,
    failed_reads: Rc<RefCell<Vec<&'static str>>>,
}

impl Stage {
    /// A window whose picker lists nothing yet.
    async fn open() -> Self {
        let calls = OwedAnswers::default();
        let reads = OwedAnswers::default();
        let receivers = PullQueue::new(&reads, "subscribe_cast_receivers");
        let lists_nothing = PullQueue::new(&reads, "subscribe_cast_picker_lists_nothing");
        let values = PullQueue::new(&reads, "subscribe_playback_values");
        let sources = PlaybackSources {
            values: PulledValues::map(values.clone(), std::convert::identity),
            receivers: PulledValues::map(receivers.clone(), std::convert::identity),
            picker_empty: PulledValues::map(lists_nothing.clone(), std::convert::identity),
            ..stopped_sources()
        };
        let cast =
            Arc::new(FakeCast { line: calls.clone(), outcome: Some(Ok(())), ..Default::default() });
        let failed_reads = Rc::<RefCell<Vec<&'static str>>>::default();
        let failures = failed_reads.clone();
        let started = Rc::new(RefCell::new(None));
        let made = started.clone();
        let line = reads.clone();
        let layers = LayerWindow::open("en-US", move |parts, _, cx| {
            let unanswered = UnansweredCount::default();
            let followed = follow_playback(
                sources,
                &line,
                &unanswered,
                move |operation, _, _| failures.borrow_mut().push(operation),
                cx,
            );
            let start =
                cx.new(|_| CastStart::new(cast.clone(), unanswered, |error, _| panic!("{error}")));
            made.replace(Some(start.clone()));
            Output {
                controls: CastControls::new(
                    cast,
                    followed.stores.cast.clone(),
                    start,
                    parts.stack.clone(),
                    parts.theme,
                    parts.strings,
                ),
                shown: true,
                stack: parts.stack,
                root: parts.root,
                _followed: followed,
            }
        })
        .await;
        let start = started.take().expect("the window made its cast start");
        let settling = layers.component.app.cx.update(|cx| Settling::install(cx, calls.clone()));
        Self {
            layers,
            calls,
            settling,
            reads,
            start,
            receivers,
            lists_nothing,
            values,
            failed_reads,
        }
    }

    fn press(&mut self, name: &'static str, id: &'static str) {
        self.layers.input(
            name,
            3,
            "the press, the release and what they open or change",
            |window| window.click(id),
        );
    }

    /// Core finds `receivers`, one answer at a time.
    fn find(&mut self, receivers: Vec<BridgeListedCastReceiver>) {
        self.receivers.owe(Ok(receivers));
        self.hand_on("Core lists a receiver", "subscribe_cast_receivers");
        self.lists_nothing.owe(Ok(false));
        self.hand_on("Core says the list has rows", "subscribe_cast_picker_lists_nothing");
    }

    /// Hand on the answer the read of `operation` owes.
    fn hand_on(&mut self, name: &'static str, operation: &'static str) {
        let reads = self.reads.clone();
        self.layers.input(name, 1, "one answer", move |_| assert!(reads.hand_on(operation)));
    }

    fn words(&mut self) -> Vec<String> {
        self.layers.component.input.painted_words()
    }

    /// Draw what the window has and hand on what the cast service owes.
    fn settle(&mut self) {
        self.layers.component.app.settle().unwrap();
        self.settling.wait(&self.layers.component.app.cx, |_| 0).unwrap();
        self.layers.component.app.settle().unwrap();
    }

    fn connecting(&mut self) -> bool {
        let start = self.start.clone();
        self.layers.component.input.visual.update(|_, cx| start.read(cx).connecting().is_some())
    }

    /// The window's accessibility nodes of `role`, by name.
    fn names(&mut self, role: &str) -> Vec<String> {
        self.layers.component.input.activate_accessibility();
        self.settle();
        let tree = self.layers.component.input.tree();
        let mut names: Vec<_> = tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == role)
            .map(|node| node["aria"]["label"].as_str().expect("the node has a name").to_owned())
            .collect();
        names.sort();
        names
    }

    fn close(self) {
        self.layers.close();
    }
}

fn found(id: &str) -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: BridgeCastReceiver {
            id: id.into(),
            name: "Test Room".into(),
            kind: BridgeRendererKind::Cast,
            model: Some("Test Model".into()),
            address: "192.0.2.27".into(),
            takes_volume: true,
        },
        is_casting: false,
    }
}

fn searched() -> [RecordedCall; 2] {
    [RecordedCall::new("start_discovery", "Picker"), RecordedCall::new("stop_discovery", "Picker")]
}

#[gpui::test]
async fn play_on_shows_the_empty_picker(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    assert_eq!(stage.calls.calls(), [RecordedCall::new("start_discovery", "Picker")]);
    let words = stage.words();
    assert!(words.contains(&"Play on".to_owned()), "{words:?}");
    assert!(words.contains(&"No receivers found".to_owned()), "{words:?}");
    let visual = &mut stage.layers.component.input.visual;
    let popover = visual.debug_bounds("cast-popover").expect("the popover is painted");
    let button = visual.debug_bounds("cast").expect("the button is painted");
    assert!(popover.bottom() <= button.top(), "the popover opens above its button");
    stage.close();
}

#[gpui::test]
async fn open_picker_shows_a_found_receiver(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.find(vec![found("receiver")]);
    let words = stage.words();
    assert!(words.contains(&"Test Room".to_owned()), "{words:?}");
    assert!(!words.contains(&"No receivers found".to_owned()), "{words:?}");
    stage.close();

    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.find(vec![found("receiver")]);
    assert_eq!(stage.names("Button"), ["Play on…", "Test Room, Chromecast"]);
    assert_eq!(stage.names("Group"), ["Play on"]);
    stage.close();
}

#[gpui::test]
async fn closing_the_popover_leaves_the_cast_connecting(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.find(vec![found("receiver")]);
    stage.calls.hold("cast_answer");
    stage.press("Press a receiver", "cast-receiver");
    stage.settle();
    assert!(stage.connecting());
    stage.layers.input("Press Escape", 2, "the key and the popover that closes", |window| {
        window.shortcut("escape")
    });
    assert!(!stage.words().contains(&"Play on".to_owned()));
    assert!(stage.connecting(), "the cast goes on");
    stage.calls.release("cast_answer");
    stage.settle();
    assert!(!stage.connecting());
    assert_eq!(
        stage.calls.calls(),
        [
            RecordedCall::new("start_discovery", "Picker"),
            RecordedCall::new("cast_to", "receiver"),
            RecordedCall::new("cast_answer", "receiver"),
            RecordedCall::new("stop_discovery", "Picker"),
        ],
    );
    stage.close();
}

#[gpui::test]
async fn the_popover_closes_once_its_cast_connects(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.find(vec![found("receiver")]);
    stage.calls.hold("cast_answer");
    stage.press("Press a receiver", "cast-receiver");
    stage.settle();
    assert!(stage.words().contains(&"Play on".to_owned()));
    stage.calls.release("cast_answer");
    stage.settle();
    assert!(!stage.words().contains(&"Play on".to_owned()));
    assert!(stage.calls.calls().contains(&RecordedCall::new("stop_discovery", "Picker")));
    stage.close();
}

#[gpui::test]
async fn a_removed_button_ends_the_search_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    let view = stage.layers.view.clone();
    stage.layers.component.input.visual.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.shown = false;
            cx.notify();
        })
    });
    stage.settle();
    assert!(!stage.words().contains(&"Play on".to_owned()));
    assert_eq!(stage.calls.calls(), searched());
    stage.close();
}

#[gpui::test]
async fn a_failed_read_shows_in_the_list_s_place(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.receivers.owe(Err(BridgeError::config("The receivers could not be read")));
    stage.hand_on("The receivers' read fails", "subscribe_cast_receivers");
    assert_eq!(*stage.failed_reads.borrow(), ["Read cast receivers"]);
    let words = stage.words();
    assert!(!words.contains(&"No receivers found".to_owned()), "{words:?}");
    assert_eq!(words.len(), 2, "the header and the failure: {words:?}");
    stage.close();
}

#[gpui::test]
async fn the_popover_says_why_the_last_receiver_stopped(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.values.owe(Ok(BridgePlaybackValues {
        state: BridgePlaybackValueState::Stopped,
        volume: 1.,
        is_muted: false,
        remote: BridgeRemotePlayback::Ended {
            device: found("receiver").receiver,
            detail: "The connection was reset".into(),
        },
        failure: None,
    }));
    stage.hand_on("Core says the receiver was lost", "subscribe_playback_values");
    stage.press("Press Play on", "cast");
    let painted = stage.layers.component.input.painted_texts();
    assert!(painted.iter().any(|(words, _)| words.contains("Test Room")), "{painted:?}");
    let details = painted.iter().find(|(words, _)| words == "Details").expect("the button");
    let at = details.1.center();
    stage.layers.input("Press Details", 3, "the press, the release and the alert", |window| {
        window.visual.simulate_click(at, Modifiers::none())
    });
    let words = stage.words();
    // The alert keeps a line's last two words together with a no-break space.
    let causes = "The connection was\u{a0}reset";
    assert!(words.iter().any(|words| words == causes), "{words:?}");
    stage.close();
}

#[gpui::test]
async fn disconnect_stops_the_cast_and_closes_the_popover(_cx: &mut TestAppContext) {
    let mut stage = Stage::open().await;
    stage.press("Press Play on", "cast");
    stage.find(vec![BridgeListedCastReceiver { is_casting: true, ..found("receiver") }]);
    stage.press("Press Disconnect", "disconnect-receiver");
    assert!(!stage.words().contains(&"Play on".to_owned()));
    assert_eq!(
        stage.calls.calls(),
        [
            RecordedCall::new("start_discovery", "Picker"),
            RecordedCall::new("stop_casting", ""),
            RecordedCall::new("stop_discovery", "Picker"),
        ],
    );
    stage.close();
}
