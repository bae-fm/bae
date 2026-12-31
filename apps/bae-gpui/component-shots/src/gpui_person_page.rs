//! The person page over the preview's sample person.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeSize, ThemeSpace},
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumLayout, BridgeCoverImageSource,
    BridgeCreditLine, BridgeCreditRole, BridgeCreditedName, BridgeImageRef, BridgeLibraryImageType,
    BridgeLinkSite, BridgeListedAlbum, BridgeListedRows, BridgeListedSection, BridgeListedWork,
    BridgeMembershipDiscogsPages, BridgeOtherName, BridgePeopleListRows, BridgePersonBio,
    BridgePersonHead, BridgePersonListing, BridgePersonMember, BridgePersonRoleKey,
    BridgePersonSectionKind, BridgePersonShownText, BridgePersonSource, BridgePersonWork,
    BridgePictureFit, BridgeTermLabel, BridgeWebLink, BridgeWorkSummary, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakeLibrary, FakePeople, FakePeopleFixtures, FakePictureText,
    OwedAnswers,
};
use bae_gpui_library_browse::{
    GpuiArtistAlbumGrid, GpuiPersonPage, LibraryPagePlace, LibraryPageServices, PersonPageActions,
};
use bae_gpui_library_kit::{BrowseLists, LibraryBrowseSession};
use bae_gpui_page_heading::LibraryPageScrolls;
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, header_collapse::HeaderCollapse, ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, Context, Entity, FocusHandle,
    HeadlessAppContext, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Pixels, PlatformInput, Render, ScrollDelta, ScrollEvent, Styled, Window,
};

use crate::{
    gpui_picture_sections,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

const PERSON: &str = "juno-vale";
/// The width of the board's card, its padding included.
const CARD: Pixels = px(842.);
/// The gap the Library keeps around a card opened in place, which the board's card has none of.
const OUTER: Pixels = px(24.);
const BIO: &str = "Juno Vale is a singer and pianist who writes slow, close songs for voice and \
    piano. She made her first record in a borrowed church hall and has worked with the same \
    producer since. Her songs are recorded live in one room, with the singer and the piano close \
    to the microphones, and she has toured the same small halls every autumn for ten years. Her \
    second record sold out its first pressing in a week, and she still answers every letter she \
    gets. She now writes for other singers as well, and teaches a short course on writing for \
    voice each spring.";

#[derive(Clone, Copy, PartialEq)]
enum State {
    AlbumsAndARole,
    OtherNames,
    DiscogsNotice,
    Members,
    NoPicture,
    MenuOpen,
    SectionHeadingHeld,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.person-page.albums-and-a-role", |w, cx| {
        draw(State::AlbumsAndARole, px(864.), w, cx)
    }),
    component("gpui.component.person-page.other-names", |w, cx| {
        draw(State::OtherNames, px(286.), w, cx)
    }),
    component("gpui.component.person-page.discogs-notice", |w, cx| {
        draw(State::DiscogsNotice, px(303.), w, cx)
    }),
    component("gpui.component.person-page.members", |w, cx| draw(State::Members, px(483.), w, cx)),
    component("gpui.component.person-page.no-picture", |w, cx| {
        draw(State::NoPicture, px(286.), w, cx)
    }),
    component("gpui.component.person-page.menu-open", |w, cx| {
        draw(State::MenuOpen, px(408.), w, cx)
    }),
    component("gpui.component.person-page.section-heading-held", |w, cx| {
        draw(State::SectionHeadingHeld, px(348.), w, cx)
    }),
];

struct Sheet {
    page: Entity<GpuiPersonPage<FakePeople, FakeImages>>,
    stack: Entity<Presentations>,
    focus: FocusHandle,
    height: Pixels,
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // The page keeps the Library's gaps around its card, which the board's row leaves out.
        let page = div()
            .w(CARD + OUTER * 2.)
            .h(self.height + OUTER)
            .mx(-OUTER)
            .mb(-OUTER)
            .child(self.page.clone());
        focus::window_root(
            div().size_full().child(preview(page)).child(self.stack.clone()),
            &self.focus,
        )
    }
}

fn draw(state: State, height: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
    let sheet = window
        .use_keyed_state("person-page-sheet", cx, |window, cx| sheet(state, height, window, cx));
    div().size_full().child(sheet).into_any_element()
}

