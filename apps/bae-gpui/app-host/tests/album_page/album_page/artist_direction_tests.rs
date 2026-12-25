//! The order of linked names in the languages that read from right to left.

use std::rc::Rc;

use bae_gpui_album_page::head_artists;
use bae_gpui_album_tracks::GpuiPeopleText;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, CreditLineText},
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle},
    BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit, BridgeNameLink, BridgePersonLink,
    BridgeTermLabel,
};
use bae_gpui_bae_kit_views::{focus, shaped_width, view_work_counter::ViewWorkCounter};
use bae_gpui_components::GpuiLinkText;
use bae_gpui_services::ui_store::LibraryPage;
use bae_gpui_work_budgets::{release_details_open, WorkBudget};
use gpui::{
    div, px, AppContext, Bounds, Context, Div, FocusHandle, Hsla, IntoElement, Modifiers,
    ParentElement, Pixels, Render, ScaledPixels, Styled, TestAppContext, Window,
};

use super::stage::{answering, credit_line, Album, Details, Stage};
use crate::{
    component_window::{tab_to, ComponentWindow},
    painted_scene::Painter,
    release_details_fixtures::details,
    stage,
    test_strings::strings_in,
};

const LATIN: &[&str] = &["Mara Quill", "Tomas Reye", "Juno Vale"];
const HEBREW: &[&str] = &["אבגד", "הוזח", "טיכל"];

/// The budget of a click that moves the pointer onto a name in a line of several.
fn link_press(label: &'static str) -> WorkBudget {
    let draws = "the press and release, then the link underlines under the pointer";
    WorkBudget::discrete(label).allow_draws(3, draws)
}

/// The boxes of the header's three names, in the order of the names, after a
/// click on each has opened its person.
async fn header_names(
    language: &'static str,
    artists: &'static [&'static str],
) -> [Bounds<Pixels>; 3] {
    let album = Album { language, artists, ..Album::default() };
    let mut stage = Stage::open(album, "release-1", Details::default()).await;
    let ids = ["album-header-artists-0", "album-header-artists-2", "album-header-artists-4"];
    let boxes = ids.map(|id| {
        let bounds = stage.window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("the window draws no {id}"))
    });
    for (id, person) in ids.into_iter().zip(["artist", "artist-1", "artist-2"]) {
        stage.window.counted(link_press("Open an artist"), |window| window.click(id));
        assert_eq!(stage.page(), Some(LibraryPage::Person(person.into())));
    }
    stage.finish();
    boxes
}

async fn artists_start_at_the_right(language: &'static str, artists: &'static [&'static str]) {
    let [first, second, third] = header_names(language, artists).await;
    assert!(first.left() >= second.right(), "{first:?} {second:?}");
    assert!(second.left() >= third.right(), "{second:?} {third:?}");
}

#[gpui::test]
async fn hebrew_starts_latin_artists_at_the_right(_cx: &mut TestAppContext) {
    artists_start_at_the_right("he", LATIN).await;
}

#[gpui::test]
async fn hebrew_starts_hebrew_artists_at_the_right(_cx: &mut TestAppContext) {
    artists_start_at_the_right("he", HEBREW).await;
}

#[gpui::test]
async fn arabic_starts_latin_artists_at_the_right(_cx: &mut TestAppContext) {
    artists_start_at_the_right("ar", LATIN).await;
}

#[gpui::test]
async fn arabic_starts_hebrew_artists_at_the_right(_cx: &mut TestAppContext) {
    artists_start_at_the_right("ar", HEBREW).await;
}

async fn artists_start_at_the_left(artists: &'static [&'static str]) {
    let [first, second, third] = header_names("en-US", artists).await;
    assert!(first.right() <= second.left(), "{first:?} {second:?}");
    assert!(second.right() <= third.left(), "{second:?} {third:?}");
}

#[gpui::test]
async fn english_starts_the_artists_at_the_left(_cx: &mut TestAppContext) {
    artists_start_at_the_left(LATIN).await;
}

#[gpui::test]
async fn hebrew_names_in_an_english_line_follow_each_other_to_the_right(_cx: &mut TestAppContext) {
    artists_start_at_the_left(HEBREW).await;
}

struct Artists;

impl Render for Artists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiThemeTextStyle::HEADING.styled_div(true).flex().child(head_artists(
            &credit_line(HEBREW),
            Rc::new(|_, _, _| {}),
            stage::theme(),
            &strings_in("he"),
        ))
    }
}

