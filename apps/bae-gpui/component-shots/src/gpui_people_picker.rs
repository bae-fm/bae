use std::{io::Cursor, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSize, ThemeSpace},
    BridgeArtistCredit, BridgeArtistField, BridgeArtistSearchResult, BridgeCatalogArtistMatch,
    BridgeCatalogPeopleState, BridgeCatalogPerson, BridgeCatalogSays, BridgeCoverImageSource,
    BridgeCredited, BridgeError, BridgeErrorCategory, BridgeExistingPerson, BridgeImageRef,
    BridgeLibraryImageType, BridgeLookupCatalog, BridgePeopleList, BridgePeopleListCount,
    BridgePeopleListRows, BridgePeopleListView, BridgePeopleStanding, BridgePersonAssignment,
    BridgePersonStanding, BridgeStandingCredit, BridgeSuggestedPerson, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, PersonReads};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_components::GpuiPickList;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_release_editing::{GpuiPeoplePicker, PeoplePickerServices};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, hsla, px, AnyElement, AnyWindowHandle, App, AppContext, Global, HeadlessAppContext,
    IntoElement, ParentElement, Rgba, Styled, Window,
};
use image::{DynamicImage, ImageFormat, RgbaImage};

use crate::{
    gpui_presentations::stack,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

/// What the catalogs answer for the typed name.
#[derive(Clone, Copy)]
pub(super) enum Catalogs {
    Answering,
    Answered,
    OutOfReach,
    Failed,
}

/// One row of the preview: the field's credits, each with whether it adds a person, whether a
/// new credit suggests library people, and what is typed.
#[derive(Clone, Copy)]
struct Sample {
    credits: &'static [(&'static str, bool)],
    suggested: bool,
    typed: Option<Catalogs>,
}

