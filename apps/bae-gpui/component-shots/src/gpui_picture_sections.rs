//! The pictures sheet, and the sample library it and its viewer are drawn over.

use std::{io::Cursor, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeCoverImageSource, BridgeFetchedSource, BridgeImageRef, BridgeLibraryImageType,
    BridgePersonPicture, BridgePersonPictures, BridgePersonSourcePictures, BridgePictureFit,
    BridgePictureSection, BridgePictureSectionState, BridgeSourcePicture, BugReporter, ErrorFields,
    PanicDetails,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_picture_gallery::{GpuiPictureSections, KeptPictures, PicturePick, PictureServices};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};
use image::{imageops, DynamicImage, ImageFormat, RgbaImage};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

pub(super) const PERSON: &str = "person";
/// The preview's sample person.
pub(super) const NAME: &str = "Juno Vale";
const SOURCES: [(BridgeFetchedSource, usize); 2] =
    [(BridgeFetchedSource::Commons, 3), (BridgeFetchedSource::Discogs, 4)];

/// What the sources have answered in one state of the preview.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Remote {
    Answered,
    Fetching,
    Offline,
}

/// One state of the preview's library.
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub kept: usize,
    /// The place (from 1) of the kept picture that is the main one.
    pub main: usize,
    pub remote: Remote,
    /// The source picture the library keeps a copy of.
    pub copied: Option<(usize, usize)>,
    /// The place (from 1) of the kept picture that bae copied from Discogs.
    pub discogs_copy: Option<usize>,
}

pub(super) const SAMPLE: Sample =
    Sample { kept: 2, main: 1, remote: Remote::Answered, copied: None, discogs_copy: None };

/// The page each Discogs data notice of the preview opens.
fn discogs_page(source: BridgeFetchedSource) -> Option<url::Url> {
    (source == BridgeFetchedSource::Discogs)
        .then(|| "https://example.invalid/discogs".parse().expect("a valid address"))
}

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.picture-sections.fetching", |w, cx| {
        draw(Sample { remote: Remote::Fetching, ..SAMPLE }, 1, false, w, cx)
    }),
    component("gpui.component.picture-sections.offline", |w, cx| {
        draw(Sample { remote: Remote::Offline, ..SAMPLE }, 1, false, w, cx)
    }),
    component("gpui.component.picture-sections.picture-added", |w, cx| {
        draw(Sample { kept: 3, ..SAMPLE }, 3, true, w, cx)
    }),
];

struct NoBugs;

