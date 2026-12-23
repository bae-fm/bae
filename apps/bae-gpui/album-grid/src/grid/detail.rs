//! The open album's detail: the host's view of it, and the panel the grid puts
//! it in under the card's row.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeRadius};
use bae_gpui_bae_kit_services::ImageCore;
use gpui::{
    div, point, px, size, AnyElement, AnyView, App, AvailableSpace, Bounds, BoxShadow, Context,
    InteractiveElement, IntoElement, Pixels, Point, Styled, Window,
};

use super::{cards::Placed, GpuiAlbumGrid};
use crate::AlbumGridMetrics;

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
    /// The list position of the card the detail is under.
    position: usize,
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

    /// The panel and the view in it, in a row at `origin` that is `width`
    /// wide.
    pub(super) fn placed(
        self,
        origin: Point<Pixels>,
        width: Pixels,
        theme: GpuiTheme,
    ) -> [Placed; 3] {
        let bounds = Bounds::new(origin, size(width, px(self.height as f32)));
        let shadow = BoxShadow {
            color: theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(18.)),
            blur_radius: px(28.),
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
            .into_any_element();
        let border = div()
            .size_full()
            .rounded(ThemeRadius::PANEL)
            .border_1()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .into_any_element();
        [back, self.content, border].map(|element| Placed { bounds, element, under_pinned: true })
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
    /// Whether the rows' detail is not the open album's at `position`.
    pub(super) fn detail_moves(&self, position: Option<usize>) -> bool {
        let Some(position) = position else { return false };
        !self.shown.as_ref().is_some_and(|shown| {
            Some(&shown.detail.album_id) == self.album.as_ref() && shown.position == position
        })
    }

    /// Choose the detail the rows have, and render it. `position` is where
    /// core places the open album's card, none while it has not.
    ///
    /// The open album's detail shows once it has something to show and a card
    /// to be under. Until then the detail of the album open before stays,
    /// under the card it was under.
    pub(super) fn lay_detail(
        &mut self,
        position: Option<usize>,
        metrics: AlbumGridMetrics,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<MeasuredDetail> {
        if self.detail.as_ref().map(|detail| &detail.album_id) != self.album.as_ref() {
            self.detail = self.album.clone().map(|album_id| {
                let view = (self.build_detail)(&album_id, window, cx);
                DetailView { album_id, view }
            });
        }
        let width = metrics.row_width;
        let open = self.detail.clone().and_then(|detail| {
            // Rendering the view starts its reads, placed or not.
            let (content, height) = measure(&detail, width, window, cx);
            let kept = self
                .shown
                .as_ref()
                .filter(|shown| shown.detail.album_id == detail.album_id)
                .map(|shown| shown.position);
            let position = position.or(kept)?;
            (height > 0.).then_some((detail, position, content, height))
        });
        if let Some((detail, position, content, height)) = open {
            self.leave_detail_anchor(Some(&detail.album_id));
            self.shown = Some(ShownDetail { detail, position });
            return Some(MeasuredDetail { position, height, content });
        }
        // Nothing of the open album to show: its own detail leaves, and so
        // does any once no album is open.
        if self.shown.as_ref().is_some_and(|shown| {
            self.album.as_ref().is_none_or(|album| *album == shown.detail.album_id)
        }) {
            if self.album.is_none() {
                self.leave_detail_anchor(None);
            }
            self.shown = None;
        }
        let shown = self.shown.as_ref()?;
        let (detail, position) = (shown.detail.clone(), shown.position);
        let (content, height) = measure(&detail, width, window, cx);
        Some(MeasuredDetail { position, height, content })
    }

    /// An anchor on the shown detail stays with its card when the rows are
    /// about to lose that detail for the one of `album`.
    fn leave_detail_anchor(&mut self, album: Option<&String>) {
        let Some(shown) = &self.shown else { return };
        if Some(&shown.detail.album_id) == album {
            return;
        }
        let Some(frame) = &self.frame else { return };
        if let Some(anchor) = &mut self.anchor {
            anchor.leave_detail(&frame.rows, self.offset, &|position| frame.card_at(position));
        }
    }
}
