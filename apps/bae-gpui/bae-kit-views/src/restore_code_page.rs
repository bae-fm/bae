//! The restore code on one page of paper, as Windows and Linux print it: the page's words and its
//! QR code as filled outlines, which each system's print path draws.

use std::{sync::Arc, time::SystemTime};

use bae_gpui_bae_kit::{
    fonts::{bundled_font_files, fallback_families, MONOSPACE_FAMILY, TEXT_FAMILY},
    strings::{DesktopTimeZone, Strings},
    text,
    text_direction::TextDirection,
};
use cosmic_text::{
    fontdb, Align, Attrs, Buffer, CacheKeyFlags, Command, Fallback, Family, FontSystem, Metrics,
    Shaping, SwashCache, Weight,
};
use unicode_script::Script;

use crate::qr_code::{encode, MODULE_SIDE, QUIET_ZONE};

const MARGIN_SIDE: f32 = 64.;
const MARGIN_TOP: f32 = 56.;
const CONTENT_WIDTH: f32 = RestoreCodePage::WIDTH - 2. * MARGIN_SIDE;
/// Between the page's parts.
const SPACING: f32 = 20.;
/// The smallest a QR module prints: a narrower one is finer than a phone camera resolves.
const SMALLEST_MODULE_SIDE: f32 = 1.;

/// A place on the page, in points from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PagePoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PageSegment {
    Move(PagePoint),
    Line(PagePoint),
    /// A cubic curve: its two control points and its end.
    Curve(PagePoint, PagePoint, PagePoint),
    Close,
}

/// Outlines filled with one gray under the nonzero winding rule.
pub struct PageShape {
    /// From 0 for black to 1 for white.
    pub gray: f32,
    pub segments: Vec<PageSegment>,
}

/// One part of the page's words and their outlines.
pub struct PageText {
    pub text: String,
    pub shape: PageShape,
}

/// The restore code's page, on white paper of [`WIDTH`](Self::WIDTH) by
/// [`HEIGHT`](Self::HEIGHT) points. It names neither the library nor an S3 key.
pub struct RestoreCodePage {
    /// The words from the top of the page down.
    pub texts: Vec<PageText>,
    /// The code's QR code, or why none is on the page, where the page says so.
    pub qr: Result<PageShape, String>,
}

impl RestoreCodePage {
    pub const WIDTH: f32 = 612.;
    pub const HEIGHT: f32 = 792.;

    /// Lays out the page for `code`, given in groups of four, in the person's language.
    pub fn new(
        code: &str,
        location: &str,
        printed: SystemTime,
        zone: &DesktopTimeZone,
        strings: &Strings,
    ) -> Self {
        let mut setter = Typesetter::new(strings);
        let heading = Style { family: TEXT_FAMILY, size: 22., line: 28., weight: 600, gray: 0.07 };
        let detail = Style { family: TEXT_FAMILY, size: 13., line: 18., weight: 400, gray: 0.27 };
        let typed =
            Style { family: MONOSPACE_FAMILY, size: 12., line: 18., weight: 400, gray: 0.07 };

        let title = setter
            .translated(text!(strings, RestoreCode, "bae restore code").into_owned(), heading);
        let location = setter.data(location.to_owned(), detail);
        let date = strings.long_date(printed, zone).map(|date| {
            setter.translated(text!(strings, RestoreCode, "Printed %@", date).into_owned(), detail)
        });
        let code_words = setter.data(code.to_owned(), typed);
        let advice = setter.translated(
            text!(
                strings,
                RestoreCode,
                "If you lose all your devices, open bae on a new one and choose Scan code to scan this, or Enter code to type the code. Anyone who has this page and access to your cloud can open your library: keep it somewhere private."
            )
            .into_owned(),
            detail,
        );

        let mut page = Column { texts: Vec::new(), top: MARGIN_TOP };
        page.add(title);
        page.top += SPACING;
        page.add(location);
        if let Some(date) = date {
            page.add(date);
        }
        page.top += SPACING;

        // The QR code takes the height that the words leave.
        let height = Self::HEIGHT
            - MARGIN_TOP
            - page.top
            - SPACING
            - code_words.height
            - SPACING
            - advice.height;
        let scanned: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        let qr = qr_shape(&scanned, page.top, height.min(CONTENT_WIDTH));
        match &qr {
            Ok((_, side)) => page.top += side,
            Err(_) => {
                let failure = setter.translated(
                    text!(strings, Core, "ui.qr_code.failed_print").into_owned(),
                    detail,
                );
                page.add(failure);
            }
        }
        page.top += SPACING;
        page.add(code_words);
        page.top += SPACING;
        page.add(advice);
        Self { texts: page.texts, qr: qr.map(|(shape, _)| shape) }
    }