fn sheet(state: State, height: Pixels, window: &mut Window, cx: &mut Context<Sheet>) -> Sheet {
    let line = FakeBridgeHost::empty_device().line.clone();
    let images = Arc::new(FakeImages::new(line.clone()));
    let fixtures = fixtures(state, &images, window.scale_factor());
    let images = ImageStore::new(images, cx.background_executor().clone());
    gpui_picture_sections::stage(line.clone(), images.clone(), cx);
    cx.set_global(Shown(state));

    let (services, stack, focus_handle) = page_services(line, fixtures, images, window, cx);
    let actions = PersonPageActions { merge: Box::new(|_, _, _, _| {}) };
    let page = cx.new(|cx| {
        let place = LibraryPagePlace::InPlace;
        GpuiPersonPage::new(PERSON.into(), place, services, actions, window, cx)
    });
    Sheet { page, stack, focus: focus_handle, height }
}

/// What a Library page reads through, over a fake library whose people answer `fixtures` and
/// whose pictures answer through `images`, with the window's presentations and root focus.
pub(super) fn page_services<T: 'static>(
    line: OwedAnswers,
    fixtures: FakePeopleFixtures,
    images: ImageStore<FakeImages>,
    window: &mut Window,
    cx: &mut Context<T>,
) -> (LibraryPageServices<FakePeople, FakeImages>, Entity<Presentations>, FocusHandle) {
    let handle = FakeBridgeHost::empty_device()
        .prepared(Arc::new(FakeLibrary::new("library-page")))
        .open(false)
        .expect("the fake library opens");
    let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
    let library = Rc::new(Library::new(handle, reporter.clone()));
    let count = UnansweredCount::default();
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let settings = std::env::temp_dir().join("bae-gpui-library-page-shot");
    let lists = BrowseLists::new(
        library.clone(),
        BrowseSortPreferences::new(&settings),
        &count,
        |operation, error, _: &mut App| unreachable!("{operation}: {error}"),
        |operation, error| unreachable!("{operation}: {error}"),
        cx,
    );
    let browse = LibraryBrowseSession::new(
        library,
        lists,
        ui.clone(),
        count.clone(),
        |operation, error, _: &mut App| unreachable!("{operation}: {error}"),
        |operation, error| unreachable!("{operation}: {error}"),
        cx,
    );

    let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
    let strings = cx.new(|_| BaeShotLook::strings());
    let focus_handle = cx.focus_handle();
    let stack = cx.new(|cx| {
        Presentations::new(focus_handle.clone(), theme.clone(), strings.clone(), true, window, cx)
    });
    let pictures = PictureServices::new(
        Arc::new(FakePeople::new(line, Arc::new(fixtures))),
        images,
        ui,
        strings,
        theme,
        reporter,
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        UnansweredCount::default(),
    );
    let services = LibraryPageServices::new(
        pictures,
        browse,
        cx.new(|_| LibraryPageScrolls::new(Rc::new(RefCell::new(HeaderCollapse::default())))),
        stack.clone(),
        Rc::new(|_, _, _| unreachable!("a shot opens no page")),
        Rc::new(|_, _, _| unreachable!("a shot opens no picture dialog")),
        Arc::new(FakePictureText::default()),
    );
    (services, stack, focus_handle)
}

/// Settle the page, then open its menu or scroll it, as the state has it.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    gpui_picture_sections::settle(cx, window)?;
    let shown = cx.update(|cx| cx.global::<Shown>().0);
    match shown {
        State::MenuOpen => {
            cx.update_window(window, |_, window, cx| {
                // The ⋯ at the sidebar's top right corner, in the card's row.
                let size = window.viewport_size();
                let card_top = (size.height - px(408.)) / 2.;
                let right = (size.width + CARD) / 2.;
                let at = point(right - px(24.) - px(12.), card_top + px(24.) + px(6.));
                let (button, position) = (MouseButton::Left, at);
                let down = MouseDownEvent { button, position, ..Default::default() };
                let up = MouseUpEvent { button, position, ..Default::default() };
                window.dispatch_event(PlatformInput::MouseDown(down), cx);
                window.dispatch_event(PlatformInput::MouseUp(up), cx);
            })?;
        }
        // The list lays out rows as they near the viewport, and stops a scroll at the last
        // laid out, so the page scrolls its 320 points in two turns.
        State::SectionHeadingHeld => {
            scroll(cx, window, px(-160.))?;
            gpui_picture_sections::settle(cx, window)?;
            scroll(cx, window, px(-160.))?;
        }
        _ => return Ok(()),
    }
    gpui_picture_sections::settle(cx, window)
}

