use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSize, ThemeSpace,
    },
    BridgeCoverImageSource, BridgeImageRef, BridgePictureTurn, BridgePlaylistCover,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, ControlElement, OnReturn},
    shot_elements::{self, shot_selected, shown_text, unspoken, Semantics},
    spoken_row_name, ButtonAction, StatusChip, WindowAction,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiIconButton, GpuiPlaceholderLine, IconButtonLook, PlaylistPicture,
};
use gpui::{
    div, prelude::FluentBuilder, px, size, AnyElement, App, ElementId, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Role, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

/// One row of a library list: a picture, a title over a second line, and what
/// ends the row. A row with no second line centres its title on the picture.
pub struct GpuiLibraryRow {
    pub id: ElementId,
    pub face: LibraryRowFace,
    pub place: LibraryRowPlace,
}

pub enum LibraryRowFace {
    /// The row before it has arrived, which nothing can press.
    Loading,
    Shown(LibraryRowShown),
}

pub struct LibraryRowShown {
    pub picture: LibraryRowPicture,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    /// A status in the accent after the title, as *New* on a person a credit adds.
    pub chip: Option<SharedString>,
    pub action: LibraryRowAction,
    /// Its page is open beside the list.
    pub selected: bool,
    /// Tracks dragged over the row go into what it names when let go.
    pub dropping: bool,
    /// The row is for an album or work the library lacks, on a person's page: its picture and
    /// words show dimmed, and a screen reader says that it is not in the library after them.
    pub not_in_library: bool,
}

pub enum LibraryRowPicture {
    /// An artist's, album's or work's picture, or the tile of a missing one.
    Cover(Option<BridgeImageRef>),
    Playlist(BridgePlaylistCover),
    /// The picture the caller drew in the row's square, as a catalog's at its address.
    Drawn(AnyElement),
}

/// What the person can do with a row.
pub enum LibraryRowAction {
    /// Pressing the row opens what it names.
    Opens(LibraryRowPress),
    /// Pressing the row picks what it names, and the row ends in ›.
    Picks(LibraryRowPress),
    /// The row opens nothing and ends in a ✕ button that removes it.
    Removes(LibraryRowPress),
}

/// What runs when the person presses a row or its ✕, and the focus of the
/// pressed element.
pub struct LibraryRowPress {
    pub perform: WindowAction,
    pub focus: FocusHandle,
}

/// Where a row is, which places its fill against the text around it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LibraryRowPlace {
    /// In a list, the fill keeps to the row's layout.
    List,
    /// On a page, the fill reaches past the layout on both sides, so the text
    /// lines up with the page's headings.
    Page,
    /// A work under its group's heading work, indented on a page.
    PagePart,
}

impl LibraryRowPlace {
    /// How far the row's fill reaches past its layout at its start and its end.
    fn reach(self) -> (gpui::Pixels, gpui::Pixels) {
        match self {
            Self::List => (px(0.), px(0.)),
            Self::Page => (ThemeSpace::RELATED, ThemeSpace::RELATED),
            Self::PagePart => (ThemeSpace::RELATED - ThemeSpace::EDGE, ThemeSpace::RELATED),
        }
    }
}

impl GpuiLibraryRow {
    /// The height of a row: its picture and the padding above and below it.
    pub fn height() -> gpui::Pixels {
        ThemeSize::ROW_ARTWORK + ThemeSpace::RELATED * 2.
    }

    /// The rows a view of `height` covers, and one more: what a list reads around before its
    /// view reports the rows it has on screen.
    pub fn covering(height: gpui::Pixels) -> usize {
        (height / Self::height()).ceil() as usize + 1
    }

    /// Draw the row, its pictures loaded through `images`.
    pub fn load<H: ImageCore>(
        self,
        turn: BridgePictureTurn,
        images: &ImageStore<H>,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = self.id.clone();
        window.with_element_namespace(id, |window| {
            self.element(
                theme,
                strings,
                |index, image, style, window, cx| {
                    // The row's words name what it shows, so a picture it lacks says nothing.
                    let Some(image) = image else { return style.face(None, None, cx) };
                    let source = BridgeCoverImageSource::Library { image: image.clone() };
                    style.load(
                        ("library-row-picture", index),
                        Some(source.into()),
                        turn,
                        images,
                        strings,
                        window,
                        cx,
                    )
                },
                window,
                cx,
            )
        })
    }

    /// Draw the row. `picture` draws each cell of its picture.
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        picture: impl FnMut(
            usize,
            Option<&BridgeImageRef>,
            Artwork,
            &mut Window,
            &mut App,
        ) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, face, place } = self;
        let direction = TextDirection::translated(strings);
        let (start, end) = place.reach();
        let row = div()
            .flex()
            .relative()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::RELATED)
            .h(Self::height())
            .rounded(ThemeRadius::CONTROL)
            .map(|row| direction.margin(row, -start, -end));
        match face {
            // The row before it arrives is the row's button, off.
            LibraryRowFace::Loading => {
                let row = row
                    .child(placeholder(
                        ThemeSize::ROW_ARTWORK,
                        ThemeSize::ROW_ARTWORK,
                        ThemeRadius::ARTWORK,
                        theme,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(ThemeSpace::LINE)
                            .child(placeholder(px(140.), px(11.), px(3.), theme))
                            .child(placeholder(px(80.), px(10.), px(3.), theme)),
                    )
                    .id(id)
                    .role(Role::Button);
                let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
                semantics.enabled = false;
                ControlElement::state(row, false).observed(semantics, cx)
            }
            LibraryRowFace::Shown(shown) => {
                shown.fill(row, id, picture, theme, strings, window, cx)
            }
        }
    }
}

