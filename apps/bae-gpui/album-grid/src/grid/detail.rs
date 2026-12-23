//! The open album's detail: the host's view of it, and the panel the grid puts
//! it in under the card's row.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, ThemeRadius};
use bae_gpui_bae_kit_services::{AlbumCard, ImageCore};
use gpui::{
    accesskit, div, point, px, size, AnyElement, AnyView, App, AvailableSpace, Bounds, BoxShadow,
    Context, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Styled, Window,
};

use super::{cards::Placed, GpuiAlbumGrid};
use crate::{
    motion::{MotionKey, OPACITY},
    AlbumGridRows, AlbumOrder,
};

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
    /// Contains the focus while a control of the view has it.
    scope: FocusHandle,
}

/// The detail the rows have, or one that closes where they had it.
#[derive(Clone)]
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

    pub(super) fn scope(&self) -> &FocusHandle {
        &self.detail.scope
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

    /// The panel at `bounds`, faded to `opacity`, and the view in it, which
    /// was measured at `width` and is cut to the panel. A closing panel takes
    /// no press.
    pub(super) fn placed(
        self,
        bounds: Bounds<Pixels>,
        width: Pixels,
        opacity: f32,
        closing: bool,
        theme: GpuiTheme,
    ) -> Vec<Placed> {
        let full = Bounds::new(bounds.origin, size(width, px(self.height as f32)));
        let shadow = BoxShadow {
            color: theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(SHADOW_OFFSET as f32)),
            blur_radius: px(SHADOW_BLUR as f32),
            spread_radius: px(0.),
            inset: false,
        };
        let name = if closing { "album-detail-closing" } else { "album-detail" };
        let back = div()
            .id(name)
            .debug_selector(move || name.into())
            .size_full()
            .opacity(opacity)
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .shadow(vec![shadow])
            // The panel covers the pinned strip, which takes no press under it.
            .cursor_default()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .into_any_element();
        let border = div()
            .size_full()
            .opacity(opacity)
            .rounded(ThemeRadius::PANEL)
            .border_1()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .into_any_element();
        let content =
            Placed { bounds: full, element: self.content, under_pinned: false, clip: Some(bounds) };
        let mut placed = vec![
            Placed { bounds, element: back, under_pinned: false, clip: None },
            content,
            Placed { bounds, element: border, under_pinned: false, clip: None },
        ];
        if closing {
            // Over the view, so that no control of it takes the pointer.
            let cover = div().size_full().block_mouse_except_scroll().into_any_element();
            placed.push(Placed { bounds, element: cover, under_pinned: false, clip: None });
        }
        placed
    }
}

/// A detail's view as the grid draws it. A screen reader skips a closing one.
struct DetailContent {
    id: ElementId,
    closing: bool,
    child: AnyElement,
}

impl Element for DetailContent {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.closing.then_some(accesskit::Role::GenericContainer)
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        node.set_hidden();
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Render the view of `shown` at `width`, faded to `opacity`, and take the
/// height it lays out at.
pub(super) fn measure_shown(
    shown: &ShownDetail,
    width: f64,
    opacity: f32,
    closing: bool,
    window: &mut Window,
    cx: &mut App,
) -> MeasuredDetail {
    let (content, height) = measure(&shown.detail, width, opacity, closing, window, cx);
    MeasuredDetail { position: shown.position, height, content }
}

/// Render the view at `width`, faded to `opacity`, and take the height it lays
/// out at.
fn measure(
    view: &DetailView,
    width: f64,
    opacity: f32,
    closing: bool,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, f64) {
    let faded = div()
        .track_focus(&view.scope)
        .w(px(width as f32))
        .flex()
        .flex_col()
        .opacity(opacity)
        .child(view.view.clone())
        .into_any_element();
    let id = ElementId::Name(format!("album-detail-content-{}", view.album_id).into());
    let mut element = DetailContent { id, closing, child: faded }.into_any_element();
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
                DetailView { album_id, view, scope: cx.focus_handle() }
            });
        }
        let width = rows.metrics().row_width;
        // Rendering the open album's view starts its reads, placed or not.
        let open = self.detail.clone().map(|detail| {
            let opacity = self.detail_opacity(&detail.album_id, order, rows, cx);
            let measured = measure(&detail, width, opacity, false, window, cx);
            (detail, measured)
        });
        let shown = self.choose_detail(order, open.as_ref().map(|(_, (_, height))| *height), cx);
        self.shown = None;
        let shown = shown?;
        let (content, height) = match open {
            Some((detail, measured)) if detail.album_id == shown.detail.album_id => measured,
            _ => {
                let opacity = self.detail_opacity(shown.album_id(), order, rows, cx);
                measure(&shown.detail, width, opacity, false, window, cx)
            }
        };
        if height <= 0. {
            return None;
        }
        let position = shown.position;
        self.shown = Some(shown);
        Some(MeasuredDetail { position, height, content })
    }

    /// The opacity this draw shows the detail of `album_id` at, which the view
    /// takes as it is measured, before the motion places it in `rows`.
    fn detail_opacity(
        &self,
        album_id: &str,
        order: &AlbumOrder,
        rows: &AlbumGridRows,
        cx: &Context<Self>,
    ) -> f32 {
        let now = cx.background_executor().now();
        if let Some(faded) = self.motion.as_ref().and_then(|moving| moving.fade(album_id, now)) {
            return faded.clamp(0., 1.);
        }
        // Where the draw before had it.
        if let Some(posed) = self.posed.get(&MotionKey::Detail(album_id.to_owned())) {
            return posed.at[OPACITY].clamp(0., 1.);
        }
        // A detail that takes the slot of the one before it, in its row, is
        // as opaque as the slot. One that opens in a slot of its own fades in.
        let takes_the_slot = self.shown.as_ref().is_some_and(|shown| {
            let place = self.open_card().and_then(|card| self.detail_position(order, &card, cx));
            place.and_then(|place| rows.row_for_position(place))
                == rows.row_for_position(shown.position)
        });
        let nothing_drawn_before = self.posed.is_empty();
        if takes_the_slot || nothing_drawn_before || cx.reduce_motion() {
            1.
        } else {
            0.
        }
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
