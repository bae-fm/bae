use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    view_work_counter::ViewWorkCounter,
    GpuiSpinner,
};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxImage};
use gpui::{
    div, ease_in_out, img, prelude::FluentBuilder, px, relative, AnyElement, App, Context,
    ElementId, FocusHandle, InteractiveElement, IntoElement, ObjectFit, ParentElement, Pixels,
    Render, Role, ScrollEvent, SharedString, StatefulInteractiveElement, Styled, StyledImage,
    TextRun, Window,
};

use crate::{Artwork, ArtworkMask, PictureLoad};

/// Each thumbnail's height; its width follows its picture's shape.
const THUMBNAIL: Pixels = px(56.);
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
        let words = Words {
            fetching: text!(strings, Localizable, "Fetching pictures…").into(),
            retry: text!(strings, Localizable, "Try loading the image again").into(),
            retry_help: text!(
                strings,
                Localizable,
                "Could not load the image. Click to try again."
            )
            .into(),
        };
        let leaf = window.use_keyed_state(id.into(), cx, |_, _| Strip::<Item, H>::new());
        leaf.update(cx, |leaf, cx| leaf.bind(self, words, window.scale_factor(), cx));
        leaf.into_any_element()
    }
}

struct Words {
    fetching: SharedString,
    retry: SharedString,
    retry_help: SharedString,
}

struct Strip<Item: LightboxImage, H> {
    /// What the caller last gave, with the words the strip says.
    strip: Option<(GpuiThumbnailStrip<Item, H>, Words)>,
    thumbnails: Vec<Thumbnail<Item::Id, H>>,
    next_key: usize,
    position: Option<Position<Item::Id>>,
}

struct Thumbnail<Id, H> {
    id: Id,
    /// Names the thumbnail's elements for as long as the strip lists it.
    key: usize,
    load: PictureLoad<H>,
    focus: FocusHandle,
}

impl<Id, H: ImageCore> Thumbnail<Id, H> {
    fn new(id: Id, key: usize, load: PictureLoad<H>, focus: FocusHandle) -> Self {
        Self { id, key, load, focus }
    }

    /// The thumbnail asking for its failed picture again.
    fn retried<T: 'static>(
        self,
        cx: &Context<T>,
        receive: impl FnOnce(&mut T, ImageResult, &mut Context<T>) + 'static,
    ) -> Self {
        let Self { id, key, load, focus } = self;
        Self { id, key, load: load.retried(cx, receive), focus }
    }
}

/// Where the strip's row stands.
struct Position<Id> {
    current: Id,
    /// The widths the row was laid out with.
    widths: Vec<Pixels>,
    /// The window's width the strip was laid out in.
    window: Pixels,
    /// The point of the row that the strip's middle comes to rest on.
    middle: Pixels,
    /// When a glide to `middle` started, and from which point.
    glide: Option<(Instant, Pixels)>,
    /// The point at the strip's middle in the last frame.
    shown: Pixels,
}

/// The widths of the row's parts, and the point of the row the shown picture's middle is at.
struct Layout {
    groups: Vec<Pixels>,
    widths: Vec<Pixels>,
    current: Pixels,
}

