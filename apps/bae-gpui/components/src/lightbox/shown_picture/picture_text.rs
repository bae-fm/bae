//! The text of the shown picture: what the recognizer read of its fitted copy and, once zoomed,
//! of what is on screen, and the part of it that the person selected.

use std::{rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_services::artwork::{compose, PictureTextReader, ReadLine};
use gpui::{
    point, size, AppContext, Bounds, Context, DevicePixels, Pixels, Point, RenderImage, Size, Task,
};

use super::ShownPicture;

/// How long a zoomed picture stays still before what is on screen is read, as on the Mac.
const REST: Duration = Duration::from_millis(300);

/// A line of text, each character with its place as a part of the whole picture.
type Line = Vec<(char, Bounds<f32>)>;
type Lines = Rc<Vec<Line>>;

/// What is on screen of the shown picture.
pub(super) struct Screen {
    /// Where the whole picture stands, and the box that shows it.
    pub(super) drawn: Bounds<Pixels>,
    pub(super) visible: Bounds<Pixels>,
    /// The fitted copy and the tiles over it.
    pub(super) layers: Vec<super::Placed>,
    pub(super) density: f32,
    pub(super) zoomed: bool,
    /// Whether the library still owes tiles for what is on screen.
    pub(super) reading_tiles: bool,
}

/// What is read of a zoomed picture.
struct Zoomed {
    /// Where the picture and its box stood when the last movement left them.
    view: (Bounds<Pixels>, Bounds<Pixels>),
    /// The last reading of the screen, which stays until the next one replaces it.
    lines: Option<Lines>,
    read: ScreenRead,
}

enum ScreenRead {
    /// The picture moved a moment ago.
    Resting {
        _rest: Task<()>,
    },
    /// The picture stayed still, and waits for its tiles.
    Rested,
    Reading {
        _read: Task<()>,
    },
    Read,
}

/// A character by its line and its place in the line, which orders characters as they read.
type At = (usize, usize);

struct Selection {
    lines: Lines,
    anchor: At,
    /// None until the pointer drags from the anchor.
    end: Option<At>,
    /// Whether the button is still down, so that the end follows the pointer.
    dragging: bool,
}

pub(super) struct PictureText {
    reader: Arc<dyn PictureTextReader>,
    /// The fitted copy's read, which runs once.
    fitted_read: Option<Task<()>>,
    fitted: Option<Lines>,
    /// None while the picture is fitted.
    zoomed: Option<Zoomed>,
    selection: Option<Selection>,
}

impl PictureText {
    pub(super) fn new(reader: Arc<dyn PictureTextReader>) -> Self {
        Self { reader, fitted_read: None, fitted: None, zoomed: None, selection: None }
    }

    /// Read what `screen` shows once it is due: the fitted copy as soon as there is one, and a
    /// zoomed picture once it stayed still and its tiles are here.
    pub(super) fn show<H: ImageCore>(
        &mut self,
        screen: Screen,
        copy: &Arc<RenderImage>,
        report_bug: &Rc<dyn Fn(AppBug)>,
        cx: &mut Context<ShownPicture<H>>,
    ) {
        if self.fitted_read.is_none() {
            let pixels = copy.size(0);
            let layers = vec![(Bounds::new(Point::default(), pixels), copy.clone())];
            let whole = Bounds::new(point(0., 0.), size(1., 1.));
            let keep = |text: &mut Self, lines| text.fitted = Some(lines);
            self.fitted_read = Some(self.read(pixels, layers, whole, keep, report_bug, cx));
        }
        if !screen.zoomed {
            self.zoomed = None;
            return;
        }
        let view = (screen.drawn, screen.visible);
        match &self.zoomed {
            Some(zoomed) if zoomed.view == view => {
                if matches!(zoomed.read, ScreenRead::Rested) && !screen.reading_tiles {
                    let read = self.read_screen(screen, report_bug, cx);
                    self.zoomed.as_mut().expect("the picture is zoomed").read = read;
                }
            }
            _ => {
                let lines = self.zoomed.take().and_then(|zoomed| zoomed.lines);
                let rest = cx.spawn(async move |picture, cx| {
                    cx.background_executor().timer(REST).await;
                    picture.update_unless_released(cx, |picture, cx| {
                        picture.text.rested();
                        cx.notify();
                    });
                });
                self.zoomed =
                    Some(Zoomed { view, lines, read: ScreenRead::Resting { _rest: rest } });
            }
        }
    }

    fn rested(&mut self) {
        self.zoomed.as_mut().expect("leaving the zoom drops its rest").read = ScreenRead::Rested;
    }

    fn read_screen<H: ImageCore>(
        &self,
        screen: Screen,
        report_bug: &Rc<dyn Fn(AppBug)>,
        cx: &mut Context<ShownPicture<H>>,
    ) -> ScreenRead {
        let Screen { drawn, visible, layers, density, .. } = screen;
        let device = |bounds: Bounds<Pixels>| {
            let at = |point: Point<Pixels>| {
                let device = |at: Pixels| DevicePixels((f32::from(at) * density).round() as i32);
                gpui::point(device(point.x - visible.origin.x), device(point.y - visible.origin.y))
            };
            Bounds::from_corners(at(bounds.origin), at(bounds.bottom_right()))
        };
        let raster = device(visible).size;
        let layers = layers.into_iter().map(|(bounds, image)| (device(bounds), image)).collect();
        let of = Bounds::new(
            point(
                (visible.origin.x - drawn.origin.x) / drawn.size.width,
                (visible.origin.y - drawn.origin.y) / drawn.size.height,
            ),
            size(visible.size.width / drawn.size.width, visible.size.height / drawn.size.height),
        );
        let keep = |text: &mut Self, lines| {
            let zoomed = text.zoomed.as_mut().expect("leaving the zoom drops its read");
            zoomed.lines = Some(lines);
            zoomed.read = ScreenRead::Read;
        };
        ScreenRead::Reading { _read: self.read(raster, layers, of, keep, report_bug, cx) }
    }

    /// Read off the main thread the raster of `raster` pixels that `layers` compose, which shows
    /// the part `of` the picture, and keep its lines. Dropping the task drops the read.
    fn read<H: ImageCore>(
        &self,
        raster: Size<DevicePixels>,
        layers: Vec<(Bounds<DevicePixels>, Arc<RenderImage>)>,
        of: Bounds<f32>,
        keep: fn(&mut Self, Lines),
        report_bug: &Rc<dyn Fn(AppBug)>,
        cx: &mut Context<ShownPicture<H>>,
    ) -> Task<()> {
        let reader = self.reader.clone();
        let report_bug = report_bug.clone();
        let read =
            cx.background_spawn(async move { reader.read_picture_text(&compose(raster, &layers)) });
        cx.spawn(async move |picture, cx| {
            let lines = read.await;
            picture.update_unless_released(cx, |picture, cx| {
                let before = picture.text.lines().cloned().unwrap_or_default();
                match lines {
                    Ok(lines) => keep(&mut picture.text, placed(lines, raster, of)),
                    // What the read was of shows with no text to select, and a selection goes
                    // with the text.
                    Err(error) => {
                        report_bug(AppBug::of_error(
                            "The lightbox could not read its picture's text",
                            &error,
                        ));
                        keep(&mut picture.text, Lines::default());
                        if picture.text.lines().is_none_or(|lines| lines.is_empty()) {
                            picture.text.selection = None;
                        }
                    }
                }
                // A reading that leaves the same lines to select changes nothing drawn.
                if picture.text.lines().cloned().unwrap_or_default() != before {
                    cx.notify();
                }
            });
        })
    }

    pub(super) fn reader(&self) -> Arc<dyn PictureTextReader> {
        self.reader.clone()
    }

    /// Forget the selection.
    pub(super) fn clear(&mut self) {
        self.selection = None;
    }

    /// The lines there are to select.
    fn lines(&self) -> Option<&Lines> {
        let screen = self.zoomed.as_ref().and_then(|zoomed| zoomed.lines.as_ref());
        screen.or(self.fitted.as_ref())
    }

    /// Where each line of text stands, with the whole picture at `drawn`.
    pub(super) fn line_places(&self, drawn: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
        let lines = self.lines().into_iter().flat_map(|lines| lines.iter());
        lines.filter_map(|line| cover(line, drawn)).collect()
    }

    /// Forget the selection, and start another where `at` is on a line of text. Answers whether
    /// it is.
    pub(super) fn press(&mut self, drawn: Bounds<Pixels>, at: Point<Pixels>) -> bool {
        self.selection = None;
        let Some(lines) = self.lines() else { return false };
        let on = lines
            .iter()
            .position(|line| cover(line, drawn).is_some_and(|place| place.contains(&at)));
        let Some(line) = on else { return false };
        let anchor = nearest(lines, line..line + 1, drawn, at);
        let lines = lines.clone();
        self.selection = Some(Selection { lines, anchor, end: None, dragging: true });
        true
    }

    /// Extend the selection that the pointer drags to the character nearest `to`. Answers
    /// whether it drags one.
    pub(super) fn drag(&mut self, drawn: Bounds<Pixels>, to: Point<Pixels>) -> bool {
        let Some(selection) = self.selection.as_mut().filter(|selection| selection.dragging) else {
            return false;
        };
        selection.end = Some(nearest(&selection.lines, 0..selection.lines.len(), drawn, to));
        true
    }

    pub(super) fn release(&mut self) {
        if let Some(selection) = &mut self.selection {
            selection.dragging = false;
        }
    }

    /// The selected characters of each line that has some.
    fn selected_runs(&self) -> impl Iterator<Item = &[(char, Bounds<f32>)]> {
        let selected = self.selection.as_ref().and_then(|selection| {
            let end = selection.end?;
            Some((&selection.lines, selection.anchor.min(end), selection.anchor.max(end)))
        });
        selected.into_iter().flat_map(|(lines, first, last)| {
            (first.0..=last.0).map(move |line| {
                let from = if line == first.0 { first.1 } else { 0 };
                let to = if line == last.0 { last.1 + 1 } else { lines[line].len() };
                &lines[line][from..to]
            })
        })
    }

    pub(super) fn selected(&self) -> Option<String> {
        let lines: Vec<String> = self
            .selected_runs()
            .map(|run| run.iter().map(|(character, _)| *character).collect())
            .collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }

    /// Where the selection is marked, with the whole picture at `drawn`.
    pub(super) fn highlights(&self, drawn: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
        self.selected_runs().filter_map(|run| cover(run, drawn)).collect()
    }
}

/// Where the recognizer's lines in a raster of `raster` pixels, which shows the part `of` the
/// picture, stand in the whole picture. A line with no characters has no place.
fn placed(lines: Vec<ReadLine>, raster: Size<DevicePixels>, of: Bounds<f32>) -> Lines {
    let (width, height) = (raster.width.0 as f32, raster.height.0 as f32);
    let place = |bounds: Bounds<DevicePixels>| {
        let (x, y) = (bounds.origin.x.0 as f32 / width, bounds.origin.y.0 as f32 / height);
        let (wide, high) =
            (bounds.size.width.0 as f32 / width, bounds.size.height.0 as f32 / height);
        Bounds::new(
            point(of.origin.x + x * of.size.width, of.origin.y + y * of.size.height),
            size(wide * of.size.width, high * of.size.height),
        )
    };
    let lines = lines.into_iter().filter(|line| !line.is_empty());
    Rc::new(
        lines
            .map(|line| line.into_iter().map(|(c, bounds)| (c, place(bounds))).collect())
            .collect(),
    )
}

/// Where a character stands, with the whole picture at `drawn`.
fn on_screen(place: Bounds<f32>, drawn: Bounds<Pixels>) -> Bounds<Pixels> {
    Bounds::new(
        drawn.origin + point(drawn.size.width * place.origin.x, drawn.size.height * place.origin.y),
        size(drawn.size.width * place.size.width, drawn.size.height * place.size.height),
    )
}

/// The box over `characters`, or none of none.
fn cover(characters: &[(char, Bounds<f32>)], drawn: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let places = characters.iter().map(|(_, place)| on_screen(*place, drawn));
    places.reduce(|covered, place| covered.union(&place))
}

/// The character of `among`'s lines that is nearest `to`.
fn nearest(
    lines: &[Line],
    among: std::ops::Range<usize>,
    drawn: Bounds<Pixels>,
    to: Point<Pixels>,
) -> At {
    let away = |place: Bounds<Pixels>| {
        let corner = place.bottom_right();
        let x = f32::from((place.origin.x - to.x).max(to.x - corner.x)).max(0.);
        let y = f32::from((place.origin.y - to.y).max(to.y - corner.y)).max(0.);
        x * x + y * y
    };
    among
        .flat_map(|line| (0..lines[line].len()).map(move |character| (line, character)))
        .map(|at| (at, away(on_screen(lines[at.0][at.1].1, drawn))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a line of text has characters")
        .0
}
