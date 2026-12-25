//! The order of linked names in the languages that read from right to left.

use std::rc::Rc;

use bae_gpui_album_page::head_artists;
use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, GpuiThemeTextStyle},
    BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit, BridgeNameLink, BridgePersonLink,
    BridgeTermLabel,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::ui_store::LibraryPage;
use bae_gpui_work_budgets::release_details_open;
use gpui::{
    px, AppContext, Bounds, Context, Hsla, IntoElement, ParentElement, Pixels, Render,
    ScaledPixels, Styled, TestAppContext, Window,
};

use super::stage::{answering, credit_line, Album, Details, Stage};
use crate::{
    painted_scene::Painter, release_details_fixtures::details, stage, test_strings::strings_in,
};

const LATIN: &[&str] = &["Mara Quill", "Tomas Reye", "Juno Vale"];
const HEBREW: &[&str] = &["אבגד", "הוזח", "טיכל"];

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
        stage.window.input("Open an artist", |window| window.click(id));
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

#[gpui::test]
async fn english_starts_the_artists_at_the_left(_cx: &mut TestAppContext) {
    let [first, second, third] = header_names("en-US", LATIN).await;
    assert!(first.right() <= second.left(), "{first:?} {second:?}");
    assert!(second.right() <= third.left(), "{second:?} {third:?}");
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

const PRODUCERS: [&str; 6] = [
    "Rowan Ashgrove",
    "Linnea Marsh",
    "Orrin Fernhollow",
    "Sable Winterby",
    "Corin Thistledown",
    "Wren Harbourside",
];

#[gpui::test]
async fn hebrew_credit_names_that_wrap_start_each_line_at_the_right(_cx: &mut TestAppContext) {
    let mut release = details("Low Tide Hours", "Juno Vale");
    let people = PRODUCERS.iter().map(|name| BridgeNameLink {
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
    let album = Album { language: "he", ..Album::default() };
    let answers = answering("release-1", vec![Some(release)]);
    let mut stage = Stage::open(album, "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });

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

impl Render for CutArtists {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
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
        let of_color = |color: Hsla| {
            let sprites = painted.sprites.iter().filter(move |sprite| sprite.color == color);
            sprites.map(|sprite| sprite.bounds)
        };
        let mut marks: Vec<_> = of_color(Hsla::from(stage::theme().accent())).collect();
        marks.sort_by(|a, b| a.left().partial_cmp(&b.left()).expect("finite places"));
        let primary = Hsla::from(stage::theme().color(GpuiThemeColor::TEXT_PRIMARY));
        let comma = of_color(primary).next().expect("the comma is painted");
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
