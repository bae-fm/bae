mod atlas;

use std::{collections::HashSet, sync::Arc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    assets::site_mark_bytes,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::GpuiTheme,
    BridgeCatalog, BridgeCoverImageSource, BridgeError, BridgeLinkSite, BridgePictureFit,
    BridgePictureTurn, SiteMarkKind,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::Role as ShotRole,
    view_work_counter::ViewWorkCounter,
    Logo, LogoPieces, LogoPose, MotionSettings,
};
use bae_gpui_components::Artwork;
use bae_gpui_fake_core::{FakeBridgeHost, FakeImages, OwedAnswers};
use bae_gpui_services::desktop_motion::DesktopMotion;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, App, AppContext, Bounds, Context, FocusHandle, IntoElement, ParentElement,
    Pixels, Point, Render, Role, Styled, TestAppContext, VisualTestContext, Window,
    WindowAppearance, WindowHandle,
};

use crate::{
    painted_scene::{Painted, Painter},
    pictures::{blank_png, cover, png},
    test_strings::english,
    FakeApp,
};

const CALL: &str = "fetch_library_image_bytes";

struct CoverFixture {
    images: ImageStore<FakeImages>,
    source: Option<ImageContent>,
    focus: FocusHandle,
    clicks: usize,
    strings: Strings,
}

impl Render for CoverFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let artwork = Artwork { pulses_while_loading: true, ..Artwork::square(px(120.), theme) };
        let picture = artwork.load(
            "cover-picture",
            self.source.clone(),
            BridgePictureTurn::Visible,
            &self.images,
            &self.strings,
            window,
            cx,
        );
        let control = Control::new("cover", "Cover", &self.focus);
        let face = control.element(div().child(picture), Role::Button, theme);
        let weak = cx.weak_entity();
        ViewWorkCounter::root(
            div().child(control.action(face, OnReturn::PassOn, move |_, cx| {
                drop(weak.update(cx, |view, _| view.clicks += 1));
            })),
            cx,
        )
    }
}

struct CoverTest {
    app: FakeApp,
    window: WindowHandle<CoverFixture>,
    input: HarnessWindow,
    store: ImageStore<FakeImages>,
    fake: Arc<FakeImages>,
    line: OwedAnswers,
    settling: Settling,
    counter: ViewWorkCounter,
}

impl CoverTest {
    async fn open(source: Option<ImageContent>) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        app.settle().unwrap();
        let line = OwedAnswers::default();
        if source.is_some() {
            line.hold(CALL);
        }
        let fake = Arc::new(FakeImages::new(line.clone()));
        let store = ImageStore::new(fake.clone(), app.cx.executor());
        let (counter, settling, opening) = app.cx.update(|cx| {
            let counter = ViewWorkCounter::install(cx);
            let settling = Settling::install(cx, line.clone());
            let store = store.clone();
            let opening = cx.open_window(Default::default(), move |_, cx| {
                cx.new(|cx| CoverFixture {
                    images: store,
                    source,
                    focus: cx.focus_handle(),
                    clicks: 0,
                    strings: Strings::new(
                        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                            .resolve(),
                        MessageBugs::new(|detail| panic!("{detail}")),
                    ),
                })
            });
            (counter, settling, opening)
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.set_viewport();
        app.cx.run_until_parked();
        Self { app, window, input, store, fake, line, settling, counter }
    }

    fn settle(&self) {
        self.settling.wait(&self.app.cx, |_| self.store.unanswered_images()).unwrap();
    }

    /// Give the cover's slot the picture `source`.
    fn show(&self, source: &ImageContent) {
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, _, cx| {
                    view.source = Some(source.clone());
                    cx.notify();
                })
            })
            .unwrap();
    }

    /// How many pixels across each picture the window paints is.
    fn painted_widths(&mut self) -> Vec<i32> {
        self.input.painted_pictures().into_iter().map(|(_, pixels, _)| pixels).collect()
    }

    fn clicks(&self) -> usize {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().clicks)
    }

    fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.settle();
        self.app.finish();
    }
}

