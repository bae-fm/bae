//! The open album's detail: the host's view of it, and the panel the grid puts
//! it in under the card's row.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiThemeColor, ThemeRadius},
    BridgeAlbumGridDetailPlace, BridgeAlbumGridRows, BridgeAlbumPlace,
};
use bae_gpui_bae_kit_services::{AlbumCard, ImageCore};
use bae_gpui_bae_kit_views::{css_shadow, focus, track_row_bounds::TrackRowBounds};
use gpui::{
    accesskit, div, px, size, AnyElement, AnyView, App, AvailableSpace, Bounds, Context, Div,
    DivFrameState, Element, ElementId, EntityId, FocusHandle, GlobalElementId, Hitbox,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Styled,
    Subscription, Window,
};

use super::{
    cards::{Layer, Placed},
    frame::loaded_card,
    GpuiAlbumGrid,
};
use crate::AlbumOrder;

/// How far below the panel its shadow starts, and how far it blurs.
const SHADOW_OFFSET: f64 = 18.;
const SHADOW_BLUR: f64 = 28.;
/// How far the panel's shadow reaches below the panel.
pub(super) const SHADOW_REACH: f64 = SHADOW_OFFSET + SHADOW_BLUR;

/// The fill and shadow of the panel a detail stands on, which draw under its view.
pub fn detail_back(theme: GpuiTheme) -> Div {
    let shadow = css_shadow(
        theme.color(GpuiThemeColor::SHADOW),
        px(SHADOW_OFFSET as f32),
        px(SHADOW_BLUR as f32),
        px(0.),
    );
    div().size_full().rounded(ThemeRadius::PANEL).bg(theme.surfaces().elevated).shadow(vec![shadow])
}

/// The hairline around a detail's panel, which draws over its view.
pub fn detail_border(theme: GpuiTheme) -> Div {
    div()
        .size_full()
        .rounded(ThemeRadius::PANEL)
        .border_1()
        .border_color(theme.color(GpuiThemeColor::HAIRLINE))
}

/// Builds the view of the detail of the album with the given ID for the grid with the given
/// entity ID, and the subscription that draws the grid again when the view changes.
pub(super) type DetailBuilder =
    Rc<dyn Fn(&str, TrackRowBounds, EntityId, &mut Window, &mut App) -> (AnyView, Subscription)>;

/// The view of one album's detail.
#[derive(Clone)]
pub(super) struct DetailView {
    album_id: String,
    view: AnyView,
    /// Draws the grid again when the view changes.
    _changes: Rc<Subscription>,
    /// Contains the focus while a control of the view has it.
    scope: FocusHandle,
    /// Where the view draws its tracks' rows.
    track_rows: TrackRowBounds,
}

impl DetailView {
    pub(super) fn track_rows(&self) -> &TrackRowBounds {
        &self.track_rows
    }
}

/// The detail the rows have, or one that closes where they had it.
#[derive(Clone)]
pub(super) struct ShownDetail {
    detail: DetailView,
    /// The card the detail is under, which core places.
    card: AlbumCard,
    /// Where the rows have that card.
    place: BridgeAlbumPlace,
}

impl ShownDetail {
    pub(super) fn album_id(&self) -> &str {
        &self.detail.album_id
    }

    pub(super) fn card(&self) -> &AlbumCard {
        &self.card
    }

    pub(super) fn position(&self) -> usize {
        self.place.position as usize
    }

    pub(super) fn section_id(&self) -> Option<&str> {
        self.place.section_id.as_deref()
    }

    pub(super) fn scope(&self) -> &FocusHandle {
        &self.detail.scope
    }

    pub(super) fn track_rows(&self) -> &TrackRowBounds {
        &self.detail.track_rows
    }
}

