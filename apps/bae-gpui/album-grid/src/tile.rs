use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
    ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{paint_element, Role, Semantics, ShotPaint},
    ButtonAction,
};
use bae_gpui_components::{Artwork, ArtworkShadow, GpuiIconButton, IconButtonLook};
use gpui::{
    canvas, div, fill, point, size, AnyElement, App, Bounds, ContentMask, IntoElement,
    ParentElement, Pixels, RenderImage, ShapedLine, SharedString, Styled, TextAlign, TextRun,
    TextStyle, TruncateFrom, Window,
};

#[derive(Clone)]
pub struct GpuiAlbumTile {
    pub title: SharedString,
    pub artist: Option<SharedString>,
    pub year: Option<SharedString>,
    pub cover: Option<Arc<RenderImage>>,
    pub open: bool,
    pub selected: bool,
    pub unplayable: bool,
}

/// Where a card's parts go.
#[derive(Clone, Copy)]
pub(crate) struct TileLayout {
    card: Bounds<Pixels>,
    cover: Bounds<Pixels>,
    pub title: Bounds<Pixels>,
    pub artist: Option<Bounds<Pixels>>,
    pub year: Bounds<Pixels>,
}

impl TileLayout {
    fn new(origin: gpui::Point<Pixels>, width: Pixels, artist: bool) -> Self {
        let inset = ThemeSpace::COMPACT;
        let side = (width - inset * 2.).max(Pixels::ZERO);
        let cover = Bounds::new(origin + point(inset, inset), size(side, side));
        let mut top = cover.bottom() + inset + ThemeSpace::LINE;
        let mut line = |style: GpuiThemeTextStyle| {
            let height = style.line_height.expect("the tile's text roles specify a line height");
            let frame = Bounds::new(point(cover.left(), top), size(side, height));
            top += height + ThemeSpace::LINE;
            frame
        };
        let title = line(GpuiThemeTextStyle::ROW_TITLE);
        let artist = artist.then(|| line(GpuiThemeTextStyle::DETAIL));
        let year = line(GpuiThemeTextStyle::DETAIL);
        let card = Bounds::new(origin, size(width, year.bottom() - origin.y + inset));
        Self { card, cover, title, artist, year }
    }

    fn snapped(self, window: &Window) -> Self {
        let snap = |bounds: Bounds<Pixels>| {
            Bounds::from_corners(
                window.pixel_snap_point(bounds.origin),
                window.pixel_snap_point(bounds.bottom_right()),
            )
        };
        Self {
            card: snap(self.card),
            cover: snap(self.cover),
            title: snap(self.title),
            artist: self.artist.map(snap),
            year: snap(self.year),
        }
    }
}

/// A card's words, shaped and cut to its width.
pub(crate) struct TileLines {
    title: Option<TileLine>,
    artist: Option<TileLine>,
    year: Option<TileLine>,
}

struct TileLine {
    shaped: ShapedLine,
    text_style: TextStyle,
    label: SharedString,
}

impl TileLine {
    fn new(
        label: &SharedString,
        typography: GpuiThemeTextStyle,
        color: gpui::Rgba,
        width: Pixels,
        translation: &str,
        window: &Window,
        cx: &App,
    ) -> Option<Self> {
        if label.is_empty() || width <= Pixels::ZERO {
            return None;
        }
        let text = if label.contains(['\r', '\n']) {
            label.replace(['\r', '\n'], " ").into()
        } else {
            label.clone()
        };
        let font = typography.font_for(translation);
        let text_style = TextStyle {
            font_family: font.family.clone(),
            font_weight: font.weight,
            font_fallbacks: font.fallbacks.clone(),
            font_size: typography.size.into(),
            line_height: typography.line_height.expect("the tile uses fixed line heights").into(),
            color: color.into(),
            ..TextStyle::default()
        };
        let runs = [TextRun {
            len: text.len(),
            font: font.clone(),
            color: color.into(),
            ..TextRun::default()
        }];
        let (text, runs) = cx.text_system().line_wrapper(font, typography.size).truncate_line(
            text,
            width,
            "…",
            &runs,
            TruncateFrom::End,
        );
        let shaped = window.text_system().shape_line(text, typography.size, &runs, None);
        Some(Self { shaped, text_style, label: label.clone() })
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let paint = |window: &mut Window, cx: &mut App| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.shaped
                    .paint(bounds.origin, bounds.size.height, TextAlign::Left, None, window, cx)
                    .expect("the album card line paints");
            });
        };
        if cx.has_global::<ShotPaint>() {
            let mut semantics = Semantics::new(Role::Text, "Text");
            semantics.label = Some(self.label.to_string());
            semantics.text = Some(self.text_style.clone());
            paint_element(semantics, bounds, window, cx, paint);
        } else {
            paint(window, cx);
        }
    }
}

impl GpuiAlbumTile {
    /// The cover's logical size at the card's width.
    pub fn cover_side(width: Pixels) -> Pixels {
        (width - ThemeSpace::COMPACT * 2.).max(Pixels::ZERO)
    }