fn placeholder(
    width: gpui::Pixels,
    height: gpui::Pixels,
    radius: gpui::Pixels,
    theme: GpuiTheme,
) -> impl IntoElement {
    GpuiPlaceholderLine { size: size(width, height), radius }.element(theme)
}

impl LibraryRowPicture {
    /// The picture in the row's square, each of its cells drawn by `draw`. A cover shows
    /// dimmed where `dimmed`.
    fn element(
        self,
        dimmed: bool,
        theme: GpuiTheme,
        mut draw: impl FnMut(
            usize,
            Option<&BridgeImageRef>,
            Artwork,
            &mut Window,
            &mut App,
        ) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        match self {
            Self::Cover(cover) => {
                let style = Artwork {
                    mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
                    dimmed,
                    ..Artwork::square(ThemeSize::ROW_ARTWORK, theme)
                };
                draw(0, cover.as_ref(), style, window, cx)
            }
            Self::Playlist(cover) => PlaylistPicture {
                side: ThemeSize::ROW_ARTWORK,
                radius: ThemeRadius::ARTWORK,
                theme,
            }
            .element(&cover, |index, image, style| draw(index, image, style, window, cx)),
            Self::Drawn(picture) => picture,
        }
    }
}

impl LibraryRowShown {
    /// Fill `row`, the row's frame, with a result that has arrived, its picture at its start,
    /// each cell of it drawn by `draw`.
    fn fill(
        self,
        row: gpui::Div,
        id: ElementId,
        draw: impl FnMut(usize, Option<&BridgeImageRef>, Artwork, &mut Window, &mut App) -> AnyElement,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { picture, title, subtitle, chip, action, selected, dropping, not_in_library } =
            self;
        let picture = picture.element(not_in_library, theme, draw, window, cx);
        let subtitle = subtitle.filter(|subtitle| !subtitle.is_empty());
        let lacked = not_in_library.then(|| {
            SharedString::from(text!(strings, Person, "Not in your library").into_owned())
        });
        let words_said = [Some(&title), chip.as_ref(), subtitle.as_ref(), lacked.as_ref()];
        let name = spoken_row_name(words_said, strings);

        let title_style = GpuiThemeTextStyle::ROW_TITLE;
        let detail_style = GpuiThemeTextStyle::DETAIL;
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::INLINE)
                    .child(
                        title_style
                            .styled_div(true)
                            .min_w_0()
                            .truncate()
                            .child(shown_text(title.clone(), cx)),
                    )
                    .children(chip.map(|chip| {
                        div().flex_none().child(
                            StatusChip { label: chip, tone: StatusTone::Accent, solid: false }
                                .element(theme, strings, cx),
                        )
                    })),
            )
            .children(subtitle.map(|subtitle| {
                detail_style
                    .styled_div(true)
                    .truncate()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(subtitle, cx))
            }));

        let row = row
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .when(selected || dropping, |row| row.bg(theme.accent().opacity(ThemeOpacity::TINT)))
            .child(div().flex_none().child(picture))
            .child(words.when(not_in_library, |words| words.opacity(ThemeOpacity::DIMMED)))
            // The accent around a drop's target, hidden until tracks are over the row.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(ThemeRadius::CONTROL)
                    .border_2()
                    .border_color(theme.accent())
                    .when(dropping, |accent| accent.debug_selector(|| "row-drop-mark".into()))
                    .when(!dropping, |accent| accent.invisible()),
            );

        let (press, picks) = match action {
            LibraryRowAction::Opens(press) => (press, false),
            LibraryRowAction::Picks(press) => (press, true),
            LibraryRowAction::Removes(remove) => {
                let label = text!(strings, Localizable, "Remove %@", title.as_ref());
                let perform = remove.perform;
                let button = GpuiIconButton {
                    control: Control::new((id.clone(), "remove"), label, &remove.focus),
                    icon: "close.svg",
                    icon_size: GpuiThemeIcon::BADGE,
                    help: None,
                    value: None,
                    look: IconButtonLook::RowRemove,
                    theme,
                }
                .element(
                    ButtonAction::Press,
                    move |window, cx| perform(window, cx),
                    cx,
                );
                let row = row.child(button);
                // The row's name lists its words.
                return unspoken(row.id(id).role(Role::Group).aria_label(name));
            }
        };
        let row = row.when(picks, |row| {
            let chevron = symbol(
                TextDirection::translated(strings).forward_symbol(),
                GpuiThemeIcon::SMALL.symbol_size(),
                theme.color(GpuiThemeColor::TEXT_TERTIARY),
            );
            row.child(div().flex_none().child(chevron))
        });
        // A selected row and a drop's target keep their tint under the pointer.
        let hovers = !selected && !dropping;
        let control = Control::new(id, name, &press.focus);
        let mut view = control.element(
            row.when(hovers, |row| row.hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))),
            Role::Button,
            theme,
        );
        if selected {
            view = view.aria_selected(true);
        }
        let perform = press.perform;
        let button = control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| perform(window, cx),
            cx,
        );
        if selected {
            shot_selected(button, cx)
        } else {
            button
        }
    }
}