#[gpui::test]
async fn cover_center_click_fires_button(_cx: &mut TestAppContext) {
    let mut fixture = CoverTest::open(None).await;
    fixture.counter.take();
    fixture.input.click("cover");
    fixture.settle();
    assert_eq!(fixture.clicks(), 1);
    WorkBudget::discrete("Click the cover").check(&fixture.counter.take()).unwrap();
    fixture.input.activate_accessibility();
    fixture.settle();
    WorkBudget::discrete("Expose the cover")
        .allow_draws(1, "Accessibility exposes the current frame")
        .check(&fixture.counter.take())
        .unwrap();
    fixture.input.click_accessible("Button", "Cover", "cover");
    fixture.settle();
    assert_eq!(fixture.clicks(), 2);
    WorkBudget::discrete("Click the named cover").check(&fixture.counter.take()).unwrap();
    fixture.finish();
}

#[gpui::test]
async fn clicking_a_failed_cover_asks_again(_cx: &mut TestAppContext) {
    let source: ImageContent = BridgeCoverImageSource::Remote {
        image: bae_gpui_bae_kit::BridgeRemoteImageSet {
            url: "https://images.example/front.jpg".into(),
            downscaled: vec![],
        },
    }
    .into();
    let mut fixture = CoverTest::open(None).await;
    fixture.fake.answer_image(
        &source,
        120,
        BridgePictureFit::Cover,
        Err(BridgeError::diagnostic(bae_gpui_bae_kit::BridgeErrorCategory::Network, "503")),
    );
    fixture.show(&source);
    fixture.settle();
    assert_eq!(fixture.line.calls().len(), 1);
    let before = fixture.input.visual.debug_bounds("cover").unwrap();
    fixture.fake.answer_image(&source, 120, BridgePictureFit::Cover, Ok(Some(png())));
    fixture.counter.take();
    fixture.input.click("artwork-retry");
    fixture.settle();
    assert_eq!(fixture.line.calls().len(), 2);
    assert_eq!(fixture.clicks(), 0);
    assert_eq!(fixture.input.visual.debug_bounds("cover").unwrap(), before);
    assert!(fixture.store.cached_image(&source, 120, BridgePictureFit::Cover).is_some());
    WorkBudget::discrete("Retry a failed cover")
        .allow_draws(3, "The new image changes the visible answer")
        .check(&fixture.counter.take())
        .unwrap();
    fixture.finish();
}

#[gpui::test]
async fn loading_draws_no_spinner(_cx: &mut TestAppContext) {
    let source = cover("waiting", "1");
    let mut fixture = CoverTest::open(Some(source.clone())).await;
    fixture.input.activate_accessibility();
    fixture.app.cx.run_until_parked();
    assert!(fixture.line.is_held(CALL));
    let tree = fixture.input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    assert!(nodes.values().any(|node| node["aria"]["label"] == "Fetching pictures…"));
    assert!(nodes.values().all(|node| node["aria"]["role"] != "ProgressIndicator"));
    fixture.fake.answer_image(&source, 120, BridgePictureFit::Cover, Ok(None));
    fixture.line.release(CALL);
    fixture.settle();
    fixture.finish();
}

#[gpui::test]
async fn recycled_cover_drops_the_old_answer(_cx: &mut TestAppContext) {
    let old = cover("old", "1");
    let new: ImageContent =
        BridgeCoverImageSource::Embedded { candidate_key: vec![1], hash: "new".into() }.into();
    let fixture = CoverTest::open(Some(old.clone())).await;
    fixture.fake.answer_image(&new, 120, BridgePictureFit::Cover, Ok(Some(png())));
    fixture.show(&new);
    fixture.settle();
    assert!(fixture.store.cached_image(&new, 120, BridgePictureFit::Cover).is_some());
    fixture.fake.answer_image(&old, 120, BridgePictureFit::Cover, Ok(Some(png())));
    fixture.line.release(CALL);
    fixture.counter.take();
    fixture.settle();
    assert!(fixture.store.cached_image(&old, 120, BridgePictureFit::Cover).is_none());
    WorkBudget::discrete("Drop the answer to the recycled cover")
        .allow_draws(0, "The old image has no visible leaf")
        .check(&fixture.counter.take())
        .unwrap();
    fixture.finish();
}