    /// The card's options button, placed within the card's `width`. Shown, it
    /// is a round button over the cover's top trailing corner. It shows when
    /// `shown` is true and while it has keyboard focus. Concealed, it draws
    /// nothing and covers the cover, where the keyboard and a screen reader
    /// still reach it without a pointer.
    pub fn options_button(
        control: Control,
        shown: bool,
        width: Pixels,
        theme: GpuiTheme,
        action: impl Fn(&mut Window, &mut App) + 'static,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        if shown || control.focus.is_focused(window) {
            let margin = ThemeSpace::COMPACT * 2.;
            let button = GpuiIconButton {
                control,
                icon: "more_horiz.svg",
                icon_size: GpuiThemeIcon::MEDIUM,
                help: None,
                look: IconButtonLook::Overlay,
                theme,
            }
            .element(ButtonAction::Menu { expanded: false }, action, cx);
            return div().absolute().top(margin).right(margin).child(button).into_any_element();
        }
        let view = div().size(Self::cover_side(width)).opacity(0.);
        let view = control.element(view, gpui::Role::Button, theme);
        let mut semantics = Semantics::new(Role::Button, "Button");
        semantics.label = Some(control.label.to_string());
        let button = control.action(view, false, action).observed(semantics, cx);
        div()
            .absolute()
            .top(ThemeSpace::COMPACT)
            .left(ThemeSpace::COMPACT)
            .child(button)
            .into_any_element()
    }

    /// The height of a card `width` wide, with or without an artist line.
    pub(crate) fn height(width: Pixels, artist: bool) -> Pixels {
        Self::frames(width, artist).card.size.height
    }

    /// Where the parts of a card `width` wide go, from its own corner.
    pub(crate) fn frames(width: Pixels, artist: bool) -> TileLayout {
        TileLayout::new(point(Pixels::ZERO, Pixels::ZERO), width, artist)
    }

    /// Paint the card with words already shaped for its width.
    pub(crate) fn drawing(
        self: Rc<Self>,
        width: Pixels,
        theme: GpuiTheme,
        lines: Rc<TileLines>,
    ) -> impl IntoElement {
        let artist = self.artist.is_some();
        canvas(
            move |bounds, window, _| TileLayout::new(bounds.origin, width, artist).snapped(window),
            move |_, layout, window, cx| self.paint(layout, &lines, theme, window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Give the tile its own layout in a component preview.
    pub fn element(
        self,
        width: Pixels,
        theme: GpuiTheme,
        translation: SharedString,
        options: Option<AnyElement>,
    ) -> AnyElement {
        let artist = self.artist.is_some();
        let height = Self::height(width, artist);
        let tile = Rc::new(self);
        let prepare = tile.clone();
        let drawing = canvas(
            move |bounds, window, cx| {
                let layout = TileLayout::new(bounds.origin, width, artist).snapped(window);
                let lines = prepare.shape(layout.cover.size.width, theme, &translation, window, cx);
                (layout, lines)
            },
            move |_, (layout, lines), window, cx| tile.paint(layout, &lines, theme, window, cx),
        )
        .size_full();
        div()
            .relative()
            .w(width)
            .h(height)
            .flex_none()
            .child(drawing)
            .children(options)
            .into_any_element()
    }

    pub(crate) fn shape(
        &self,
        width: Pixels,
        theme: GpuiTheme,
        translation: &str,
        window: &Window,
        cx: &App,
    ) -> TileLines {
        let opacity = if self.unplayable { ThemeOpacity::DIMMED } else { 1. };
        let shape = |words, typography, color| {
            TileLine::new(
                words,
                typography,
                theme.color(color).opacity(opacity),
                width,
                translation,
                window,
                cx,
            )
        };
        TileLines {
            title: shape(&self.title, GpuiThemeTextStyle::ROW_TITLE, GpuiThemeColor::TEXT_PRIMARY),
            artist: self.artist.as_ref().and_then(|artist| {
                shape(artist, GpuiThemeTextStyle::DETAIL, GpuiThemeColor::TEXT_SECONDARY)
            }),
            year: self.year.as_ref().and_then(|year| {
                shape(year, GpuiThemeTextStyle::DETAIL, GpuiThemeColor::TEXT_TERTIARY)
            }),
        }
    }

    fn paint(
        &self,
        layout: TileLayout,
        lines: &TileLines,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.selected {
            window.paint_quad(
                fill(layout.card, theme.accent().opacity(ThemeOpacity::TINT))
                    .corner_radii(ThemeRadius::CARD),
            );
        }
        if !layout.cover.is_empty() {
            let art = Artwork {
                selected: self.open,
                dimmed: self.unplayable,
                shadow: Some(ArtworkShadow::Tile),
                ..Artwork::square(layout.cover.size.width, theme)
            };
            art.paint(layout.cover, self.cover.as_ref(), window).expect("the album cover paints");
        }
        if let Some(line) = &lines.title {
            line.paint(layout.title, window, cx);
        }
        if let Some((line, bounds)) = lines.artist.as_ref().zip(layout.artist) {
            line.paint(bounds, window, cx);
        }
        if let Some(line) = &lines.year {
            line.paint(layout.year, window, cx);
        }
    }
}