/// The album of the detail that `rows` have, which is the shown one's.
pub(super) fn detailed_album<'a>(
    rows: &BridgeAlbumGridRows,
    shown: Option<&'a ShownDetail>,
) -> Option<&'a str> {
    rows.detail().and(shown).map(ShownDetail::album_id)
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

    /// The panel at `bounds` and the view in it, both faded to `opacity`. The
    /// view was measured at `width` and is cut to the panel. A closing panel
    /// takes no press.
    pub(super) fn placed(
        mut self,
        bounds: Bounds<Pixels>,
        width: Pixels,
        opacity: f32,
        closing: bool,
        theme: GpuiTheme,
    ) -> Vec<Placed> {
        let full = Bounds::new(bounds.origin, size(width, px(self.height as f32)));
        let name = if closing { "album-detail-closing" } else { "album-detail" };
        let back = detail_back(theme)
            .id(name)
            .debug_selector(move || name.into())
            .opacity(opacity)
            // The panel covers the pinned strip, which takes no press under it.
            .cursor_default()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .into_any_element();
        let border = detail_border(theme).opacity(opacity).into_any_element();
        let view = self.content.downcast_mut::<DetailContent>().expect("`measure` built it");
        view.child.style().opacity = Some(opacity);
        let part = |element, bounds, clip| Placed {
            layer: Layer::Detail,
            bounds,
            element,
            under_pinned: false,
            clip,
        };
        let mut placed = vec![
            part(back, bounds, None),
            part(self.content, full, Some(bounds)),
            part(border, bounds, None),
        ];
        if closing {
            // Over the view, so that no control of it takes the pointer.
            let cover = div().size_full().block_mouse_except_scroll().into_any_element();
            placed.push(part(cover, bounds, None));
        }
        placed
    }
}

/// A detail's view as the grid draws it. A screen reader and the Tab key skip a
/// closing one.
struct DetailContent {
    id: ElementId,
    closing: bool,
    /// Takes its opacity once the panel is placed.
    child: Div,
    track_rows: TrackRowBounds,
}