#[gpui::test]
async fn a_cover_stays_until_its_new_scale_arrives(_cx: &mut TestAppContext) {
    let source = cover("kept", "1");
    let mut fixture = CoverTest::open(None).await;
    let answer = |pixels| Ok(Some(blank_png(pixels, pixels)));
    fixture.fake.answer_image(&source, 120, BridgePictureFit::Cover, answer(120));
    fixture.show(&source);
    fixture.settle();
    assert_eq!(fixture.painted_widths(), [120]);
    fixture.line.hold(CALL);
    fixture.counter.take();

    fixture.input.scale(2.);
    fixture.app.cx.run_until_parked();

    let owed = fixture.line.snapshot().pending_calls;
    let owed: Vec<_> = owed.iter().map(|call| call.name.as_str()).collect();
    assert_eq!(owed, [CALL], "the cover of the new size is yet to arrive");
    assert_eq!(fixture.painted_widths(), [120]);
    fixture.fake.answer_image(&source, 240, BridgePictureFit::Cover, answer(240));
    fixture.line.release(CALL);
    fixture.settle();
    assert_eq!(fixture.painted_widths(), [240]);
    WorkBudget::discrete("Move a cover's window to a screen of another scale")
        .allow_draws(2, "the new scale, then the picture decoded for it")
        .check(&fixture.counter.take())
        .unwrap();
    fixture.finish();
}

/// What a cover paints while its picture downloads, under the motion that `motion` sets.
fn downloading_cover(motion: impl FnOnce(&mut App)) -> Painted {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    line.hold(CALL);
    let fake = Arc::new(FakeImages::new(line.clone()));
    let store = ImageStore::new(fake, painter.cx.background_executor().clone());
    painter.cx.update(motion);
    painter.paint(|_, cx| {
        cx.new(|cx| CoverFixture {
            images: store,
            source: Some(cover("waiting", "1")),
            focus: cx.focus_handle(),
            clicks: 0,
            strings: english(),
        })
    })
}

#[test]
fn a_downloading_picture_moves_while_motion_is_full() {
    assert!(downloading_cover(|cx| cx.set_reduce_motion(false)).moves());
}

#[test]
fn a_downloading_picture_rests_while_motion_is_reduced() {
    let painted = downloading_cover(|cx| cx.set_reduce_motion(true));
    assert!(!painted.moves());
    // The tile is still painted, as a quad.
    assert!(!painted.quads.is_empty());
}

#[test]
fn a_downloading_picture_rests_under_a_fixed_clock() {
    let painted = downloading_cover(|cx| {
        cx.set_reduce_motion(false);
        let motion = MotionSettings::default();
        motion.set_fixed(true, cx);
        cx.set_global(motion);
    });
    assert!(!painted.moves());
    // The tile is still painted, as a quad.
    assert!(!painted.quads.is_empty());
}

const CATALOGS_WITH_MARKS: [BridgeCatalog; 4] = [
    BridgeCatalog::Bandcamp,
    BridgeCatalog::Deezer,
    BridgeCatalog::MusikSammler,
    BridgeCatalog::RateYourMusic,
];

#[test]
fn each_marked_catalog_has_its_own_mark() {
    let kinds: HashSet<_> = CATALOGS_WITH_MARKS.map(SiteMarkKind::from).into_iter().collect();
    assert_eq!(kinds.len(), CATALOGS_WITH_MARKS.len());
    assert!(!kinds.contains(&SiteMarkKind::Website));
}