/// The comma is next to the name it follows and the "and" letter next to the
/// name it precedes, each with its space on the other side.
#[test]
fn hebrew_joining_words_read_from_right_to_left() {
    let painted = Painter::new().paint(|_, cx| {
        strings_in("he").set_layout_direction(cx);
        cx.new(|_| Artists)
    });
    let sorted = |color: Hsla| {
        let mut boxes: Vec<Bounds<ScaledPixels>> = painted
            .sprites
            .iter()
            .filter(|sprite| sprite.color == color)
            .map(|sprite| sprite.bounds)
            .collect();
        boxes.sort_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite places"));
        boxes
    };
    let letters = sorted(Hsla::from(stage::theme().accent()));
    let joins = sorted(Hsla::from(stage::theme().color(GpuiThemeColor::TEXT_PRIMARY)));
    assert_eq!((letters.len(), joins.len()), (12, 2), "{painted:?}");
    // Each name has four letters, and the third name is at the left.
    let (third, second, first) = (&letters[0..4], &letters[4..8], &letters[8..12]);
    let (and, comma) = (joins[0], joins[1]);
    assert!(third[3].right() <= and.left() && and.right() <= second[0].left(), "{painted:?}");
    assert!(second[3].right() <= comma.left() && comma.right() <= first[0].left(), "{painted:?}");
    assert!(and.left() - third[3].right() < second[0].left() - and.right(), "{painted:?}");
    assert!(first[0].left() - comma.right() < comma.left() - second[3].right(), "{painted:?}");
}

const PRODUCERS: [&str; 15] = [
    "Ashgrove",
    "Marsh",
    "Fernhollow",
    "Winterby",
    "Thistledown",
    "Harbourside",
    "Quillon",
    "Brackenridge",
    "Ellowyn",
    "Saltmarsh",
    "Rookwood",
    "Hollowell",
    "Greyfen",
    "Wyndham",
    "Larkspur",
];

/// The Details sheet in `language`, open over a release whose one credit is for `producers`.
async fn producer_details(language: &'static str, producers: &[&str]) -> Stage {
    let mut release = details("Low Tide Hours", "Juno Vale");
    let people = producers.iter().map(|name| BridgeNameLink {
        name: (*name).into(),
        link: BridgePersonLink::Artist { id: (*name).into() },
        picture: None,
    });
    release.credit_sections.push(BridgeCreditsSection::Production {
        credits: vec![BridgeDetailsCredit {
            role: BridgeCreditRole {
                role: BridgeTermLabel::Verbatim { text: "Producer".into() },
                qualifiers: Vec::new(),
            },
            people: people.collect(),
            picture: None,
            tracks: None,
        }],
    });
    let album = Album { language, ..Album::default() };
    let answers = answering("release-1", vec![Some(release)]);
    let mut stage = Stage::open(album, "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });
    stage
}

#[gpui::test]
async fn hebrew_credit_names_that_wrap_start_each_line_at_the_right(_cx: &mut TestAppContext) {
    let mut stage = producer_details("he", &PRODUCERS).await;

    let boxes: Vec<_> = (0..PRODUCERS.len())
        .map(|place| {
            // Each name but the first follows the words that join it to the one before.
            let id = format!("details-credit-2-0-{}", place * 2).leak();
            let bounds = stage.window.input.visual.debug_bounds(id);
            bounds.unwrap_or_else(|| panic!("the window draws no {id}"))
        })
        .collect();
    let line_right = boxes[0].right();
    let mut lines = 1;
    for pair in boxes.windows(2) {
        let (before, after) = (pair[0], pair[1]);
        if after.top() == before.top() {
            assert!(after.right() <= before.left(), "{boxes:?}");
        } else {
            lines += 1;
            assert!(after.top() > before.top(), "{boxes:?}");
            assert_eq!(after.right(), line_right, "{boxes:?}");
        }
    }
    assert!(lines > 1, "{boxes:?}");
    stage.finish();
}

/// Three names of ten like letters each, which together take two lines of [`CutArtists`].
const LONG: &[&str] = &["oooooooooo", "nnnnnnnnnn", "uuuuuuuuuu"];

/// The header's artists in a language, in a line of a width too narrow for them.
#[derive(Clone, Copy)]
struct CutArtists {
    language: &'static str,
    artists: &'static [&'static str],
    width: f32,
}

