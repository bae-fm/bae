use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{AccentChoice, GpuiThemeColor, GpuiWindowTheme},
    BridgeTransfersFastValueChange, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::{LatestFeed, OutboxStore, RingShare};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_fake_core::{FakeOutbox, FakeStream, OwedAnswers};
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_60_HZ_DRAWS};
use gpui::{
    div, point, px, size, App, AppContext, Background, Context, Entity, IntoElement, ParentElement,
    Point, Render, Styled, TestAppContext, Window,
};

use super::inspector_window::push_share;
use crate::{
    component_window::{dark_theme, ComponentWindow},
    painted_scene::Painter,
};

struct RingWindow {
    ring: Entity<GpuiProgressRing>,
}

impl RingWindow {
    fn new(cx: &mut App) -> Self {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
        Self { ring: cx.new(|cx| GpuiProgressRing::new(theme, cx)) }
    }
}

impl Render for RingWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.ring.clone()), cx)
    }
}

/// The shares of the file "file", which a fake outbox pushes, handed on for as long as a test
/// keeps this.
struct FileShares {
    pushed: Arc<FakeStream<BridgeTransfersFastValueChange>>,
    store: Entity<OutboxStore>,
    _feed: LatestFeed<f64>,
}

impl FileShares {
    fn new(line: &OwedAnswers, cx: &mut App) -> Self {
        let FakeOutbox { files, .. } = FakeOutbox::new(line);
        let store = cx.new(|_| OutboxStore::new(false));
        let feed = store.read(cx).file_shares().fed(
            files.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            |error, _| panic!("{error}"),
            cx,
        );
        Self { pushed: files, store, _feed: feed }
    }

    /// The ring of the file's transfer, as the Storage manager shows it.
    fn ring(&self, cx: &App) -> RingShare {
        let source = self.store.read(cx).file_share("file");
        RingShare::Followed { source, turns_without_share: false }
    }
}

mod a_ring_glides {
    use super::*;

    /// A ring glides its stroke to each pushed share.
    #[gpui::test]
    async fn draws_each_frame(_cx: &mut TestAppContext) {
        let mut view = ComponentWindow::open(|_, cx| RingWindow::new(cx)).await;
        let line = view.app.host.line.clone();
        let file = view.app.cx.update(|cx| FileShares::new(&line, cx));
        view.app.cx.update(|cx| cx.set_reduce_motion(false));
        view.update("Follow one file", |view, _, cx| {
            let share = file.ring(cx);
            view.ring.update(cx, |ring, cx| ring.show(share, cx));
        });

        let draws = |view: &mut ComponentWindow<RingWindow>, label, share| {
            let budget = WorkBudget::discrete(label)
                .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints");
            let counts = view.app.counted(budget, |_| push_share(&file.pushed, "file", share));
            counts.values().map(|window| window.draws).sum::<usize>()
        };
        assert_eq!(draws(&mut view, "The file appears on the ring", 0.25), 1);
        assert!(draws(&mut view, "The ring glides to a later share", 0.75) > 1);
        assert_eq!(draws(&mut view, "A finished file shows at once", 1.), 1);
        drop(file);
        view.finish();
    }

    /// A ring paints as much of its circle, clockwise from the top, as the share that core pushed:
    /// a quarter, and then three quarters.
    #[test]
    fn paints_each_pushed_share() {
        let mut painter = Painter::new();
        let line = OwedAnswers::default();
        let file = painter.cx.update(|cx| FileShares::new(&line, cx));

        let quarter = paint_pushed_share(&mut painter, &line, &file, 0.25);
        assert!(
            quarter.ends.iter().all(|end| end.x >= -PAST && end.y <= PAST),
            "a quarter stays in the upper right: {quarter:?}"
        );
        assert!(
            quarter.has_end_at(point(quarter.radius, 0.)),
            "a quarter ends at the right edge: {quarter:?}"
        );

        let three_quarters = paint_pushed_share(&mut painter, &line, &file, 0.75);
        assert!(
            !three_quarters.ends.iter().any(|end| end.x < -PAST && end.y < -PAST),
            "three quarters leave the upper left empty: {three_quarters:?}"
        );
        assert!(
            three_quarters.has_end_at(point(-three_quarters.radius, 0.)),
            "three quarters end at the left edge: {three_quarters:?}"
        );
    }
}

/// How far a painted point may be from where the ring puts it, in device pixels.
const EDGE: f32 = 0.5;
/// How far a point of the share may be past where the share starts or ends: the stroke's round
/// ends reach half its width past them, 1.75 device pixels at the painter's scale of two.
const PAST: f32 = 1.75 + EDGE;

/// What a new ring paints of the share of a file.
#[derive(Debug)]
struct PaintedShare {
    /// The end points of the curves around the share, from the ring's center, in device pixels.
    ends: Vec<Point<f32>>,
    /// The distance from the ring's center to the outside of its stroke, in device pixels.
    radius: f32,
}

impl PaintedShare {
    fn has_end_at(&self, at: Point<f32>) -> bool {
        self.ends.iter().any(|end| (end.x - at.x).abs() <= EDGE && (end.y - at.y).abs() <= EDGE)
    }
}

/// Opens a ring that follows `file`, pushes `share` of the file once the window has painted, and
/// returns what the ring then paints of it.
fn paint_pushed_share(
    painter: &mut Painter,
    line: &OwedAnswers,
    file: &FileShares,
    share: f64,
) -> PaintedShare {
    let painted = painter.paint_after(
        size(px(100.), px(100.)),
        |_, cx| {
            let window = RingWindow::new(cx);
            let share = file.ring(cx);
            window.ring.update(cx, |ring, cx| ring.show(share, cx));
            cx.new(|_| window)
        },
        |_| {
            push_share(&file.pushed, "file", share);
            assert!(line.hand_on_next(), "the share is handed on");
        },
    );
    let theme = dark_theme(AccentChoice::Mint);
    let track = painted
        .paths
        .iter()
        .find(|path| path.color == Background::from(theme.color(GpuiThemeColor::HAIRLINE)))
        .expect("the ring paints its track");
    let center = track.bounds.center();
    let ends = painted
        .paths
        .iter()
        .filter(|path| path.color == Background::from(theme.accent()))
        .flat_map(|path| &path.curve_ends)
        .map(|end| point(end.x - center.x.as_f32(), end.y - center.y.as_f32()))
        .collect();
    PaintedShare { ends, radius: track.bounds.size.width.as_f32() / 2. }
}