/// Turn the wheel over the middle of the page, `by` points down the list.
fn scroll(cx: &mut HeadlessAppContext, window: AnyWindowHandle, by: Pixels) -> gpui::Result<()> {
    cx.update_window(window, |_, window, cx| {
        let size = window.viewport_size();
        let scroll = ScrollEvent {
            position: point(size.width / 2., size.height / 2.),
            delta: ScrollDelta::Pixels(point(px(0.), by)),
            ..Default::default()
        };
        window.dispatch_event(PlatformInput::Scroll(scroll), cx);
    })
}

/// The state of the scene being captured.
struct Shown(State);

impl gpui::Global for Shown {}

fn picture(title: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: title.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// Answer the picture of `title` at `side`, for the board's art of that title.
fn answer(images: &FakeImages, title: &str, side: Pixels, scale: f32) {
    let pixels = ImageStore::<FakeImages>::pixel_width(side.into(), scale);
    let content = ImageContent::Picture(BridgeCoverImageSource::Library { image: picture(title) });
    images.answer_image(
        &content,
        pixels,
        BridgePictureFit::Cover,
        Ok(Some(board_picture_bytes(title))),
    );
}

fn fixtures(state: State, images: &FakeImages, scale: f32) -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    let head = BridgePersonHead {
        person_id: PERSON.into(),
        name: "Juno Vale".into(),
        picture: (state != State::NoPicture).then(|| picture("Juno Vale")),
        also_known_as: (state == State::OtherNames)
            .then(|| vec![BridgeOtherName { key: "j".into(), name: "J. Vale".into() }]),
        linked: Vec::new(),
        unlinked: Vec::new(),
    };
    answer(images, "Juno Vale", px(120.), scale);
    fixtures.head.set(PERSON.into(), vec![Ok(Some(head))]);
    let link = |site: BridgeLinkSite, url: &str| BridgeWebLink {
        url: url.into(),
        site,
        opens_at_once: true,
    };
    let shown = BridgePersonShownText {
        bio: Some(BridgePersonBio { text: BIO.into(), source: BridgePersonSource::Wikipedia }),
        links: Some(vec![
            link(BridgeLinkSite::Wikipedia, "https://example.invalid/wikipedia"),
            link(BridgeLinkSite::Website, "https://example.invalid/website"),
            link(BridgeLinkSite::Discogs, "https://example.invalid/discogs"),
        ]),
        discogs_page: (state == State::DiscogsNotice)
            .then(|| "https://example.invalid/discogs".parse().expect("a valid address")),
    };
    fixtures.shown_text.set((PERSON.into(), "en-US".into()), vec![Ok(shown)]);

    let sections = sections(state, images, scale, &mut fixtures);
    for per_row in 1..=12 {
        let listing = BridgePersonListing { sections: sections.clone(), notice: None };
        let layout = BridgeAlbumLayout::Tiles { per_row };
        fixtures.listings.set((PERSON.into(), layout), vec![Ok(listing)]);
    }
    fixtures
}

fn section(kind: BridgePersonSectionKind, count: u64) -> BridgeListedSection {
    BridgeListedSection {
        kind,
        count,
        held: count,
        shown: count,
        most: count,
        shows_see_all: false,
        discogs_page: None,
    }
}