impl CutArtists {
    fn line(self) -> Div {
        let artists = head_artists(
            &credit_line(self.artists),
            Rc::new(|_, _, _| {}),
            stage::theme(),
            &strings_in(self.language),
        );
        GpuiThemeTextStyle::HEADING
            .styled_div(true)
            .whitespace_nowrap()
            .w(px(self.width))
            .flex()
            .child(artists)
    }
}

impl Render for CutArtists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.line()
    }
}

/// What a line of [`CutArtists`] paints of the names, from left to right.
struct CutLine {
    /// The names' letters and ellipses.
    marks: Vec<Bounds<ScaledPixels>>,
    /// The comma after the first name.
    comma: Bounds<ScaledPixels>,
}

impl CutLine {
    fn paint(line: CutArtists) -> Self {
        let painted = Painter::new().paint(|_, cx| {
            strings_in(line.language).set_layout_direction(cx);
            cx.new(|_| line)
        });
        let accent = Hsla::from(stage::theme().accent());
        let sprites = painted.sprites.iter();
        // An ellipsis after words between names has their color.
        let marks = sprites.filter(|sprite| sprite.color == accent || is_ellipsis(&sprite.bounds));
        let mut marks: Vec<_> = marks.map(|sprite| sprite.bounds).collect();
        marks.sort_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite places"));
        let primary = Hsla::from(stage::theme().color(GpuiThemeColor::TEXT_PRIMARY));
        let comma = painted
            .sprites
            .iter()
            .find(|sprite| sprite.color == primary && !is_ellipsis(&sprite.bounds))
            .map(|sprite| sprite.bounds)
            .expect("the comma is painted");
        Self { marks, comma }
    }
}

/// Whether `mark` is a letter: an ellipsis is much lower than `letter`, one of them.
fn is_letter(mark: &Bounds<ScaledPixels>, letter: Bounds<ScaledPixels>) -> bool {
    mark.size.height > letter.size.height / 2.
}

/// The first name keeps its ten letters before the comma, and the line ends with
/// an ellipsis.
#[test]
fn a_cut_line_of_artists_ends_with_an_ellipsis() {
    let line = CutArtists { language: "en-US", artists: LONG, width: 160. };
    let CutLine { marks, comma } = CutLine::paint(line);
    let letter = marks[0];
    let first = marks.iter().filter(|mark| mark.right() <= comma.left());
    assert_eq!(first.filter(|mark| is_letter(mark, letter)).count(), 10, "{marks:?}");
    assert!(!is_letter(marks.last().expect("the names are painted"), letter), "{marks:?}");
}

/// In Hebrew the first name is whole at the right and the cut is at its left.
#[test]
fn a_cut_line_of_artists_in_hebrew_keeps_the_first_name_at_the_right() {
    let line = CutArtists { language: "he", artists: LONG, width: 160. };
    let CutLine { marks, comma } = CutLine::paint(line);
    let letter = *marks.last().expect("the names are painted");
    let (first, rest): (Vec<_>, Vec<_>) =
        marks.iter().partition(|mark| mark.left() >= comma.right());
    assert_eq!(first.iter().filter(|mark| is_letter(mark, letter)).count(), 10, "{marks:?}");
    assert!(rest.iter().any(|mark| !is_letter(mark, letter)), "{marks:?}");
    assert!(rest.iter().filter(|mark| is_letter(mark, letter)).count() < 10, "{marks:?}");
}

/// Twelve artists, more than the line has room for: more than eight are whole, and the line is
/// cut once.
#[test]
fn a_cut_line_of_many_artists_is_cut_once() {
    let line = CutArtists { language: "en-US", artists: &["oo"; 12], width: 340. };
    let CutLine { marks, .. } = CutLine::paint(line);
    let letter = marks[0];
    let (letters, ellipses): (Vec<&Bounds<ScaledPixels>>, Vec<_>) =
        marks.iter().partition(|mark| is_letter(mark, letter));
    assert!((18..24).contains(&letters.len()), "{marks:?}");
    assert_eq!(ellipses.len(), 1, "{marks:?}");
}

/// One artist is a link with no text around it, and is cut too.
#[test]
fn a_long_single_artist_ends_with_an_ellipsis() {
    let artists = &["oooooooooooooooooooooooooooooooooooooooo"];
    let line = CutArtists { language: "en-US", artists, width: 160. };
    let mut line_end = 0.;
    let painted = Painter::new().paint(|window, cx| {
        line_end = line.width * window.scale_factor();
        cx.new(|_| line)
    });
    let marks = painted.sprites.iter().map(|sprite| sprite.bounds);
    let last = marks.max_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite places"));
    let last = last.expect("the line is painted");
    assert!(is_ellipsis(&last) && last.right().as_f32() <= line_end, "{line_end} {last:?}");
}