/// One test of `$check` for each case, in a module of the check's name. A `gpui` check also
/// takes the test's app context.
macro_rules! for_each_case {
    (gpui $check:ident: $($case:ident => $value:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[gpui::test]
                fn $case(cx: &mut TestAppContext) {
                    super::$check($value, cx);
                }
            )+
        }
    };
    ($check:ident: $($case:ident => $value:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[test]
                fn $case() {
                    super::$check($value);
                }
            )+
        }
    };
}

fn a_catalog_without_a_mark_draws_the_website_mark(kind: SiteMarkKind) {
    assert_eq!(kind, SiteMarkKind::Website);
}

fn a_site_without_a_mark_draws_the_website_mark(kind: SiteMarkKind) {
    assert_eq!(kind, SiteMarkKind::Website);
}

for_each_case!(a_catalog_without_a_mark_draws_the_website_mark:
    catalog_music_brainz => BridgeCatalog::MusicBrainz.into(),
    catalog_discogs => BridgeCatalog::Discogs.into(),
    catalog_all_music => BridgeCatalog::AllMusic.into(),
    catalog_apple_music => BridgeCatalog::AppleMusic.into(),
    catalog_genius => BridgeCatalog::Genius.into(),
    catalog_spotify => BridgeCatalog::Spotify.into(),
    catalog_wikidata => BridgeCatalog::Wikidata.into(),
);

for_each_case!(a_site_without_a_mark_draws_the_website_mark:
    site_wikipedia => BridgeLinkSite::Wikipedia.into(),
    site_wikidata => BridgeLinkSite::Wikidata.into(),
    site_discogs => BridgeLinkSite::Discogs.into(),
    site_music_brainz => BridgeLinkSite::MusicBrainz.into(),
    site_all_music => BridgeLinkSite::AllMusic.into(),
    site_youtube => BridgeLinkSite::YouTube.into(),
    site_soundcloud => BridgeLinkSite::SoundCloud.into(),
    site_facebook => BridgeLinkSite::Facebook.into(),
);

fn the_catalog_has_the_mark(kind: SiteMarkKind, cx: &mut TestAppContext) {
    cx.read(|cx| {
        let bytes = site_mark_bytes(kind).unwrap();
        assert!(cx.svg_renderer().parse_svg(bytes).is_ok());
    });
}

for_each_case!(gpui the_catalog_has_the_mark:
    bandcamp => SiteMarkKind::Bandcamp,
    deezer => SiteMarkKind::Deezer,
    instagram => SiteMarkKind::Instagram,
    musik_sammler => SiteMarkKind::MusikSammler,
    rate_your_music => SiteMarkKind::RateYourMusic,
);

#[test]
fn the_word_is_whole_points_wide() {
    assert_eq!(Logo::word_width(px(119.)), px(62.));
    assert_eq!(Logo::word_width(px(120.)), px(62.));
}

const PIECES: [(f32, f32, f64); 2] = [(112., 0.04, 0.), (29., 0.15, 2.)];

#[test]
fn a_logo_that_does_not_float_is_at_rest() {
    for (height, lift, delay) in PIECES {
        let pose = LogoPose::at(None, px(height), lift, delay);
        assert_eq!(pose.rise, px(0.));
        assert_eq!(pose.radians, 0.);
    }
}

#[test]
fn floats_for_ever() {
    for (height, lift, delay) in PIECES {
        let pose = |time| LogoPose::at(Some(time + delay), px(height), lift, delay);
        let start = pose(1.);
        assert!((f32::from(start.rise - pose(601.).rise)).abs() < 0.001);
        assert!((start.radians - pose(731.).radians).abs() < 0.001);
    }
}

#[test]
fn the_word_is_behind() {
    let sheep = LogoPose::at(Some(1.), px(100.), 0.04, 0.);
    let word = LogoPose::at(Some(3.), px(100.), 0.04, 2.);
    assert_eq!(sheep.rise, word.rise);
    assert_eq!(sheep.radians, word.radians);
}