    /// Every outline of the page.
    pub fn shapes(&self) -> impl Iterator<Item = &PageShape> {
        self.texts.iter().map(|text| &text.shape).chain(self.qr.as_ref().ok())
    }
}

/// The dark modules of the QR code that holds `payload`, centered between the side margins with
/// its top at `top`, and the side it takes with its quiet zone, at most `room`. The quiet zone
/// is the paper around the modules.
fn qr_shape(payload: &str, top: f32, room: f32) -> Result<(PageShape, f32), String> {
    let modules = encode(payload)
        .map_err(|error| format!("No QR symbol holds a {}-byte payload: {error}", payload.len()))?;
    let count = modules.side + 2 * QUIET_ZONE;
    let module = MODULE_SIDE.min(room / count as f32);
    if module < SMALLEST_MODULE_SIDE {
        return Err(format!("A QR code of {count} modules does not fit {room} points of a page"));
    }
    let side = module * count as f32;
    let left = MARGIN_SIDE + (CONTENT_WIDTH - side) / 2.;
    let edge = |start: f32, index: usize| start + (index + QUIET_ZONE) as f32 * module;
    let mut segments = Vec::new();
    for (index, _) in modules.dark.iter().enumerate().filter(|(_, dark)| **dark) {
        let (row, column) = (index / modules.side, index % modules.side);
        let (x0, x1) = (edge(left, column), edge(left, column + 1));
        let (y0, y1) = (edge(top, row), edge(top, row + 1));
        segments.extend([
            PageSegment::Move(PagePoint { x: x0, y: y0 }),
            PageSegment::Line(PagePoint { x: x1, y: y0 }),
            PageSegment::Line(PagePoint { x: x1, y: y1 }),
            PageSegment::Line(PagePoint { x: x0, y: y1 }),
            PageSegment::Close,
        ]);
    }
    Ok((PageShape { gray: 0., segments }, side))
}

#[derive(Clone, Copy)]
struct Style {
    family: &'static str,
    size: f32,
    line: f32,
    weight: u16,
    gray: f32,
}

/// Words shaped into lines, with their outlines measured from their own top left corner.
struct Set {
    text: PageText,
    height: f32,
}

/// The page's words from the top down.
struct Column {
    texts: Vec<PageText>,
    top: f32,
}

impl Column {
    fn add(&mut self, set: Set) {
        let mut text = set.text;
        let (left, top) = (MARGIN_SIDE, self.top);
        let shift = |point: &mut PagePoint| {
            point.x += left;
            point.y += top;
        };
        for segment in &mut text.shape.segments {
            match segment {
                PageSegment::Move(to) | PageSegment::Line(to) => shift(to),
                PageSegment::Curve(first, second, to) => {
                    shift(first);
                    shift(second);
                    shift(to);
                }
                PageSegment::Close => {}
            }
        }
        self.texts.push(text);
        self.top += set.height;
    }
}