const CREDIT: Sample = Sample { credits: &[("Mara Quill", false)], suggested: false, typed: None };

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.people-picker.credit", |w, cx| draw(CREDIT, w, cx)),
    component("gpui.component.people-picker.new-credit-with-suggestions", |w, cx| {
        draw(Sample { credits: &[("Juno Vale", true)], suggested: true, ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.a-typed-new-name", |w, cx| {
        draw(Sample { credits: &[("Mara Quill", false), ("Juno Vale", true)], ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.searching", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Answered), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-answering", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Answering), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-out-of-reach", |w, cx| {
        draw(Sample { typed: Some(Catalogs::OutOfReach), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-failed", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Failed), ..CREDIT }, w, cx)
    }),
];

/// What the board's search types.
const TYPED: &str = "Mara";

/// The reads a capture waits for.
#[derive(Clone)]
struct Staged {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Staged {}

/// Let both searches' pauses pass, answering each read and decoding each picture, then settle as
/// any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let staged = cx.update(|cx| cx.global::<Staged>().clone());
    let settling = cx.update(|cx| Settling::install(cx, staged.line.clone()));
    // The library's pause ends at 200 ms and the catalogs' at 500.
    for pause in [0, 200, 300] {
        cx.advance_clock(Duration::from_millis(pause));
        settling
            .wait_for_shot(cx, None, |_| staged.images.unanswered_images())
            .map_err(std::io::Error::other)?;
    }
    component_settle(cx, window)
}

pub(super) fn person(name: &str, id: &str) -> BridgeExistingPerson {
    BridgeExistingPerson {
        person_id: id.into(),
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    }
}

fn credit_of(name: &str) -> BridgeArtistCredit {
    BridgeArtistCredit {
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
        credited_as: None,
    }
}

/// A credit of `name`, which adds a person when `new`. A library person has the board's picture
/// of their name.
pub(super) fn standing_credit(
    name: &str,
    new: bool,
    suggested: Option<Vec<BridgeSuggestedPerson>>,
) -> BridgeStandingCredit {
    let (artist, standing) = if new {
        let artist = BridgePersonAssignment::Credit { credit: credit_of(name) };
        (artist, BridgePersonStanding::New { suggested })
    } else {
        let artist =
            BridgePersonAssignment::Picked { artist: person(name, name), credit_name: None };
        (artist, BridgePersonStanding::Library { image: Some(picture_of(name)) })
    };
    BridgeStandingCredit { credited: BridgeCredited { artist, join: None }, standing }
}

/// The field of `credits` as a read finds it.
pub(super) fn field(credits: Vec<BridgeStandingCredit>) -> BridgeArtistField {
    let new = credits
        .iter()
        .filter(|credit| matches!(credit.standing, BridgePersonStanding::New { .. }))
        .count() as u32;
    let standing = match new {
        0 => BridgePeopleStanding::Library,
        1 if credits.len() == 1 => BridgePeopleStanding::New,
        count => BridgePeopleStanding::SomeNew { count },
    };
    BridgeArtistField { standing, credits }
}

/// The library picture of the person `name`, which the board has under that name.
fn picture_of(name: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: name.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::PersonPicture,
    }
}

fn found(
    name: &str,
    matched: Option<&str>,
    says: Option<BridgeCatalogSays>,
) -> BridgeArtistSearchResult {
    BridgeArtistSearchResult {
        artist: person(name, name),
        image: Some(picture_of(name)),
        matched_other_name: matched.map(Into::into),
        says,
    }
}

fn musicbrainz(
    disambiguation: &str,
    country: &str,
    begin: &str,
    end: Option<&str>,
) -> BridgeCatalogSays {
    BridgeCatalogSays::MusicBrainz {
        disambiguation: Some(disambiguation.into()),
        kind: None,
        country: Some(country.into()),
        begin: Some(begin.into()),
        end: end.map(Into::into),
    }
}

fn cataloged(name: &str, says: BridgeCatalogSays) -> BridgeCatalogPerson {
    BridgeCatalogPerson {
        found: BridgeCatalogArtistMatch { record_id: name.into(), name: name.into(), says },
        credit: credit_of(name),
    }
}

/// The picture the board draws for a name with no picture file: a gradient from its top left
/// corner to its bottom right one, in the hue of the name.
fn gradient(name: &str) -> Vec<u8> {
    const SIDE: u32 = 120;
    let hue = name.encode_utf16().fold(0, |hue, unit| (hue * 31 + u32::from(unit)) % 360);
    let stop = |hue: u32, saturation, lightness| {
        Rgba::from(hsla((hue % 360) as f32 / 360., saturation, lightness, 1.))
    };
    let (from, to) = (stop(hue, 0.42, 0.52), stop(hue + 48, 0.46, 0.24));
    let picture = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let along = (x + y) as f32 / (2 * (SIDE - 1)) as f32;
        let mixed = |from: f32, to: f32| ((from + (to - from) * along) * 255.).round() as u8;
        image::Rgba([mixed(from.r, to.r), mixed(from.g, to.g), mixed(from.b, to.b), 255])
    });
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(picture)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG writes to memory");
    bytes
}

/// What the fake library and catalogs answer a search for [`TYPED`] with.
fn answers(fixtures: &mut FakePeopleFixtures, catalogs: Catalogs) {
    let key = format!("{:?}", BridgePeopleList::ArtistSearch { text: TYPED.into() });
    let rows = vec![
        found("Mara Quill", Some("Mara Quil"), None),
        found(
            "Mara Quill Quartet",
            None,
            Some(musicbrainz("jazz quartet", "NO", "2004", Some("2015"))),
        ),
    ];
    let total = rows.len() as u64;
    let view = vec![Ok(BridgePeopleListView {
        start: 0,
        rows: BridgePeopleListRows::ArtistSearch { rows },
    })];
    // The list reads its first page, then the rows on screen.
    for last in 0..total {
        fixtures.windows.set((key.clone(), 0, last), view.clone());
    }
    fixtures.counts.set(key, vec![Ok(BridgePeopleListCount { rows: total, items: total })]);

    let thumbnail = "https://example.invalid/mara-quinn".to_owned();
    fixtures.editor.picture_bytes.set(thumbnail.clone(), vec![Ok(gradient("Mara Quinn"))]);
    let answer = match catalogs {
        Catalogs::Answering => Ok(BridgeCatalogPeopleState::Searching),
        Catalogs::Answered => Ok(BridgeCatalogPeopleState::Answered {
            people: vec![
                cataloged("Mara Quell", musicbrainz("singer-songwriter", "CA", "1990", None)),
                cataloged("Mara Quinn", BridgeCatalogSays::Discogs { thumbnail: Some(thumbnail) }),
            ],
            unreachable: None,
        }),
        Catalogs::OutOfReach => Ok(BridgeCatalogPeopleState::Answered {
            people: Vec::new(),
            unreachable: Some(vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs]),
        }),
        Catalogs::Failed => {
            Err(BridgeError::diagnostic(BridgeErrorCategory::Database, "disk I/O error"))
        }
    };
    fixtures.editor.catalog_people.set(TYPED.into(), vec![answer]);
}