/// Where a 120 point logo at the window's corner paints its pieces `time` seconds into its
/// motion, and the window's scale.
fn logo_pieces(window: &mut VisualTestContext, time: f64) -> (LogoPieces, f32) {
    let side = px(120.);
    let bounds = Bounds::new(point(px(0.), px(0.)), Logo::size(side));
    window
        .update(|window, _| (Logo::pieces(bounds, side, Some(time), window), window.scale_factor()))
}

/// Where the word's transformation puts `from`, in device pixels.
fn moved(pieces: &LogoPieces, from: Point<Pixels>, scale: f32) -> Point<Pixels> {
    pieces.word_transformation.apply(from.map(|side| side * scale))
}

#[gpui::test]
fn rise_moves_up(cx: &mut TestAppContext) {
    for (height, lift, delay) in PIECES {
        let pose = LogoPose::at(Some(delay + 3.), px(height), lift, delay);
        assert!((f32::from(pose.rise) + height * lift).abs() < 0.001);
    }
    let window = cx.add_empty_window();
    // Each piece has its full rise 3 seconds after its delay.
    let (pieces, _) = logo_pieces(window, 3.);
    assert!(pieces.sheep.center().y < pieces.sheep_rest.center().y);
    let (pieces, scale) = logo_pieces(window, 5.);
    let middle = pieces.word.center();
    assert!(moved(&pieces, middle, scale).y < middle.y * scale);
}

#[gpui::test]
fn tilt_turns_about_the_middle(cx: &mut TestAppContext) {
    let left = LogoPose::at(Some(2.), px(29.), 0.15, 2.);
    let right = LogoPose::at(Some(5.65), px(29.), 0.15, 2.);
    assert!((left.radians.to_degrees() + 2.).abs() < 0.001);
    assert!((right.radians.to_degrees() - 2.).abs() < 0.001);

    let (pieces, scale) = logo_pieces(cx.add_empty_window(), 5.65);
    let word = pieces.word;
    let middle = word.center();
    let turned = moved(&pieces, middle, scale);
    assert!(f32::from(turned.x - middle.x * scale).abs() < 0.001);
    assert!(f32::from(turned.y - (middle.y + right.rise) * scale).abs() < 0.001);
    let left_edge = moved(&pieces, point(word.left(), middle.y), scale);
    let right_edge = moved(&pieces, point(word.right(), middle.y), scale);
    assert!(right_edge.y > left_edge.y, "{right_edge:?} is not below {left_edge:?}");
}

struct LogoFixture {
    show: bool,
    bob: bool,
    top: Pixels,
}

impl Render for LogoFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let logo = self.show.then(|| {
            Logo {
                side: px(120.),
                bob: self.bob,
                glow: true,
                theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
            }
            .element("logo-fixture".into(), cx)
        });
        ViewWorkCounter::root(
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .child(div().absolute().top(self.top).children(logo)),
            cx,
        )
    }
}

async fn logo_window(cx: &mut TestAppContext, bob: bool) -> WindowHandle<LogoFixture> {
    let opening = cx.update(|cx| {
        cx.open_window(Default::default(), move |_, cx| {
            cx.new(|_| LogoFixture { show: true, bob, top: px(0.) })
        })
    });
    cx.run_until_parked();
    opening.await.unwrap()
}

fn frame(cx: &TestAppContext, window: WindowHandle<LogoFixture>) -> usize {
    tick(cx, window, Duration::from_nanos(16_666_667))
}

fn tick<V: Render>(cx: &TestAppContext, window: WindowHandle<V>, interval: Duration) -> usize {
    cx.executor().advance_clock(interval);
    cx.update(|cx| window.update(cx, |_, window, cx| window.simulate_next_frame(cx))).unwrap()
}