impl<Item: LightboxImage + 'static, H: ImageCore> Strip<Item, H>
where
    Item::Id: 'static,
{
    fn new() -> Self {
        Self { strip: None, thumbnails: Vec::new(), next_key: 0, position: None }
    }

    fn bind(
        &mut self,
        strip: GpuiThumbnailStrip<Item, H>,
        words: Words,
        scale: f32,
        cx: &mut Context<Self>,
    ) {
        // Twice the height, so that a wide picture is decoded sharp across its width.
        let side = THUMBNAIL * 2.;
        let mut held = std::mem::take(&mut self.thumbnails);
        for item in strip.groups.iter().flat_map(|group| &group.items) {
            let turn =
                if *item.id() == strip.current { ImageTurn::Focused } else { ImageTurn::Visible };
            let kept = held
                .iter()
                .position(|thumbnail| thumbnail.id == *item.id())
                .map(|index| held.swap_remove(index));
            let thumbnail = match kept {
                Some(mut thumbnail)
                    if thumbnail.load.asks_for(&strip.images, item.image(), side, scale) =>
                {
                    thumbnail.load.set_turn(turn);
                    thumbnail
                }
                kept => {
                    let (key, focus) = match kept {
                        Some(thumbnail) => (thumbnail.key, thumbnail.focus),
                        None => {
                            self.next_key += 1;
                            (self.next_key, cx.focus_handle())
                        }
                    };
                    let id = item.id().clone();
                    let load = PictureLoad::ask(
                        &strip.images,
                        item.image().clone(),
                        side,
                        scale,
                        turn,
                        cx,
                        move |leaf: &mut Self, answer, cx| leaf.answered(key, answer, cx),
                    );
                    Thumbnail::new(id, key, load, focus)
                }
            };
            self.thumbnails.push(thumbnail);
        }
        self.strip = Some((strip, words));
        cx.notify();
    }

    fn answered(&mut self, key: usize, answer: ImageResult, cx: &mut Context<Self>) {
        // Dropping a thumbnail drops its request, so an answer is for a listed one.
        let index = self.index_of_key(key);
        self.thumbnails[index].load.answer(answer);
        cx.notify();
    }

    fn retry(&mut self, key: usize, cx: &mut Context<Self>) {
        let index = self.index_of_key(key);
        if self.thumbnails[index].load.failed() {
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

    fn index_of(&self, id: &Item::Id) -> usize {
        self.thumbnails
            .iter()
            .position(|thumbnail| thumbnail.id == *id)
            .expect("each listed picture has a thumbnail")
    }

    fn scroll(&mut self, delta: Pixels, cx: &mut Context<Self>) {
        let position = self.position.as_mut().expect("a strip renders before it scrolls");
        let end = position.widths.iter().copied().fold(px(0.), |sum, width| sum + width);
        let middle = (position.shown - delta).clamp(px(0.), end);
        if middle != position.shown {
            position.middle = middle;
            position.glide = None;
            cx.notify();
        }
    }

    /// The point of the row to show at the strip's middle in this frame. A new shown picture
    /// glides there, and a row whose widths changed, or a resized window, puts it there at
    /// once.
    fn follow(&mut self, layout: &Layout, window: &mut Window, cx: &App) -> Pixels {
        let current = &self.strip.as_ref().expect("a strip binds before it renders").0.current;
        let now = cx.background_executor().now();
        let position = self.position.get_or_insert_with(|| Position {
            current: current.clone(),
            widths: layout.widths.clone(),
            window: window.viewport_size().width,
            middle: layout.current,
            glide: None,
            shown: layout.current,
        });
        if position.widths != layout.widths || position.window != window.viewport_size().width {
            position.widths = layout.widths.clone();
            position.window = window.viewport_size().width;
            position.current = current.clone();
            position.middle = layout.current;
            position.glide = None;
        } else if position.current != *current {
            position.current = current.clone();
            position.middle = layout.current;
            position.glide = Some((now, position.shown));
        }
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

    /// Lay the row out: a group is as wide as its name or its pictures, whichever is wider.
    fn layout(&self, window: &Window) -> Layout {
        let (strip, _) = self.strip.as_ref().expect("a strip binds before it renders");
        let style = GpuiThemeTextStyle::DETAIL;
        let mut groups = Vec::new();
        let mut widths = Vec::new();
        let mut start = px(0.);
        let mut current = None;
        for (index, group) in strip.groups.iter().enumerate() {
            if index > 0 {
                widths.push(ThemeSpace::SECTION);
                start += ThemeSpace::SECTION;
            }
            let run = TextRun { len: group.title.len(), font: style.font(), ..TextRun::default() };
            let title = window
                .text_system()
                .shape_line(group.title.clone().into(), style.size, &[run], None)
                .width()
                .ceil();
            let mut row = px(0.);
            for (index, item) in group.items.iter().enumerate() {
                if index > 0 {
                    row += ThemeSpace::COMPACT;
                }
                let width = self.width(self.index_of(item.id()));
                if *item.id() == strip.current {
                    current = Some(start + row + width / 2.);
                }
                row += width;
            }
            if group.waiting {
                if !group.items.is_empty() {
                    row += ThemeSpace::COMPACT;
                }
                row += THUMBNAIL;
            }
            let width = if title > row { title } else { row };
            groups.push(width);
            widths.push(width);
            start += width;
        }
        Layout { groups, widths, current: current.expect("the strip lists the shown picture") }
    }

    /// A thumbnail's width, which follows its picture's shape once the picture is here.
    fn width(&self, index: usize) -> Pixels {
        match self.thumbnails[index].load.image() {
            Some(image) => {
                let size = image.size(0);
                THUMBNAIL * (size.width.0 as f32 / size.height.0 as f32)
            }
            None => THUMBNAIL,
        }
    }

    fn picture(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let (strip, words) = self.strip.as_ref().expect("a strip binds before it renders");
        let theme = strip.theme;
        let index = self.index_of(item.id());
        let thumbnail = &self.thumbnails[index];
        let key = thumbnail.key;
        let width = self.width(index);
        let selected = *item.id() == strip.current;
        let radius = ThemeRadius::ARTWORK;
        let style = Artwork {
            mask: ArtworkMask::Rounded(radius),
            pulses_while_loading: true,
            ..Artwork::square(THUMBNAIL, theme)
        };
        let frame = div().relative().flex_none().w(width).h(THUMBNAIL);
        if thumbnail.load.failed() {
            let control =
                Control::new(("thumbnail-retry", key), words.retry.clone(), &thumbnail.focus);
            let leaf = cx.weak_entity();
            return frame
                .child(style.retry_tile(control, words.retry_help.clone(), cx, move |_, cx| {
                    cx.stop_propagation();
                    drop(leaf.update(cx, |leaf, cx| leaf.retry(key, cx)));
                }))
                .into_any_element();
        }
        let face = match thumbnail.load.image() {
            Some(image) => img(image.clone())
                .size_full()
                .rounded(radius)
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None if thumbnail.load.loading() => style.loading(words.fetching.clone(), cx),
            None => style.face(None, None, cx),
        };
        let label = SharedString::from(item.label().to_owned());
        let control = Control::new(("thumbnail", key), label, &thumbnail.focus);
        let button = control
            .element(div().size_full().child(face), Role::Button, theme)
            .rounded(radius)
            .aria_selected(selected);
        let (on_select, id) = (strip.on_select.clone(), item.id().clone());
        let button = control.action(button, false, move |window, cx| {
            cx.stop_propagation();
            on_select(id.clone(), window, cx);
        });
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        semantics.selected = Some(selected);
        // The ring is beside the button, so that the button's box is the thumbnail's own.
        let ring = if selected { px(4.) } else { px(1.) };
        frame
            .child(shot_button(button, semantics, &control.focus, cx))
            .child(div().absolute().inset(-ring).rounded(radius + ring).map(|view| {
                if selected {
                    view.border_2().border_color(theme.accent())
                } else {
                    view.border_1().border_color(theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
                }
            }))
            .into_any_element()
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Render for Strip<Item, H>
where
    Item::Id: 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let layout = self.layout(window);
        let middle = self.follow(&layout, window, cx);
        let (strip, words) = self.strip.as_ref().expect("a strip binds before it renders");
        let theme = strip.theme;
        let mut row = div()
            .flex_none()
            .flex()
            .items_start()
            .gap(ThemeSpace::SECTION)
            .relative()
            .left(relative(0.5))
            .ml(-middle);
        for (index, (group, width)) in strip.groups.iter().zip(&layout.groups).enumerate() {
            let title = SharedString::from(group.title.clone());
            let mut pictures = div().flex().gap(ThemeSpace::COMPACT);
            for item in &group.items {
                pictures = pictures.child(self.picture(item, cx));
            }
            if group.waiting {
                pictures = pictures.child(
                    div()
                        .size(THUMBNAIL)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
                        .child(GpuiSpinner::new(words.fetching.clone(), theme)),
                );
            }
            row = row.child(
                div()
                    .id(("thumbnail-group", index))
                    .role(Role::Group)
                    .aria_label(title.clone())
                    .flex_none()
                    .w(*width)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::COMPACT)
                    .child(
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .whitespace_nowrap()
                            .text_color(theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
                            .child(shot_text(title, cx)),
                    )
                    .child(pictures),
            );
        }
        let on_click_beside = strip.on_click_beside.clone();
        let view = div()
            .id("thumbnail-strip")
            .w_full()
            .flex()
            .overflow_hidden()
            .py(ThemeSpace::COMPACT)
            .on_click(move |_, window, cx| on_click_beside(window, cx))
            .on_scroll(cx.listener(|leaf, event: &ScrollEvent, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                // A wheel that only turns up and down moves along the row too.
                let along = if delta.x == px(0.) { delta.y } else { delta.x };
                leaf.scroll(along, cx);
                cx.stop_propagation();
            }))
            .child(row);
        view
    }
}
