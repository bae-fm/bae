use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgePictureFit, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    line_width,
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
    view_work_counter::ViewWorkCounter,
    GpuiSpinner,
};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxImage};
use gpui::{
    div, ease_in_out, img, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext,
    Context, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, Pixels, Point, Render, Role, ScrollEvent, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, StyledImage, WeakEntity, Window,
};

use crate::{artwork::LoadWords, Artwork, ArtworkMask, PictureLoad};

mod element;

/// Each thumbnail's height; its width follows its picture's shape.
const THUMBNAIL: Pixels = px(56.);
/// The side of a failed thumbnail's retry control.
const RETRY: Pixels = px(32.);
/// How far the shown picture's ring reaches beyond its thumbnail.
const RING: Pixels = px(4.);
const GLIDE: Duration = Duration::from_millis(200);

type Select<Id> = Rc<dyn Fn(Id, &mut Window, &mut App)>;
type ClickBeside = Rc<dyn Fn(&mut Window, &mut App)>;

/// The pictures of a lightbox in a row, each source's under its name, with the shown picture at
/// the strip's middle.
pub struct GpuiThumbnailStrip<Item: LightboxImage, H> {
    groups: Vec<LightboxGroup<Item>>,
    current: Item::Id,
    images: ImageStore<H>,
    theme: GpuiTheme,
    on_select: Select<Item::Id>,
    on_click_beside: ClickBeside,
}

impl<Item: LightboxImage + 'static, H: ImageCore> GpuiThumbnailStrip<Item, H>
where
    Item::Id: 'static,
{
    /// `current` is the picture shown now, which one of `groups` lists. `on_click_beside`
    /// answers a click on the strip beside a thumbnail.
    pub fn new(
        groups: Vec<LightboxGroup<Item>>,
        current: Item::Id,
        images: ImageStore<H>,
        theme: GpuiTheme,
        on_select: impl Fn(Item::Id, &mut Window, &mut App) + 'static,
        on_click_beside: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            groups,
            current,
            images,
            theme,
            on_select: Rc::new(on_select),
            on_click_beside: Rc::new(on_click_beside),
        }
    }

    pub fn element(
        self,
        id: impl Into<ElementId>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let words = LoadWords::new(strings);
        let direction = TextDirection::translated(strings);
        let waiting = SharedString::from(text!(strings, Controls, "Loading"));
        let leaf = window.use_keyed_state(id.into(), cx, |_, _| Strip::<Item, H>::new());
        let view = leaf.update(cx, |leaf, cx| {
            leaf.bind(self, words, waiting, direction, window, cx);
            let strip = cx.weak_entity();
            leaf.view.get_or_insert_with(|| cx.new(|_| StripView { strip })).clone()
        });
        let height = element::height() + ThemeSpace::COMPACT * 2.;
        let style = StyleRefinement::default().w_full().h(height).flex_none();
        AnyView::from(view).cached(style).into_any_element()
    }
}

/// The view a caller draws, which GPUI reuses while the strip stays as it is. The strip makes a
/// new one when it is bound to something else, because GPUI finds a view's last drawing by the
/// view's id and drops a notice sent while the window draws, which is when a caller binds it.
struct StripView<Item: LightboxImage, H> {
    strip: WeakEntity<Strip<Item, H>>,
}

impl<Item: LightboxImage + 'static, H: ImageCore> Render for StripView<Item, H>
where
    Item::Id: 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.strip.upgrade().expect("a strip lasts while its view is drawn")
    }
}

struct Strip<Item: LightboxImage, H> {
    bound: Option<Bound<Item, H>>,
    /// One for each picture of the groups, in their order.
    thumbnails: Vec<Thumbnail<Item::Id, H>>,
    next_key: usize,
    position: Option<Position<Item::Id>>,
    /// None until the next draw of a strip bound to something new.
    view: Option<Entity<StripView<Item, H>>>,
}

/// What the caller last gave the strip, and what the strip measured of it.
struct Bound<Item: LightboxImage, H> {
    strip: GpuiThumbnailStrip<Item, H>,
    words: LoadWords,
    /// What the spinner of a source still waiting is named.
    waiting: SharedString,
    /// The row starts at the side the text starts at.
    direction: TextDirection,
    /// Each group's title as wide as it is written at `scale`, the window's.
    titles: Vec<Pixels>,
    scale: f32,
    row: Row,
}