/// The app's bundled faces, in the order the screens take them.
struct BundledFallback(Vec<&'static str>);

impl Fallback for BundledFallback {
    fn common_fallback(&self) -> &[&'static str] {
        &self.0
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        &[]
    }

    fn script_fallback(&self, _script: Script, _locale: &str) -> &[&'static str] {
        &[]
    }
}

/// Shapes words with the app's bundled fonts, so that both systems print the same page.
struct Typesetter {
    fonts: FontSystem,
    outlines: SwashCache,
    direction: TextDirection,
}

impl Typesetter {
    fn new(strings: &Strings) -> Self {
        let translation = strings.locales().translation();
        let mut faces = fontdb::Database::new();
        for file in bundled_font_files() {
            faces.load_font_source(fontdb::Source::Binary(Arc::new(file)));
        }
        let fallback = BundledFallback(fallback_families(translation).collect());
        Self {
            fonts: FontSystem::new_with_locale_and_db_and_fallback(
                translation.to_owned(),
                faces,
                fallback,
            ),
            outlines: SwashCache::new(),
            direction: TextDirection::translated(strings),
        }
    }

    /// Words of the person's language, whose lines read in its direction even when they begin
    /// with a word of another, such as bae.
    fn translated(&mut self, text: String, style: Style) -> Set {
        let shaped = match self.direction {
            TextDirection::LeftToRight => text.clone(),
            TextDirection::RightToLeft => format!("\u{200F}{text}"),
        };
        self.set(text, &shaped, style)
    }

    /// Words that no translation wrote, such as the code.
    fn data(&mut self, text: String, style: Style) -> Set {
        let shaped = text.clone();
        self.set(text, &shaped, style)
    }

    /// `shaped` wrapped to the page's width and set against the side the language starts at.
    fn set(&mut self, text: String, shaped: &str, style: Style) -> Set {
        let align = match self.direction {
            TextDirection::LeftToRight => Align::Left,
            TextDirection::RightToLeft => Align::Right,
        };
        let attrs = Attrs::new()
            .family(Family::Name(style.family))
            .weight(Weight(style.weight))
            // Hinting moves outlines to the pixels of a screen, and the page has none.
            .cache_key_flags(CacheKeyFlags::DISABLE_HINTING);
        let mut buffer = Buffer::new_empty(Metrics::new(style.size, style.line));
        buffer.set_size(Some(CONTENT_WIDTH), None);
        buffer.set_text(shaped, &attrs, Shaping::Advanced, Some(align));
        buffer.shape_until_scroll(&mut self.fonts, false);

        let mut segments = Vec::new();
        let mut height = 0.;
        for line in buffer.layout_runs() {
            height += line.line_height;
            for glyph in line.glyphs {
                let key = glyph.physical((0., 0.), 1.).cache_key;
                // A space has no outline.
                let Some(commands) = self.outlines.get_outline_commands(&mut self.fonts, key)
                else {
                    continue;
                };
                let origin = PagePoint {
                    x: glyph.x + glyph.x_offset * glyph.font_size,
                    y: line.line_y + glyph.y - glyph.y_offset * glyph.font_size,
                };
                outline(origin, commands, &mut segments);
            }
        }
        Set { text: PageText { text, shape: PageShape { gray: style.gray, segments } }, height }
    }
}

/// Appends a glyph's outline, whose points are measured up from its `origin`, with each
/// quadratic curve as the cubic curve of the same shape, which PDF and GDI both draw.
fn outline(origin: PagePoint, commands: &[Command], segments: &mut Vec<PageSegment>) {
    let place = |x: f32, y: f32| PagePoint { x: origin.x + x, y: origin.y - y };
    let toward = |from: PagePoint, control: PagePoint| PagePoint {
        x: from.x + (control.x - from.x) * 2. / 3.,
        y: from.y + (control.y - from.y) * 2. / 3.,
    };
    // Where the pen is, which a quadratic curve starts from.
    let mut pen = origin;
    for command in commands {
        let segment = match *command {
            Command::MoveTo(to) => {
                pen = place(to.x, to.y);
                PageSegment::Move(pen)
            }
            Command::LineTo(to) => {
                pen = place(to.x, to.y);
                PageSegment::Line(pen)
            }
            Command::QuadTo(control, to) => {
                let (control, to) = (place(control.x, control.y), place(to.x, to.y));
                let segment = PageSegment::Curve(toward(pen, control), toward(to, control), to);
                pen = to;
                segment
            }
            Command::CurveTo(first, second, to) => {
                pen = place(to.x, to.y);
                PageSegment::Curve(place(first.x, first.y), place(second.x, second.y), pen)
            }
            Command::Close => PageSegment::Close,
        };
        segments.push(segment);
    }
}