fn set_logo(cx: &TestAppContext, window: WindowHandle<LogoFixture>, show: bool, bob: bool) {
    cx.update(|cx| {
        window.update(cx, |view, _, cx| {
            view.show = show;
            view.bob = bob;
            cx.notify();
        })
    })
    .unwrap();
}

/// A screen reader gets the logo, its sheep and its word together, as one image named "bae".
async fn logo_reads_as_one_image(cx: &mut TestAppContext, bob: bool) {
    let window = logo_window(cx, bob).await;
    let mut input = HarnessWindow::new(window.into(), cx);
    input.activate_accessibility();
    cx.run_until_parked();

    input.accessible_node("Image", "bae");
    let read = input.read_in_order();
    let images = read.iter().filter(|node| node["aria"]["role"] == "Image").count();
    assert_eq!(images, 1, "{read:?}");
    let painted = input.painted_elements();
    let painted: Vec<_> = painted.iter().filter(|(role, ..)| *role == ShotRole::Image).collect();
    let [(_, name, bounds)] = painted.as_slice() else { panic!("{painted:?}") };
    assert_eq!(name, "bae");
    // Layout rounds each side to the window's pixels.
    assert_eq!(bounds.size, Logo::size(px(120.)).map(|side| side.round()));
    assert_eq!(bounds.size.width, px(120.));
}

mod one_image_names_the_sheep_and_the_word {
    use super::*;

    #[gpui::test]
    async fn of_a_bobbing_logo(cx: &mut TestAppContext) {
        logo_reads_as_one_image(cx, true).await;
    }

    #[gpui::test]
    async fn of_a_still_logo(cx: &mut TestAppContext) {
        logo_reads_as_one_image(cx, false).await;
    }
}

#[gpui::test]
async fn floats_again_in_a_window(cx: &mut TestAppContext) {
    let window = logo_window(cx, true).await;
    assert!(frame(cx, window) > 0);
    set_logo(cx, window, false, true);
    frame(cx, window);
    assert_eq!(frame(cx, window), 0);
    set_logo(cx, window, true, true);
    assert!(frame(cx, window) > 0);
}

#[gpui::test]
async fn a_fixed_clock_holds_still(cx: &mut TestAppContext) {
    let motion = MotionSettings::default();
    cx.update(|cx| {
        cx.set_global(motion.clone());
        motion.set_fixed(true, cx);
    });
    let window = logo_window(cx, true).await;
    assert_eq!(frame(cx, window), 0);
    cx.update(|cx| motion.set_fixed(false, cx));
    cx.run_until_parked();
    assert!(frame(cx, window) > 0);
}

#[gpui::test]
async fn reduce_motion_holds_still(cx: &mut TestAppContext) {
    let (_change, reader) = async_channel::bounded(1);
    let counter = cx.update(|cx| {
        DesktopMotion::from_reader(Some(true), reader).install(cx);
        ViewWorkCounter::install(cx)
    });
    let window = logo_window(cx, true).await;
    assert_eq!(frame(cx, window), 0);
    WorkBudget::discrete("Open the logo with reduced motion")
        .allow_draws(1, "The first draw uses the desktop preference")
        .check(&counter.take())
        .unwrap();
}

#[gpui::test]
async fn desktop_motion_changes_the_running_logo_in_one_draw(cx: &mut TestAppContext) {
    let (change, reader) = async_channel::bounded(1);
    let counter = cx.update(|cx| {
        DesktopMotion::from_reader(Some(false), reader).install(cx);
        ViewWorkCounter::install(cx)
    });
    let window = logo_window(cx, true).await;
    assert!(frame(cx, window) > 0);
    counter.take();

    change.try_send(true).unwrap();
    cx.run_until_parked();
    let work = counter.take();
    assert_eq!(work[&window.window_id()].draws, 1);
    WorkBudget::discrete("Stop the running logo when the desktop reduces motion")
        .allow_draws(1, "The change redraws the window")
        .check(&work)
        .unwrap();
    // The moving logo may already have requested the next frame.
    frame(cx, window);
    assert_eq!(frame(cx, window), 0);

    change.try_send(false).unwrap();
    cx.run_until_parked();
    assert!(frame(cx, window) > 0);
}