impl<Item: LightboxImage, H: ImageCore> Bound<Item, H> {
    /// Whether the strip already draws what `strip` and its words would have it draw.
    fn draws(
        &self,
        strip: &GpuiThumbnailStrip<Item, H>,
        words: &LoadWords,
        waiting: &SharedString,
        direction: TextDirection,
    ) -> bool {
        self.strip.groups == strip.groups
            && self.strip.current == strip.current
            && self.strip.theme == strip.theme
            && self.strip.images.same_store(&strip.images)
            && self.words == *words
            && self.waiting == *waiting
            && self.direction == direction
    }
}

struct Thumbnail<Id, H> {
    id: Id,
    /// Names the thumbnail's elements for as long as the strip lists it.
    key: usize,
    load: PictureLoad<H>,
    focus: FocusHandle,
    /// The focus of the control that asks for a failed picture again.
    retry_focus: FocusHandle,
}

impl<Id, H: ImageCore> Thumbnail<Id, H> {
    fn new(
        id: Id,
        key: usize,
        load: PictureLoad<H>,
        focus: FocusHandle,
        retry_focus: FocusHandle,
    ) -> Self {
        Self { id, key, load, focus, retry_focus }
    }

    /// The thumbnail asking for its failed picture again.
    fn retried<T: 'static>(
        self,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Self {
        let Self { load, .. } = self;
        Self { load: load.retried(cx, receive), ..self }
    }

    fn focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window) || self.retry_focus.is_focused(window)
    }

    /// The thumbnail's width, which follows its picture's shape once the picture is here.
    fn width(&self) -> Pixels {
        match self.load.image() {
            Some(image) => THUMBNAIL * Artwork::shape(image),
            None => THUMBNAIL,
        }
    }
}

/// The widths of the row's parts.
#[derive(Clone, PartialEq)]
struct Widths {
    /// A group is as wide as its title or its pictures, whichever is wider.
    groups: Vec<Pixels>,
    thumbnails: Vec<Pixels>,
}

/// The row the strip scrolls along.
#[derive(Clone)]
struct Row {
    widths: Widths,
    /// The point of the row the shown picture's middle is at.
    current: Pixels,
}

impl Row {
    fn measure<Item: LightboxImage, H: ImageCore>(
        strip: &GpuiThumbnailStrip<Item, H>,
        titles: &[Pixels],
        thumbnails: &[Thumbnail<Item::Id, H>],
    ) -> Self {
        let mut listed = thumbnails.iter();
        let mut widths = Widths { groups: Vec::new(), thumbnails: Vec::new() };
        let mut start = px(0.);
        let mut current = None;
        for (group, title) in strip.groups.iter().zip(titles) {
            if !widths.groups.is_empty() {
                start += ThemeSpace::SECTION;
            }
            let mut pictures = px(0.);
            for (index, item) in group.items.iter().enumerate() {
                if index > 0 {
                    pictures += ThemeSpace::COMPACT;
                }
                let width = listed.next().expect("each listed picture has a thumbnail").width();
                if *item.id() == strip.current {
                    current = Some(start + pictures + width / 2.);
                }
                pictures += width;
                widths.thumbnails.push(width);
            }
            if group.waiting {
                if !group.items.is_empty() {
                    pictures += ThemeSpace::COMPACT;
                }
                pictures += THUMBNAIL;
            }
            let width = if *title > pictures { *title } else { pictures };
            widths.groups.push(width);
            start += width;
        }
        Self { widths, current: current.expect("the strip lists the shown picture") }
    }

    fn length(&self) -> Pixels {
        let gaps = self.widths.groups.len().saturating_sub(1) as f32;
        self.widths.groups.iter().fold(ThemeSpace::SECTION * gaps, |sum, width| sum + *width)
    }
}

/// Where the strip's row stands.
struct Position<Id> {
    current: Id,
    /// The row as the strip last drew it.
    row: Row,
    /// The window's width the strip was drawn in.
    window: Pixels,
    /// The point of the row that the strip's middle comes to rest on.
    middle: Pixels,
    /// When a glide to `middle` started, and from which point.
    glide: Option<(Instant, Pixels)>,
    /// The point at the strip's middle now.
    shown: Pixels,
}