/// The services of a fake library whose search answers as `catalogs` says, with the board's
/// picture of each library person in `pictured`.
pub(super) fn services(
    catalogs: Option<Catalogs>,
    pictured: &[&str],
    window: &Window,
    cx: &mut App,
) -> PeoplePickerServices<FakePeople, FakeImages> {
    let look = BaeShotLook::COMPONENT;
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let pixels =
        ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), window.scale_factor());
    for name in pictured {
        let content =
            ImageContent::Picture(BridgeCoverImageSource::Library { image: picture_of(name) });
        images.answer_image(&content, pixels, Ok(Some(board_picture_bytes(name))));
    }
    let mut fixtures = FakePeopleFixtures::default();
    if let Some(catalogs) = catalogs {
        answers(&mut fixtures, catalogs);
    }
    let images = ImageStore::new(images, cx.background_executor().clone());
    cx.set_global(Staged { line: line.clone(), images: images.clone() });
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let alert = cx.new(AppErrorAlert::new);
    let unanswered = UnansweredCount::default();
    let pictures = PictureServices::new(
        people.clone(),
        images.clone(),
        cx.new(|cx| UiStore::new(alert, cx)),
        cx.new(|_| look.strings()),
        GpuiWindowTheme::fixed(look.theme(), cx),
        Arc::new(RecordingBugReporter::default()),
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        unanswered.clone(),
    );
    let artist_search = Rc::new(move |text| {
        people.clone().artist_search(text, Arc::new(RecordingBugReporter::default()))
    });
    PeoplePickerServices::new(pictures, images, unanswered, artist_search)
}

fn draw(sample: Sample, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let stack = stack(window, cx);
    let picker = window.use_keyed_state("people-picker", cx, |window, cx| {
        let suggestions = sample.suggested.then(|| {
            vec![
                BridgeSuggestedPerson {
                    artist: person("Juno Vale", "juno-vale"),
                    image: Some(picture_of("Juno Vale")),
                },
                BridgeSuggestedPerson {
                    artist: person("Juno Vale", "juno-vale-unpictured"),
                    image: None,
                },
            ]
        });
        let credits = sample
            .credits
            .iter()
            .map(|(name, new)| standing_credit(name, *new, suggestions.clone()))
            .collect();
        let pictured = ["Mara Quill", "Mara Quill Quartet", "Juno Vale"];
        let services = services(sample.typed, &pictured, window, cx);
        let picker = cx.new(|cx| {
            GpuiPeoplePicker::new(
                Some(field(credits)),
                services,
                stack,
                Rc::new(|_, _, _| ()),
                Rc::new(|_, _| ()),
                window,
                cx,
            )
        });
        let query = picker.read(cx).search_field().clone();
        query.update(cx, |editor, cx| {
            editor.freeze_caret();
            if sample.typed.is_some() {
                editor.set_text(TYPED.to_owned(), window, cx);
            }
        });
        picker
    });
    let popover = GpuiPopover {
        theme,
        width: GpuiPickList::WIDTH,
        flush: true,
        arrow: PopoverArrow::Middle,
        content: picker.read(cx).clone().into_any_element(),
    };
    // The preview's control is 22 high, and the dropdown hangs from the middle of its bottom.
    preview(
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(22.) + ThemeSpace::RELATED)
            .child(TextDirection::LeftToRight.row(div()).child(popover)),
    )
}