impl BugReporter for NoBugs {
    fn report(&self, operation: &str, _: &str, _: &ErrorFields) {
        unreachable!("a shot reported a bug: {operation}");
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

/// The reads a capture waits for.
#[derive(Clone)]
struct Staged {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Staged {}

/// Have [`settle`] answer the reads `line` owes and wait for the pictures `images` decodes.
pub(super) fn stage(line: OwedAnswers, images: ImageStore<FakeImages>, cx: &mut App) {
    cx.set_global(Staged { line, images });
}

/// Answer each read of the gallery and decode its pictures, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let staged = cx.update(|cx| cx.global::<Staged>().clone());
    let settling = cx.update(|cx| Settling::install(cx, staged.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| staged.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

/// The library address of the source picture at `place` of section `section`, both from 1.
fn url(section: usize, place: usize) -> String {
    format!("https://example.invalid/{section}/{place}")
}

pub(super) fn source_pick((section, place): (usize, usize)) -> PicturePick {
    let source = SOURCES[section - 1].0;
    let discogs_page = discogs_page(source);
    PicturePick::Source { source, url: url(section, place), discogs_page }
}

pub(super) fn kept_pick(place: usize) -> PicturePick {
    PicturePick::Kept { picture_id: format!("kept-{place}") }
}

/// The services of a fake library in the state `sample`, whose answers the capture hands on.
pub(super) fn services(
    sample: Sample,
    window: &Window,
    cx: &mut App,
) -> PictureServices<FakePeople, FakeImages> {
    let look = BaeShotLook::COMPONENT;
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let mut fixtures = FakePeopleFixtures::default();
    let editor = &mut fixtures.editor;
    let pixels = |side| ImageStore::<FakeImages>::pixel_width(side, window.scale_factor());

    let mut kept = Vec::new();
    for place in 1..=sample.kept {
        let image = BridgeImageRef {
            id: format!("kept-{place}"),
            version: "1".into(),
            image_type: BridgeLibraryImageType::PersonPicture,
        };
        let content =
            ImageContent::Picture(BridgeCoverImageSource::Library { image: image.clone() });
        let bytes = portrait(0, place);
        // The sizes of the editor's tile, the sheet's tile and the viewer.
        for side in [72., 112., 300.] {
            images.answer_image(
                &content,
                pixels(side),
                BridgePictureFit::Cover,
                Ok(Some(bytes.clone())),
            );
        }
        let picture = BridgePersonPicture {
            picture_id: format!("kept-{place}"),
            image: Some(image),
            is_main: place == sample.main,
            origin_url: None,
            discogs_page: discogs_page(BridgeFetchedSource::Discogs)
                .filter(|_| sample.discogs_copy == Some(place)),
        };
        let answer = vec![Ok(Some(picture.clone()))];
        editor.picture.set((PERSON.into(), picture.picture_id.clone()), answer);
        kept.push(picture);
    }
    let count = kept.len() as u32;
    let kept = BridgePersonPictures { pictures: kept, count };
    editor.pictures.set(PERSON.into(), vec![Ok(kept)]);

    let mut sections = Vec::new();
    for (index, (source, count)) in SOURCES.into_iter().enumerate() {
        let section = index + 1;
        let mut pictures = Vec::new();
        for place in 1..=count {
            let url = url(section, place);
            let copied = sample.copied == Some((section, place));
            editor.picture_bytes.set(url.clone(), vec![Ok(portrait(section, place))]);
            editor.kept.set((PERSON.into(), url.clone()), vec![Ok(copied)]);
            pictures.push(BridgeSourcePicture { url, kept: copied });
        }
        let state = BridgePictureSectionState::Pictures {
            pictures,
            count: count as u32,
            discogs_page: discogs_page(source),
        };
        sections.push(BridgePictureSection { source, state });
    }
    let asked: Vec<_> = SOURCES.iter().map(|(source, _)| *source).collect();
    let answered = sample.remote == Remote::Answered;
    let sources = BridgePersonSourcePictures {
        sections: if answered { sections } else { Vec::new() },
        asking: (sample.remote == Remote::Fetching).then(|| asked.clone()),
        unreachable: (sample.remote == Remote::Offline).then_some(asked),
    };
    editor.source_pictures.set(PERSON.into(), vec![Ok(sources)]);

    let images = ImageStore::new(images, cx.background_executor().clone());
    stage(line.clone(), images.clone(), cx);
    let alert = cx.new(AppErrorAlert::new);
    PictureServices::new(
        Arc::new(FakePeople::new(line, Arc::new(fixtures))),
        images,
        cx.new(|cx| UiStore::new(alert, cx)),
        cx.new(|_| look.strings()),
        GpuiWindowTheme::fixed(look.theme(), cx),
        BugReports::new(Arc::new(NoBugs)),
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        UnansweredCount::default(),
    )
}

/// The component on the face of the sheet that shows it.
pub(super) fn on_sheet(component: impl IntoElement) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    preview(
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .h_full()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(component),
    )
}

/// The board portrait as the preview filters it for the picture at `place` (from 1) of section
/// `section`, which is 0 for the kept pictures.
fn portrait(section: usize, place: usize) -> Vec<u8> {
    const VARIANTS: [u8; 9] = [2, 2, 9, 4, 5, 6, 7, 3, 8];
    let variant = if section == 0 && place == 1 {
        None
    } else {
        Some(VARIANTS[(section * 3 + place - 1) % VARIANTS.len()])
    };
    let original = image::load_from_memory(&board_picture_bytes(NAME))
        .expect("the board picture decodes")
        .resize(600, 600, imageops::FilterType::Triangle)
        .into_rgba8();
    let picture = match variant {
        None => original,
        Some(variant) => filtered(original, variant),
    };
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(picture)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG writes to memory");
    bytes
}

/// The CSS filter the design system's picture variant `variant` draws with.
fn filtered(mut picture: RgbaImage, variant: u8) -> RgbaImage {
    if matches!(variant, 4 | 8) {
        imageops::flip_horizontal_in_place(&mut picture);
    }
    for pixel in picture.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;
        let mut color = [red, green, blue].map(|channel| f32::from(channel) / 255.);
        color = match variant {
            2 => contrast(grayscale(color, 1.), 1.1),
            3 => sepia(color, 0.35),
            4 => color.map(|channel| channel * 0.85),
            5 => contrast(grayscale(color, 1.).map(|channel| channel * 0.8), 1.3),
            6 => saturate(color, 1.4),
            7 => contrast(sepia(color, 0.7), 0.9),
            8 => grayscale(color, 0.6),
            _ => saturate(hue_rotate(color, -20.), 1.2).map(|channel| channel * 1.05),
        };
        let [red, green, blue] = color.map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8);
        pixel.0 = [red, green, blue, alpha];
    }
    picture
}

fn mixed(color: [f32; 3], rows: [[f32; 3]; 3]) -> [f32; 3] {
    rows.map(|row| (row[0] * color[0] + row[1] * color[1] + row[2] * color[2]).clamp(0., 1.))
}

fn saturate(color: [f32; 3], by: f32) -> [f32; 3] {
    let (red, green, blue) = (0.213 * (1. - by), 0.715 * (1. - by), 0.072 * (1. - by));
    mixed(color, [[red + by, green, blue], [red, green + by, blue], [red, green, blue + by]])
}

fn grayscale(color: [f32; 3], amount: f32) -> [f32; 3] {
    saturate(color, 1. - amount)
}

/// CSS's `sepia` is one matrix, part way from the identity to the full tone, so a bright colour
/// clips only after the blend.
fn sepia(color: [f32; 3], amount: f32) -> [f32; 3] {
    let full = [[0.393, 0.769, 0.189], [0.349, 0.686, 0.168], [0.272, 0.534, 0.131]];
    let rows = std::array::from_fn(|row| {
        std::array::from_fn(|channel| {
            let kept = if row == channel { 1. } else { 0. };
            kept + (full[row][channel] - kept) * amount
        })
    });
    mixed(color, rows)
}

fn contrast(color: [f32; 3], by: f32) -> [f32; 3] {
    color.map(|channel| ((channel - 0.5) * by + 0.5).clamp(0., 1.))
}

fn hue_rotate(color: [f32; 3], degrees: f32) -> [f32; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    mixed(
        color,
        [
            [
                0.213 + cos * 0.787 - sin * 0.213,
                0.715 - cos * 0.715 - sin * 0.715,
                0.072 - cos * 0.072 + sin * 0.928,
            ],
            [
                0.213 - cos * 0.213 + sin * 0.143,
                0.715 + cos * 0.285 + sin * 0.140,
                0.072 - cos * 0.072 - sin * 0.283,
            ],
            [
                0.213 - cos * 0.213 - sin * 0.787,
                0.715 - cos * 0.715 + sin * 0.715,
                0.072 + cos * 0.928 + sin * 0.072,
            ],
        ],
    )
}

/// The sheet with the kept picture at `picked` picked, and marked as the added one when
/// `added`.
fn draw(
    sample: Sample,
    picked: usize,
    added: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sheet: Entity<Entity<GpuiPictureSections<FakePeople, FakeImages>>> = window
        .use_keyed_state("picture-sections", cx, |window, cx| {
            let services = services(sample, window, cx);
            let kept = cx.new(|cx| KeptPictures::new(&services, PERSON, window, cx));
            cx.new(|cx| {
                let mut sheet = GpuiPictureSections::new(
                    services,
                    kept,
                    PERSON.into(),
                    NAME.into(),
                    Rc::new(|_, _, _| unreachable!("a shot presses nothing")),
                    Rc::new(|_, _, _| unreachable!("a shot presses nothing")),
                    |_, _| unreachable!("a shot presses nothing"),
                    window,
                    cx,
                );
                sheet.pick(kept_pick(picked), window, cx);
                if added {
                    sheet.show_added(format!("kept-{picked}"), cx);
                }
                sheet
            })
        });
    on_sheet(sheet.read(cx).clone())
}