/// The width of a line of [`LONG`] that fits the first name, its comma and space, and half an
/// ellipsis.
fn after_the_first_comma(window: &Window) -> f32 {
    let style = GpuiThemeTextStyle::HEADING;
    let width =
        |text: &'static str| shaped_width(text.into(), style.font(), style.size, window).as_f32();
    width("oooooooooo, ") + width("…") / 2.
}

/// [`LONG`]'s line in `language`, cut after the first comma: every glyph from left to right, and
/// where the line ends.
fn cut_after_the_first_comma(language: &'static str) -> (Vec<Bounds<ScaledPixels>>, f32) {
    let mut line_end = 0.;
    let painted = Painter::new().paint(|window, cx| {
        let width = after_the_first_comma(window);
        line_end = width * window.scale_factor();
        cx.new(|_| CutArtists { language, artists: LONG, width })
    });
    let mut marks: Vec<_> = painted.sprites.iter().map(|sprite| sprite.bounds).collect();
    marks.sort_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite places"));
    (marks, line_end)
}

/// Whether `mark` is an ellipsis, which is much wider than it is high.
fn is_ellipsis(mark: &Bounds<ScaledPixels>) -> bool {
    mark.size.width > mark.size.height * 3.
}

#[test]
fn a_line_cut_after_a_comma_ends_with_an_ellipsis() {
    let (marks, line_end) = cut_after_the_first_comma("en-US");
    let last = marks.last().expect("the line is painted");
    assert!(is_ellipsis(last) && last.right().as_f32() <= line_end, "{line_end} {marks:?}");
}

#[test]
fn a_hebrew_line_cut_after_a_comma_ends_with_an_ellipsis_at_the_left() {
    let (marks, _) = cut_after_the_first_comma("he");
    let first = marks.first().expect("the line is painted");
    assert!(is_ellipsis(first) && first.left().as_f32() >= 0., "{marks:?}");
}

/// [`LONG`]'s line cut after the first comma, with a link after it, in a window.
struct CutWindow {
    line: CutArtists,
    root: FocusHandle,
}

impl Render for CutWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let after = GpuiLinkText {
            id: "after".into(),
            text: "After".into(),
            tint: None,
            theme: stage::theme(),
            open: Rc::new(|_, _| {}),
        };
        let content = div().child(self.line.line()).child(after);
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

async fn cut_window() -> ComponentWindow<CutWindow> {
    ComponentWindow::open(|window, cx| {
        focus::bind_keys(cx);
        let root = cx.focus_handle();
        window.focus(&root, cx);
        let width = after_the_first_comma(window);
        CutWindow { line: CutArtists { language: "en-US", artists: LONG, width }, root }
    })
    .await
}

