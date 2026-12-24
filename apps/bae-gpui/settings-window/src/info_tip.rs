//! The ⓘ after a row's name, and what its popover says about each catalog.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeLookupCatalog,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AnchorBounds, ButtonAction,
    PopoverPlacement, PopoverRequest,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_services::web_links::OpenPage;
use gpui::{
    div, px, AnyElement, App, AppContext, Bounds, Context, Div, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement,
    Styled, Window,
};

use crate::{
    linked_paragraph::{HoverLink, LinkedParagraph, OpenLink},
    settings_pane_parts::SettingsPaneParts,
};

/// The width of the popover's paragraphs.
const WIDTH: Pixels = px(280.);

/// The ⓘ after a row's name, which opens a popover explaining the row.
pub struct GpuiInfoTip {
    /// The button, whose label says what the popover is about.
    pub control: Control,
    /// Where the button was painted, which the popover opens under.
    pub anchor: AnchorBounds,
    pub theme: GpuiTheme,
}

impl GpuiInfoTip {
    /// The button, which hands `press` where it is on the screen.
    pub fn element(
        self,
        press: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let Self { control, anchor, theme } = self;
        let pressed = anchor.clone();
        let button = GpuiIconButton {
            control,
            icon: "info.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Glyph { muted: true },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| press(pressed.get(), window, cx),
            cx,
        );
        div().relative().flex().child(button).child(anchor.record()).into_any_element()
    }
}

/// The name of the ⓘ beside the switch of `catalog`, which the popover also has.
pub(crate) fn about(catalog: BridgeLookupCatalog, strings: &Strings) -> SharedString {
    match catalog {
        BridgeLookupCatalog::MusicBrainz => text!(strings, Localizable, "About MusicBrainz"),
        BridgeLookupCatalog::Discogs => text!(strings, Localizable, "About Discogs"),
    }
    .into_owned()
    .into()
}

/// Opens the popover about `catalog` under `button`. A link that the person picks opens with
/// `open_page`, and a failure shows in this window.
pub(crate) fn open_info(
    catalog: BridgeLookupCatalog,
    button: Bounds<Pixels>,
    parts: &SettingsPaneParts,
    open_page: OpenPage,
    window: &mut Window,
    cx: &mut App,
) {
    let popover = cx.new(|cx| InfoPopover {
        catalog,
        parts: parts.clone(),
        open_page,
        focus: cx.focus_handle(),
        hovered: None,
    });
    let request = PopoverRequest {
        anchor: button,
        placement: PopoverPlacement::Centred,
        width: WIDTH + ThemeSpace::EDGE * 2.,
        flush: true,
        focus: popover.read(cx).focus.clone(),
        content: popover.into(),
    };
    parts.presentations.update(cx, |stack, cx| stack.open_popover(request, window, cx));
}

/// What a catalog's ⓘ says.
struct InfoPopover {
    catalog: BridgeLookupCatalog,
    parts: SettingsPaneParts,
    open_page: OpenPage,
    /// The popover's controls are its links, so the popover takes the keys.
    focus: FocusHandle,
    /// The paragraph and the link in it that the pointer is over.
    hovered: Option<(usize, usize)>,
}

impl InfoPopover {
    /// Opens a link's page. The popover may close before the system answers, and a failure still
    /// shows in the window.
    fn open_link(&self) -> OpenLink {
        let (open_page, ui, strings) =
            (self.open_page.clone(), self.parts.ui.clone(), self.parts.strings.clone());
        Rc::new(move |url, window, cx| {
            let opened = open_page(url, window, cx);
            let (ui, strings) = (ui.clone(), strings.clone());
            let window = window.window_handle().window_id();
            cx.spawn(async move |cx| {
                let Err(failure) = opened.await else { return };
                cx.update(|cx| {
                    let line = failure.message(strings.read(cx)).into_owned();
                    let error = DisplayError::new(line);
                    ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
                });
            })
            .detach();
        })
    }
}

impl InfoPopover {
    fn hover(&mut self, link: (usize, usize), over: bool, cx: &mut Context<Self>) {
        let hovered = match (over, self.hovered) {
            (true, _) => Some(link),
            (false, Some(current)) if current == link => None,
            (false, current) => current,
        };
        if hovered != self.hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    /// The paragraph at `place` in the popover, in the body's text.
    fn paragraph(
        &self,
        place: usize,
        id: &'static str,
        paragraph: LinkedParagraph,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> Div {
        let popover = cx.weak_entity();
        let hover: HoverLink = Rc::new(move |link, over, cx| {
            // A released popover has closed.
            drop(popover.update(cx, |popover, cx| popover.hover((place, link), over, cx)));
        });
        let hovered = self.hovered.and_then(|(at, link)| (at == place).then_some(link));
        let paragraph = paragraph.element(id, theme, hovered, hover, self.open_link(), cx);
        GpuiThemeTextStyle::BODY.styled_div(true).child(paragraph)
    }
}

impl Render for InfoPopover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let paragraphs = match self.catalog {
            BridgeLookupCatalog::MusicBrainz => [
                text!(
                    strings,
                    Localizable,
                    "[MusicBrainz](https://musicbrainz.org) is an open music database that anyone can add to and edit."
                ),
                text!(strings, Core, "ui.gpui.settings.import.no_account_needed"),
            ],
            BridgeLookupCatalog::Discogs => [
                text!(
                    strings,
                    Localizable,
                    "[Discogs](https://www.discogs.com) is a music database with detailed release info."
                ),
                text!(strings, Core, "ui.gpui.settings.import.discogs_key_in_keyring"),
            ],
        };
        let [first, second] = paragraphs.map(|markdown| LinkedParagraph::new(&markdown));
        div()
            .id("info-tip-popover")
            .debug_selector(|| "info-tip-popover".into())
            .track_focus(&self.focus)
            .role(Role::Group)
            .aria_label(about(self.catalog, strings))
            .w(WIDTH + ThemeSpace::EDGE * 2.)
            .p(ThemeSpace::EDGE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(self.paragraph(0, "info-tip-first", first, theme, cx))
            .child(self.paragraph(1, "info-tip-second", second, theme, cx))
    }
}