impl Element for DetailContent {
    type RequestLayoutState = DivFrameState;
    type PrepaintState = Option<Hitbox>;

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
    ) -> (LayoutId, DivFrameState) {
        self.child.request_layout(None, None, window, cx)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut DivFrameState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Hitbox> {
        self.track_rows.draw_at(bounds.origin);
        self.child.prepaint(None, None, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut DivFrameState,
        hitbox: &mut Option<Hitbox>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(None, None, bounds, layout, hitbox, window, cx);
    }
}

/// Render the view of `shown` at `width` and take the height it lays out at.
pub(super) fn measure_shown(
    shown: &ShownDetail,
    width: f64,
    closing: bool,
    window: &mut Window,
    cx: &mut App,
) -> MeasuredDetail {
    let (content, height) = measure(&shown.detail, width, closing, window, cx);
    MeasuredDetail { position: shown.position(), height, content }
}

/// Render the view at `width` and take the height it lays out at.
fn measure(
    view: &DetailView,
    width: f64,
    closing: bool,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, f64) {
    let child = div()
        .track_focus(&view.scope)
        .w(px(width as f32))
        .flex()
        .flex_col()
        .child(view.view.clone());
    let child = if closing { focus::leaving(child) } else { child };
    let id = ElementId::Name(format!("album-detail-content-{}", view.album_id).into());
    let track_rows = view.track_rows.clone();
    let mut element = DetailContent { id, closing, child, track_rows }.into_any_element();
    let available = size(AvailableSpace::Definite(px(width as f32)), AvailableSpace::MinContent);
    let height = f64::from(f32::from(element.layout_as_root(available, window, cx).height));
    (element, height)
}

/// The view measured for the row an open detail takes, none for a view that
/// lays out at no height, which takes no row.
fn measure_row(
    view: &DetailView,
    width: f64,
    window: &mut Window,
    cx: &mut App,
) -> Option<(AnyElement, f64)> {
    Some(measure(view, width, false, window, cx)).filter(|(_, height)| *height > 0.)
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Render the detail that `rows`, in `order`, are to have, at their width.
    /// `details` says where newly drawn rows have the detail cards. None when
    /// the rows are to have no detail.
    pub(super) fn lay_detail(
        &mut self,
        order: &AlbumOrder,
        rows: &BridgeAlbumGridRows,
        details: &[(AlbumCard, BridgeAlbumGridDetailPlace)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<MeasuredDetail> {
        if self.detail.as_ref().map(|detail| &detail.album_id) != self.album.as_ref() {
            self.detail = self.album.clone().map(|album_id| {
                let track_rows = TrackRowBounds::default();
                let (view, changes) =
                    (self.build_detail)(&album_id, track_rows.clone(), cx.entity_id(), window, cx);
                let _changes = Rc::new(changes);
                DetailView { album_id, view, _changes, scope: cx.focus_handle(), track_rows }
            });
        }
        let width = rows.metrics().row_width;
        // Rendering the open album's view starts its reads, placed or not.
        let open = self.detail.clone().map(|detail| {
            let measured = measure_row(&detail, width, window, cx);
            (detail, measured)
        });
        let open_shows = open.as_ref().is_some_and(|(_, measured)| measured.is_some());
        let shown = self.choose_detail(order, details, open_shows, cx);
        self.shown = None;
        let shown = shown?;
        let (content, height) = match open {
            Some((detail, measured)) if detail.album_id == shown.detail.album_id => measured,
            _ => measure_row(&shown.detail, width, window, cx),
        }?;
        let position = shown.position();
        self.shown = Some(shown);
        Some(MeasuredDetail { position, height, content })
    }

    /// Say which album's detail the rows are to have, under which card and at
    /// which position. The open album's detail shows once it has something to
    /// show and the rows have its card. Until then the detail of the album open
    /// before stays, under its own card. While the grid keeps the rows drawn
    /// before, the drawn detail keeps its position and no other detail opens.
    fn choose_detail(
        &mut self,
        order: &AlbumOrder,
        details: &[(AlbumCard, BridgeAlbumGridDetailPlace)],
        open_shows: bool,
        cx: &Context<Self>,
    ) -> Option<ShownDetail> {
        let (detail, card) = (self.detail.clone()?, self.open_card()?);
        let request = Self::place_request(order, card.clone());
        // The grid can't say where the open album is.
        if matches!(self.places.read(cx).answer(&request), Some(Err(_))) {
            return None;
        }
        // Where the rows about to be drawn have a card.
        let position_of = |card: &AlbumCard| {
            details.iter().find_map(|(detail_card, place)| match place {
                BridgeAlbumGridDetailPlace::At(position) if detail_card == card => {
                    Some(*position as usize)
                }
                _ => None,
            })
        };
        // Where the rows have `card`, whose detail they have at `position`. The list's latest
        // window says in which artist's group a row it has is, and outside the window core's
        // place, which gave that position, says it.
        let place_at = |card: &AlbumCard, position: usize| {
            let section_id = match loaded_card(self.stores.list.read(cx), position) {
                Some((loaded, _)) => loaded.section_id,
                None => {
                    let request = Self::place_request(order, card.clone());
                    let Some(Ok(Some(place))) = self.places.read(cx).answer(&request) else {
                        unreachable!("only core's place gives a card a position outside the window")
                    };
                    place.section_id.clone()
                }
            };
            BridgeAlbumPlace { position: position as u64, section_id }
        };
        if !self.waiting && open_shows {
            if let Some(position) = position_of(&card) {
                let place = place_at(&card, position);
                return Some(ShownDetail { detail, card, place });
            }
        }
        if self.waiting {
            return self.shown.take();
        }
        let drawn = &self.shown.as_ref()?.card;
        let position = position_of(drawn)?;
        let place = place_at(drawn, position);
        let shown = self.shown.take()?;
        Some(ShownDetail { place, ..shown })
    }
}