#[gpui::test]
async fn tab_reaches_the_artists_that_show(_cx: &mut TestAppContext) {
    let mut stage = cut_window().await;
    stage.input.activate_accessibility();
    stage.app.settle().unwrap();
    for reached in [LONG[0], "After"] {
        stage.input.shortcut("tab");
        stage.app.settle().unwrap();
        assert_eq!(stage.input.focused_aria()["label"], reached);
    }
    let links: Vec<_> = stage
        .input
        .read_aria()
        .into_iter()
        .filter(|node| node["role"] == "Link" && node["label"] != "After")
        .map(|node| node["label"].clone())
        .collect();
    assert_eq!(links, [LONG[0]]);
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_the_artists_past_the_cut(_cx: &mut TestAppContext) {
    let mut stage = cut_window().await;
    stage.input.activate_accessibility();
    stage.app.settle().unwrap();
    let sentence = credit_line(LONG).text(&strings_in("en-US"));
    let nodes: Vec<_> = stage
        .input
        .read_aria()
        .into_iter()
        .filter(|node| node["role"] == "Link" || node["role"] == "Label")
        .take_while(|node| node["label"] != "After")
        .collect();
    let [link, rest] = nodes.as_slice() else { panic!("the line is a link and words: {nodes:?}") };
    assert_eq!((&link["role"], &link["label"]), (&"Link".into(), &LONG[0].into()));
    assert_eq!(rest["role"], "Label");
    let rest = rest["value"].as_str().expect("the words have a value");
    assert_eq!(format!("{}{rest}", LONG[0]), sentence);
    stage.finish();
}

#[gpui::test]
async fn an_artist_cut_in_its_middle_opens_its_page(_cx: &mut TestAppContext) {
    // Wider than the window.
    let long: &'static str = "o".repeat(300).leak();
    let artists = vec!["Mara Quill", long].leak();
    let album = Album { artists, ..Album::default() };
    let mut stage = Stage::open(album, "release-1", Details::default()).await;
    let cut = stage.window.input.visual.debug_bounds("album-header-artists-2");
    let cut = cut.expect("the window draws the second artist");
    assert!(cut.right() <= px(800.), "{cut:?}");

    stage
        .window
        .counted(link_press("Open an artist"), |window| window.click("album-header-artists-2"));
    assert_eq!(stage.page(), Some(LibraryPage::Person("artist-1".into())));
    stage.finish();
}

/// Producers of two words each, which together take several lines of the Details sheet.
const TWO_WORD_PRODUCERS: [&str; 8] = [
    "Rowan Ashgrove",
    "Linnea Marsh",
    "Orrin Fernhollow",
    "Sable Winterby",
    "Corin Thistledown",
    "Wren Harbourside",
    "Ilse Brackenridge",
    "Tamsin Pennywhistle",
];

#[gpui::test]
async fn a_credit_name_that_wraps_opens_from_each_line(_cx: &mut TestAppContext) {
    let mut stage = producer_details("en-US", &TWO_WORD_PRODUCERS).await;
    // Each name but the first follows the words that join it to the one before.
    let (name, ids) = TWO_WORD_PRODUCERS
        .iter()
        .enumerate()
        .find_map(|(place, name)| {
            let first: &'static str = format!("details-credit-2-0-{}", place * 2).leak();
            let second: &'static str = format!("{first}-part-1").leak();
            stage.shows(second).then_some((*name, [first, second]))
        })
        .expect("a name breaks between its words");

    let page = LibraryPage::Person(name.into());
    for id in ids {
        stage.window.counted(link_press("Open a producer"), |window| window.click(id));
        assert_eq!(stage.page(), Some(page.clone()), "{id}");
        let ui = stage.ui.clone();
        stage.window.input.visual.update(|_, cx| {
            ui.update(cx, |ui, cx| ui.close_library_page(&page, cx));
        });
        // A link closes the sheet. Opening it again is not what this test counts.
        stage.window.input.click("album-header-details");
        stage.window.app.settle().unwrap();
    }
    tab_to(&mut stage.window.app, &mut stage.window.input, name);
    stage.window.input.shortcut("tab");
    stage.window.app.settle().unwrap();
    assert_ne!(stage.window.input.focused_aria()["label"], name);
    stage.window.input.accessible_node("Link", name);
    stage.finish();
}

/// Two artists in a column that fits one word of the first, so the second line of that name is
/// right under its first.
struct WrappedName {
    root: FocusHandle,
}

impl Render for WrappedName {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let style = GpuiThemeTextStyle::BODY;
        let word = shaped_width("oooooooooo".into(), style.font(), style.size, window);
        let artists = credit_line(&["oooooooooo oooooooooo", "Juno Vale"]);
        let strings = strings_in("en-US");
        let names = GpuiPeopleText {
            id: "names".into(),
            sentence: artists.name_sentence(&strings),
            tint: None,
            one_line: false,
            direction: TextDirection::translated(&strings),
            theme: stage::theme(),
            open: Rc::new(|_, _, _| {}),
        };
        let content = style.styled_div(true).w(word * 1.5).child(names);
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

#[gpui::test]
async fn a_wrapped_name_stays_underlined_under_the_pointer(_cx: &mut TestAppContext) {
    let mut stage = ComponentWindow::open(|window, cx| {
        let root = cx.focus_handle();
        window.focus(&root, cx);
        WrappedName { root }
    })
    .await;
    let mut line = |id| stage.input.visual.debug_bounds(id).expect("the name takes two lines");
    let (first, second) = (line("names-0"), line("names-0-part-1"));
    // One move takes the pointer from the first line to the second.
    for (label, at) in [("Point at the first line", first), ("Point at the second", second)] {
        stage.input(label, |window| {
            window.visual.simulate_mouse_move(at.center(), None, Modifiers::none());
        });
        let underlines = stage.input.visual.update(|window, _| window.painted_underlines());
        assert!(!underlines.is_empty(), "{label}: {first:?} {second:?}");
    }
    stage.finish();
}