#[gpui::test]
async fn desktop_motion_starts_animated_without_a_setting(cx: &mut TestAppContext) {
    let (change, reader) = async_channel::bounded(1);
    change.close();
    let counter = cx.update(|cx| {
        DesktopMotion::from_reader(None, reader).install(cx);
        ViewWorkCounter::install(cx)
    });
    let window = logo_window(cx, true).await;
    WorkBudget::discrete("Open the logo without a desktop motion setting")
        .allow_draws(1, "The first draw uses ordinary motion")
        .check(&counter.take())
        .unwrap();
    assert!(frame(cx, window) > 0);
}

#[gpui::test]
async fn change_adds_no_animation(cx: &mut TestAppContext) {
    let window = logo_window(cx, false).await;
    set_logo(cx, window, false, false);
    set_logo(cx, window, true, false);
    assert_eq!(frame(cx, window), 0);
}

#[gpui::test]
async fn explicit_animation_runs(cx: &mut TestAppContext) {
    let window = logo_window(cx, false).await;
    set_logo(cx, window, true, true);
    assert!(frame(cx, window) > 0);
}

async fn check_picture_motion(cx: &mut TestAppContext, hz: u32) {
    let interval = Duration::from_secs_f64(1. / f64::from(hz));
    let logo_ticks = (7.3 * f64::from(hz)).round() as usize;
    let pulse_ticks = (1.3 * f64::from(hz)).round() as usize;
    let counter = cx.update(|cx| {
        cx.set_reduce_motion(false);
        ViewWorkCounter::install(cx)
    });
    let window = logo_window(cx, true).await;
    HarnessWindow::new(window.into(), cx).set_viewport();
    cx.run_until_parked();
    tick(cx, window, interval);
    counter.take();
    for _ in 0..logo_ticks {
        assert_eq!(tick(cx, window, interval), 1);
        let work = counter.take();
        WorkBudget::discrete("Advance the floating logo")
            .allow_draws(1, "Both visible pieces share a frame")
            .check(&work)
            .unwrap();
        assert_eq!(work.values().map(|window| window.draws).sum::<usize>(), 1);
    }

    for (top, requests) in [(px(-114.), 1), (px(-160.), 0)] {
        cx.update(|cx| {
            window.update(cx, |view, _, cx| {
                view.top = top;
                cx.notify();
            })
        })
        .unwrap();
        tick(cx, window, interval);
        assert_eq!(tick(cx, window, interval), requests);
    }

    let source = cover("pulsing", "1");
    let fixture = CoverTest::open(Some(source.clone())).await;
    fixture.app.cx.update(|cx| cx.set_reduce_motion(false));
    fixture.app.cx.run_until_parked();
    fixture.counter.take();
    for _ in 0..pulse_ticks {
        assert_eq!(tick(&fixture.app.cx, fixture.window, interval), 0);
    }
    WorkBudget::discrete("Pulse a downloading cover")
        .allow_draws(0, "GPUI advances the pulse in the painted scene")
        .check(&fixture.counter.take())
        .unwrap();
    assert!(fixture.line.is_held(CALL));
    fixture.fake.answer_image(&source, 120, BridgePictureFit::Cover, Ok(None));
    fixture.line.release(CALL);
    fixture.settle();
    assert_eq!(tick(&fixture.app.cx, fixture.window, interval), 0);
    fixture.finish();
}

#[gpui::test]
async fn pictures_move_at_60_hz(cx: &mut TestAppContext) {
    check_picture_motion(cx, 60).await;
}

#[gpui::test]
async fn pictures_move_at_120_hz(cx: &mut TestAppContext) {
    check_picture_motion(cx, 120).await;
}
