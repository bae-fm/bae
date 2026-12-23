//! The open album's detail: the host's view of it, and the panel the grid puts
//! it in under the card's row.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeRadius};
use bae_gpui_bae_kit_services::{AlbumCard, ImageCore};
use gpui::{
    div, point, px, size, AnyElement, AnyView, App, AvailableSpace, Bounds, BoxShadow, Context,
    InteractiveElement, IntoElement, Pixels, Styled, Window,
};

use super::{cards::Placed, GpuiAlbumGrid};
use crate::{AlbumGridRows, AlbumOrder};

/// How far below the panel its shadow starts, and how far it blurs.
const SHADOW_OFFSET: f64 = 18.;
const SHADOW_BLUR: f64 = 28.;
/// How far the panel's shadow reaches below the panel.
pub(super) const SHADOW_REACH: f64 = SHADOW_OFFSET + SHADOW_BLUR;

/// Builds the view of the detail of the album with the given ID.
pub(super) type DetailBuilder = Rc<dyn Fn(&str, &mut Window, &mut App) -> AnyView>;

/// The view of one album's detail.
#[derive(Clone)]
pub(super) struct DetailView {
    album_id: String,
    view: AnyView,
}

/// The detail the rows have.
pub(super) struct ShownDetail {
    detail: DetailView,
    /// The card the detail is under, which core places.
    card: AlbumCard,
    /// Where the rows have that card.
    position: usize,
}

impl ShownDetail {
    pub(super) fn album_id(&self) -> &str {
        &self.detail.album_id
    }

    pub(super) fn card(&self) -> &AlbumCard {
        &self.card
    }

    pub(super) fn position(&self) -> usize {
        self.position
    }
}

/// The shown detail, rendered and measured for one draw.
pub(super) struct MeasuredDetail {
    position: usize,
    height: f64,
    content: AnyElement,
}

impl MeasuredDetail {
    /// The card's position and the height of the detail's row.
    pub(super) fn row(&self) -> (usize, f64) {
        (self.position, self.height)
    }

    /// The panel at `bounds` and the view in it, which was measured at
    /// `width` and is cut to the panel.
    pub(super) fn placed(
        self,
        bounds: Bounds<Pixels>,
        width: Pixels,
        theme: GpuiTheme,
    ) -> [Placed; 3] {
        let full = Bounds::new(bounds.origin, size(width, px(self.height as f32)));
        let shadow = BoxShadow {
            color: theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(SHADOW_OFFSET as f32)),
            blur_radius: px(SHADOW_BLUR as f32),
            spread_radius: px(0.),
            inset: false,
        };
        let back = div()
            .id("album-detail")
            .debug_selector(|| "album-detail".into())
            .size_full()
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .shadow(vec![shadow])
            // The panel covers the pinned strip, which takes no press under it.
            .cursor_default()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .into_any_element();
        let border = div()
            .size_full()
            .rounded(ThemeRadius::PANEL)
            .border_1()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .into_any_element();
        let content =
            Placed { bounds: full, element: self.content, under_pinned: false, clip: Some(bounds) };
        [
            Placed { bounds, element: back, under_pinned: false, clip: None },
            content,
            Placed { bounds, element: border, under_pinned: false, clip: None },
        ]
    }
}

/// Render the view at `width` and take the height it lays out at.
fn measure(view: &DetailView, width: f64, window: &mut Window, cx: &mut App) -> (AnyElement, f64) {
    let mut element = view.view.clone().into_any_element();
    let available = size(AvailableSpace::Definite(px(width as f32)), AvailableSpace::MinContent);
    let height = element.layout_as_root(available, window, cx).height;
    (element, f64::from(f32::from(height)))
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Render the detail that `rows`, in `order`, are to have, at their width.
    /// None when they are to have none.
    pub(super) fn lay_detail(
        &mut self,
        order: &AlbumOrder,
        rows: &AlbumGridRows,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<MeasuredDetail> {
        if self.detail.as_ref().map(|detail| &detail.album_id) != self.album.as_ref() {
            self.detail = self.album.clone().map(|album_id| {
                let view = (self.build_detail)(&album_id, window, cx);
                DetailView { album_id, view }
            });
        }
        let width = rows.metrics().row_width;
        // Rendering the open album's view starts its reads, placed or not.
        let open = self.detail.clone().map(|detail| {
            let measured = measure(&detail, width, window, cx);
            (detail, measured)
        });
        let shown = self.choose_detail(order, open.as_ref().map(|(_, (_, height))| *height), cx);
        self.shown = None;
        let shown = shown?;
        let (content, height) = match open {
            Some((detail, measured)) if detail.album_id == shown.detail.album_id => measured,
            _ => measure(&shown.detail, width, window, cx),
        };
        if height <= 0. {
            return None;
        }
        let position = shown.position;
        self.shown = Some(shown);
        Some(MeasuredDetail { position, height, content })
    }

    /// Say which album's detail the rows are to have, under which card and at
    /// which position. The open album's detail shows once it has something to
    /// show and the rows have its card where core places it. Until then the
    /// detail of the album open before stays, under its own card.
    fn choose_detail(
        &mut self,
        order: &AlbumOrder,
        open_height: Option<f64>,
        cx: &Context<Self>,
    ) -> Option<ShownDetail> {
        // Where the rows are to have the card under the drawn detail.
        let drawn =
            self.shown.as_ref().and_then(|shown| self.detail_position(order, &shown.card, cx));
        let (detail, card, height) = (self.detail.clone()?, self.open_card()?, open_height?);
        let request = Self::place_request(order, card.clone());
        // The grid can't say where the open album is.
        if matches!(self.places.read(cx).answer(&request), Some(Err(_))) {
            return None;
        }
        match self.detail_position(order, &card, cx) {
            Some(position) if height > 0. => Some(ShownDetail { detail, card, position }),
            _ => {
                let shown = self.shown.take()?;
                // The open album's own detail leaves once it has nothing to
                // show.
                if shown.detail.album_id == detail.album_id && height <= 0. {
                    return None;
                }
                Some(ShownDetail { position: drawn?, ..shown })
            }
        }
    }
}