fn sections(
    state: State,
    images: &FakeImages,
    scale: f32,
    fixtures: &mut FakePeopleFixtures,
) -> Vec<BridgeListedSection> {
    match state {
        State::AlbumsAndARole => {
            let albums = BridgePersonSectionKind::Albums;
            let piano = BridgePersonSectionKind::Role {
                heading: BridgeCreditRole {
                    role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                    qualifiers: Vec::new(),
                },
                role: BridgePersonRoleKey { role: "piano".into(), role_words: None },
            };
            let tiles = |fixtures: &mut FakePeopleFixtures,
                         kind: &BridgePersonSectionKind,
                         entries: &[(&str, Option<i32>, Option<&str>)]| {
                let rows = entries
                    .iter()
                    .map(|&(title, year, artist)| {
                        // The tiles decode at the widest a column of the card's rows grows.
                        let column = CARD - px(48.) - px(174.) - ThemeSpace::PAGE;
                        let side = GpuiArtistAlbumGrid::new(column).widest_tile();
                        answer(images, title, side, scale);
                        BridgeListedAlbum::Held { album: appearance(title, year, artist) }
                    })
                    .collect::<Vec<_>>();
                let count = rows.len() as u64;
                let rows = BridgeListedRows::Albums { count, rows, discogs_page: None };
                fixtures.set_section_list(PERSON, kind, vec![Ok(rows)]);
            };
            tiles(
                fixtures,
                &albums,
                &[("Glass Weather", Some(2003), None), ("Winter Kitchen", Some(1998), None)],
            );
            tiles(fixtures, &piano, &[("Low Tide Hours", Some(1992), Some("Mara Quill"))]);
            vec![section(albums, 2), section(piano, 1)]
        }
        State::Members => {
            let kind = BridgePersonSectionKind::MemberOf;
            let member = |name: &str, instrument: &str, pictured: bool| BridgePersonMember {
                person_id: name.into(),
                name: name.into(),
                picture: pictured.then(|| picture(name)),
                instruments: vec![instrument.into()],
            };
            answer(images, "Northlight String Quartet", ThemeSize::ROW_ARTWORK, scale);
            let rows = BridgePeopleListRows::PersonMembers {
                count: 2,
                discogs_pages: BridgeMembershipDiscogsPages {
                    person_page: Some(
                        "https://example.invalid/discogs".parse().expect("a valid address"),
                    ),
                    see_all: None,
                },
                rows: vec![
                    member("Northlight String Quartet", "Piano", true),
                    member("The Low Hours", "Voice and piano", false),
                ],
            };
            fixtures.set_section_list(PERSON, &kind, vec![Ok(rows)]);
            vec![section(kind, 2)]
        }
        State::SectionHeadingHeld => {
            let kind = BridgePersonSectionKind::Works;
            // Each work and the board's art its row shows.
            let titles = [
                ("Glass Weather", "Glass Weather"),
                ("Weather Song", "Glass Weather"),
                ("Winter Song", "Glass Weather"),
                ("Harbor Song", "Driftwood"),
                ("Lantern Song", "Dust"),
                ("Orchard Song", "Field Recordings"),
                ("River Song", "Glass Harbor"),
                ("Window Song", "Long Weekend"),
            ];
            let rows = titles
                .iter()
                .enumerate()
                .map(|(number, (title, art))| {
                    answer(images, art, ThemeSize::ROW_ARTWORK, scale);
                    let work = BridgePersonWork {
                        id: number as i64,
                        work: BridgeWorkSummary {
                            work_id: format!("work-{number}"),
                            title: (*title).into(),
                            composer_names: Some("Juno Vale".into()),
                            representative_cover: Some(picture(art)),
                        },
                        part: false,
                        page_work_id: format!("work-{number}"),
                    };
                    BridgeListedWork::Credited { work }
                })
                .collect();
            let rows = BridgeListedRows::Works { rows, shown: 8 };
            fixtures.set_section_list(PERSON, &kind, vec![Ok(rows)]);
            vec![section(kind, 8)]
        }
        State::OtherNames | State::DiscogsNotice | State::NoPicture | State::MenuOpen => Vec::new(),
    }
}

fn appearance(title: &str, year: Option<i32>, artist: Option<&str>) -> BridgeAlbumAppearance {
    let line = |name: &str| BridgeCreditLine {
        names: vec![BridgeCreditedName { name: name.into(), link: None, join: None }],
    };
    BridgeAlbumAppearance {
        album: BridgeAlbum {
            id: title.into(),
            title: title.into(),
            year,
            is_compilation: false,
            artist_line: line("Juno Vale"),
            primary_release_id: title.into(),
            cover: Some(picture(title)),
        },
        primary_release_unplayable: false,
        display_artist_line: artist.map(line),
    }
}