impl<Item: LightboxImage + 'static, H: ImageCore> Strip<Item, H>
where
    Item::Id: 'static,
{
    fn new() -> Self {
        Self { bound: None, thumbnails: Vec::new(), next_key: 0, position: None, view: None }
    }

    fn bind(
        &mut self,
        strip: GpuiThumbnailStrip<Item, H>,
        words: LoadWords,
        waiting: SharedString,
        direction: TextDirection,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let drawn = |bound: &Bound<Item, H>| bound.draws(&strip, &words, &waiting, direction);
        if !self.bound.as_ref().is_some_and(drawn) {
            self.view = None;
        }
        // Twice the height, so that a wide picture is decoded sharp across its width.
        let side = THUMBNAIL * 2.;
        let scale = window.scale_factor();
        let mut held = std::mem::take(&mut self.thumbnails);
        for item in strip.groups.iter().flat_map(|group| &group.items) {
            let turn = if *item.id() == strip.current {
                BridgePictureTurn::Focused
            } else {
                BridgePictureTurn::Visible
            };
            let kept = held
                .iter()
                .position(|thumbnail| thumbnail.id == *item.id())
                .map(|index| held.swap_remove(index));
            let thumbnail = match kept {
                Some(mut thumbnail)
                    if thumbnail.load.asks_for(
                        &strip.images,
                        item.image(),
                        side,
                        BridgePictureFit::Contain,
                        scale,
                    ) =>
                {
                    thumbnail.load.set_turn(turn);
                    thumbnail
                }
                kept => {
                    let (key, focus, retry_focus, earlier) = match kept {
                        Some(Thumbnail { key, focus, retry_focus, load, .. }) => {
                            (key, focus, retry_focus, Some(load))
                        }
                        None => {
                            self.next_key += 1;
                            (self.next_key, cx.focus_handle(), cx.focus_handle(), None)
                        }
                    };
                    let id = item.id().clone();
                    let load = PictureLoad::ask_after(
                        earlier,
                        &strip.images,
                        item.image().clone(),
                        side,
                        BridgePictureFit::Contain,
                        scale,
                        turn,
                        cx,
                        move |leaf: &mut Self, answer, cx| leaf.answered(key, answer, cx),
                    );
                    Thumbnail::new(id, key, load, focus, retry_focus)
                }
            };
            self.thumbnails.push(thumbnail);
        }
        // A title is shaped when the sources or the window's scale change.
        let titles = match self.bound.take() {
            Some(bound)
                if bound.scale == scale
                    && bound
                        .strip
                        .groups
                        .iter()
                        .map(|group| &group.title)
                        .eq(strip.groups.iter().map(|group| &group.title)) =>
            {
                bound.titles
            }
            _ => strip
                .groups
                .iter()
                .map(|group| {
                    let title = group.title.clone().into();
                    let style = GpuiThemeTextStyle::DETAIL;
                    line_width(title, style.font(), style.size, window)
                })
                .collect(),
        };
        let row = Row::measure(&strip, &titles, &self.thumbnails);
        // A strip bound to something new has a new view, which draws it. A notice from here
        // would draw a strip that stays as it is on the next frame.
        self.bound = Some(Bound { strip, words, waiting, direction, titles, scale, row });
    }

    /// Read what the caller last gave `strip`, for a control of its view, which outlasts a
    /// bind that changes nothing it draws.
    fn asked<T>(
        strip: &WeakEntity<Self>,
        cx: &App,
        read: impl FnOnce(&GpuiThumbnailStrip<Item, H>) -> T,
    ) -> T {
        let strip = strip.upgrade().expect("a strip lasts while its view is drawn");
        let bound = strip.read(cx).bound.as_ref();
        read(&bound.expect("a strip binds before it draws").strip)
    }

    fn answered(&mut self, key: usize, answer: ImageResult, cx: &mut Context<Self>) {
        // Dropping a thumbnail drops its request, so an answer is for a listed one.
        let index = self.index_of_key(key);
        self.thumbnails[index].load.answer(answer);
        let bound = self.bound.as_mut().expect("a strip binds before it asks for a picture");
        bound.row = Row::measure(&bound.strip, &bound.titles, &self.thumbnails);
        cx.notify();
    }

    fn retry(&mut self, key: usize, window: &mut Window, cx: &mut Context<Self>) {
        let index = self.index_of_key(key);
        if self.thumbnails[index].load.failed() {
            // The retry control leaves with the failure, so its focus goes to the thumbnail.
            if self.thumbnails[index].retry_focus.is_focused(window) {
                self.thumbnails[index].focus.focus(window, cx);
            }
            let thumbnail = self.thumbnails.remove(index);
            let thumbnail = thumbnail
                .retried(cx, move |leaf: &mut Self, answer, cx| leaf.answered(key, answer, cx));
            self.thumbnails.insert(index, thumbnail);
            cx.notify();
        }
    }

    fn index_of_key(&self, key: usize) -> usize {
        self.thumbnails
            .iter()
            .position(|thumbnail| thumbnail.key == key)
            .expect("the thumbnail is listed")
    }

    fn scroll(&mut self, turn: Point<Pixels>, cx: &mut Context<Self>) {
        let bound = self.bound.as_ref().expect("a strip binds before it scrolls");
        // A wheel turned sideways moves the row the way it turns, and one that only turns up
        // and down moves toward the row's start or end.
        let delta = match bound.direction {
            _ if turn.x == px(0.) => turn.y,
            TextDirection::LeftToRight => turn.x,
            TextDirection::RightToLeft => -turn.x,
        };
        let position = self.position.as_mut().expect("a strip draws before it scrolls");
        let shown = (position.shown - delta).clamp(px(0.), bound.row.length());
        if shown != position.shown {
            position.shown = shown;
            position.middle = shown;
            position.glide = None;
            cx.notify();
        }
    }

    /// The point of the row to show at the strip's middle in this frame. A new shown picture
    /// glides there, and a row whose widths or order changed, or a resized window, puts it
    /// there at once.
    fn follow(&mut self, window: &mut Window, cx: &App) -> Pixels {
        let bound = self.bound.as_ref().expect("a strip binds before it draws");
        let (current, row) = (&bound.strip.current, &bound.row);
        let width = window.viewport_size().width;
        let now = cx.background_executor().now();
        let position = self.position.get_or_insert_with(|| Position {
            current: current.clone(),
            row: row.clone(),
            window: width,
            middle: row.current,
            glide: None,
            shown: row.current,
        });
        let moved = position.current == *current && position.row.current != row.current;
        if moved || position.row.widths != row.widths || position.window != width {
            position.middle = row.current;
            position.glide = None;
        } else if position.current != *current {
            position.middle = row.current;
            position.glide = Some((now, position.shown));
        }
        position.current = current.clone();
        position.row.clone_from(row);
        position.window = width;
        if cx.reduce_motion() {
            position.glide = None;
        }
        position.shown = match position.glide {
            Some((start, from)) => {
                let phase =
                    now.saturating_duration_since(start).as_secs_f32() / GLIDE.as_secs_f32();
                if phase < 1. {
                    window.request_animation_frame();
                    from + (position.middle - from) * ease_in_out(phase)
                } else {
                    position.glide = None;
                    position.middle
                }
            }
            None => position.middle,
        };
        position.shown
    }

    /// Each group's left edge in a strip `width` wide, its width and its elements.
    fn place(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<(Pixels, Pixels, AnyElement)> {
        // Places along the row count from the side the text starts at.
        let mut start = width / 2. - self.follow(window, cx);
        // GPUI draws each frame from new elements, so a frame of a glide builds what the strip
        // shows and the focused thumbnail. A row at rest builds every thumbnail, so that Tab
        // and a screen reader reach each one.
        let gliding = self.position.as_ref().expect("a followed row has a place").glide.is_some();
        let skips = |start: Pixels, wide: Pixels| {
            gliding && (start + wide + RING <= px(0.) || start - RING >= width)
        };
        let bound = self.bound.as_ref().expect("a strip binds before it draws");
        let theme = bound.strip.theme;
        let mut thumbnails = self.thumbnails.as_slice();
        let mut groups = Vec::new();
        for (index, (group, wide)) in
            bound.strip.groups.iter().zip(&bound.row.widths.groups).enumerate()
        {
            let (listed, rest) = thumbnails.split_at(group.items.len());
            thumbnails = rest;
            let group_start = start;
            start += *wide + ThemeSpace::SECTION;
            if skips(group_start, *wide) && !listed.iter().any(|one| one.focused(window)) {
                continue;
            }
            let title = SharedString::from(group.title.clone());
            let mut pictures = div().flex().gap(ThemeSpace::COMPACT);
            let mut at = group_start;
            for (item, thumbnail) in group.items.iter().zip(listed) {
                let width = thumbnail.width();
                pictures = pictures.child(if skips(at, width) && !thumbnail.focused(window) {
                    div().flex_none().w(width).h(THUMBNAIL).into_any_element()
                } else {
                    self.picture(item, thumbnail, bound, window, cx)
                });
                at += width + ThemeSpace::COMPACT;
            }
            if group.waiting {
                let spinner = GpuiSpinner::named_only(bound.waiting.clone(), theme.on_stage());
                pictures = pictures.child(
                    div().size(THUMBNAIL).flex().items_center().justify_center().child(spinner),
                );
            }
            let element = div()
                .id(("thumbnail-group", index))
                .role(Role::Group)
                .aria_label(title.clone())
                .w(*wide)
                .flex()
                .flex_col()
                // The title is as wide as its words, so one scrolled out of view is not read
                // as shown.
                .items_start()
                .gap(ThemeSpace::COMPACT)
                .child(
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .whitespace_nowrap()
                        .text_color(theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
                        .child(shown_text(title, cx)),
                )
                .child(pictures)
                .into_any_element();
            let left = bound.direction.left_edge(group_start, *wide, width);
            groups.push((left, *wide, element));
        }
        groups
    }

    fn picture(
        &self,
        item: &Item,
        thumbnail: &Thumbnail<Item::Id, H>,
        bound: &Bound<Item, H>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = bound.strip.theme;
        let key = thumbnail.key;
        let selected = *item.id() == bound.strip.current;
        let radius = ThemeRadius::ARTWORK;
        let style = Artwork {
            mask: ArtworkMask::Rounded(radius),
            pulses_while_loading: true,
            ..Artwork::square(THUMBNAIL, theme)
        };
        let face = match thumbnail.load.image() {
            Some(image) => img(image.clone())
                .size_full()
                .rounded(radius)
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            // The button is named for its picture, and the grey tile adds no name.
            None if thumbnail.load.loading() => style.loading(None, window, cx),
            None => style.face(None, None, cx),
        };
        let label = SharedString::from(item.label().to_owned());
        let control = Control::new(("thumbnail", key), label, &thumbnail.focus);
        let button = control
            .element(div().size_full().child(face), Role::Button, theme)
            .rounded(radius)
            .aria_selected(selected);
        let (leaf, id) = (cx.weak_entity(), item.id().clone());
        let button = control.action(button, OnReturn::PassOn, move |window, cx| {
            cx.stop_propagation();
            let on_select = Self::asked(&leaf, cx, |strip| strip.on_select.clone());
            on_select(id.clone(), window, cx);
        });
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        semantics.selected = Some(selected);
        let button = shot_button(button, semantics, &control.focus, cx).into_any_element();
        // A failed picture's retry control is smaller than the thumbnail, so that the rest of
        // the thumbnail still picks it.
        let retry = thumbnail.load.failed().then(|| {
            let control = Control::new(
                ("thumbnail-retry", key),
                bound.words.retry.clone(),
                &thumbnail.retry_focus,
            );
            let leaf = cx.weak_entity();
            let tile = Artwork { side: RETRY, ..style }.retry_tile(
                control,
                bound.words.retry_help.clone(),
                cx,
                move |window, cx| {
                    cx.stop_propagation();
                    leaf.update_unless_released(cx, |leaf, cx| leaf.retry(key, window, cx));
                },
            );
            div().absolute().inset_0().flex().items_center().justify_center().child(tile)
        });
        // The ring is beside the button, so that the button's box is the thumbnail's own.
        let ring = if selected { RING } else { px(1.) };
        div()
            .relative()
            .flex_none()
            .w(thumbnail.width())
            .h(THUMBNAIL)
            .child(button)
            .child(div().absolute().inset(-ring).rounded(radius + ring).map(|view| {
                if selected {
                    view.border_2().border_color(theme.accent())
                } else {
                    view.border_1().border_color(theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
                }
            }))
            .children(retry)
            .into_any_element()
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Render for Strip<Item, H>
where
    Item::Id: 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let leaf = cx.weak_entity();
        div()
            .id("thumbnail-strip")
            .w_full()
            .overflow_hidden()
            .py(ThemeSpace::COMPACT)
            .on_click(move |_, window, cx| {
                let on_click_beside = Self::asked(&leaf, cx, |strip| strip.on_click_beside.clone());
                on_click_beside(window, cx);
            })
            .on_scroll(cx.listener(|leaf, event: &ScrollEvent, window, cx| {
                leaf.scroll(event.delta.pixel_delta(window.line_height()), cx);
                cx.stop_propagation();
            }))
            .child(element::StripElement::new(cx.entity()))
    }
}
