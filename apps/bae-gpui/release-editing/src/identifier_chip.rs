//! The pieces the identifier band is built from: one identifier's chip, its look and what
//! trails its value.

use bae_gpui_bae_kit::{
    bridge_words::{LookupFailureWords, StatusTone},
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
    BridgeChipLook, BridgeChipTrailing, BridgeLookupFailure,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, GpuiPopover, PopoverPlacement, PopoverRequest, Presentations, StatusGlyph, WindowAction,
};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, BoxShadow, Context, Div, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Rgba, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

/// The width of the values in the popover that lists them, their own room included.
pub const IDENTIFIER_VALUES_WIDTH: Pixels = px(150.);

/// What a chip says about its identifier. Off is an outline, for an identifier the run leaves
/// out. On is a fill, for one the run asks about. Found is the accent's tint, for one that
/// found releases. A chip that holds no value, only a dash, has no fill and no ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentifierChipStyle {
    Off,
    On,
    Found,
    Dash,
}

impl From<BridgeChipLook> for IdentifierChipStyle {
    fn from(look: BridgeChipLook) -> Self {
        match look {
            BridgeChipLook::Off => Self::Off,
            BridgeChipLook::On => Self::On,
            BridgeChipLook::Found => Self::Found,
        }
    }
}

impl IdentifierChipStyle {
    fn name_color(self, theme: GpuiTheme) -> Rgba {
        match self {
            Self::Off | Self::On | Self::Dash => theme.color(GpuiThemeColor::TEXT_TERTIARY),
            Self::Found => theme.color(GpuiThemeColor::TEXT_PRIMARY).opacity(0.75),
        }
    }

    pub(crate) fn value_color(self, theme: GpuiTheme) -> Rgba {
        match self {
            Self::Off | Self::Dash => theme.color(GpuiThemeColor::TEXT_TERTIARY),
            // Halfway between the two text colours.
            Self::On => theme
                .color(GpuiThemeColor::TEXT_PRIMARY)
                .blend(theme.color(GpuiThemeColor::TEXT_SECONDARY).opacity(0.5)),
            Self::Found => theme.color(GpuiThemeColor::TEXT_PRIMARY),
        }
    }

    /// The chip's box: its look's fill or outline, and the room round its parts.
    pub(crate) fn frame(self, theme: GpuiTheme) -> Div {
        let frame = div()
            .flex()
            .flex_none()
            .max_w_full()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::COMPACT + ThemeSpace::HAIRLINE)
            .py(ThemeSpace::LINE + ThemeSpace::HAIRLINE)
            .rounded(ThemeRadius::CHIP);
        let ring = |role| {
            vec![BoxShadow {
                color: theme.color(role).into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(1.),
                inset: true,
            }]
        };
        let hover = theme.color(GpuiThemeColor::HOVER);
        match self {
            Self::On => {
                let pressed = theme.color(GpuiThemeColor::PRESSED);
                frame.bg(hover).hover(move |frame| frame.bg(pressed))
            }
            Self::Found => frame.bg(theme.accent().opacity(ThemeOpacity::TINT_STRONG)),
            Self::Dash => frame,
            Self::Off => {
                let strong = ring(GpuiThemeColor::HAIRLINE_STRONG);
                frame
                    .shadow(ring(GpuiThemeColor::HAIRLINE))
                    .hover(move |frame| frame.bg(hover).shadow(strong.clone()))
            }
        }
    }
}

/// What a chip that holds several values draws, as core hands it over: the shown value, the
/// count of the values behind the +N button, and every value for the button's popover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentifierChipValues {
    pub shown: String,
    pub more_count: u32,
    pub all: Vec<String>,
}

impl IdentifierChipValues {
    /// The button's words, with the count in the reader's digits; `None` when the chip shows
    /// every value.
    pub fn more_title(&self, strings: &Strings) -> Option<String> {
        (self.more_count != 0).then(|| format!("+{}", strings.integer(i128::from(self.more_count))))
    }

    /// Every value as a screen reader reads them: a list in the reader's language.
    pub fn spoken(&self, strings: &Strings) -> String {
        strings.and_list(self.all.iter().map(String::as_str))
    }
}

/// What a chip holds after its name.
pub enum ChipContent {
    Empty,
    Value(SharedString),
    Values(IdentifierChipValues),
}

/// The words a chip carries while what feeds it is still being read or asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipWait {
    /// A Disc ID or the ISRCs still being read off the folder.
    Reading,
    /// A title search waiting on the identifiers' lookups.
    Waiting,
    /// A catalog still being asked about a value.
    Searching,
    /// The artwork still being read, which can add barcodes and catalog numbers.
    ReadingArtwork,
}

impl ChipWait {
    fn words(self, strings: &Strings) -> SharedString {
        match self {
            Self::Reading => text!(strings, Localizable, "Reading…"),
            Self::Waiting => text!(strings, Localizable, "Waiting…"),
            Self::Searching => text!(strings, Localizable, "Searching…"),
            Self::ReadingArtwork => text!(strings, Localizable, "Reading artwork…"),
        }
        .into_owned()
        .into()
    }

    pub(crate) fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        caption(strings)
            .flex_none()
            .whitespace_nowrap()
            .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
            .child(shot_text(self.words(strings), cx))
    }
}

/// What trails a chip's value.
#[derive(Clone)]
pub enum ChipTrailing {
    /// Every lookup answered, and the chip's look shows what they found.
    Nothing,
    /// The dash that says nothing ran here.
    Dash,
    Wait(ChipWait),
    /// A lookup failed: a warning, and Retry, which asks again the lookups that failed.
    Failed {
        failure: BridgeLookupFailure,
        retry: WindowAction,
    },
}

impl ChipTrailing {
    /// What core says trails a chip's value while its lookups are out or failed.
    pub fn of_lookups(trailing: &BridgeChipTrailing, retry: &WindowAction) -> Self {
        match trailing {
            BridgeChipTrailing::Nothing => Self::Nothing,
            BridgeChipTrailing::Searching => Self::Wait(ChipWait::Searching),
            BridgeChipTrailing::Failed { failure } => {
                Self::Failed { failure: failure.clone(), retry: retry.clone() }
            }
        }
    }

    /// The trailing part of the chip `id`, whose Retry takes `focus`.
    pub(crate) fn element(
        &self,
        id: &SharedString,
        focus: &FocusHandle,
        enabled: bool,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Option<AnyElement> {
        Some(match self {
            Self::Nothing => return None,
            Self::Dash => div()
                .flex_none()
                .w(px(8.))
                .h(px(1.5))
                .rounded(ThemeRadius::BAR)
                .bg(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
                .into_any_element(),
            Self::Wait(wait) => wait.element(theme, strings, cx).into_any_element(),
            Self::Failed { failure, retry } => {
                let warning = StatusGlyph {
                    tone: StatusTone::Warning,
                    icon: GpuiThemeIcon::SMALL,
                    muted: false,
                    label: Some(text!(strings, Localizable, "Failed").into_owned().into()),
                };
                let line = SharedString::from(failure.badge_line(strings));
                let warning = div()
                    .id(SharedString::from(format!("{id}-warning")))
                    .aria_description(line.clone())
                    .tooltip(help_tip(line, theme))
                    .children(warning.element(theme, cx));
                let label: SharedString = text!(strings, Localizable, "Retry").into_owned().into();
                let control =
                    Control::new(SharedString::from(format!("{id}-retry")), label.clone(), focus)
                        .enabled(enabled);
                let button = control
                    .element(div(), Role::Button, theme)
                    .tooltip(help_tip(label, theme))
                    .child(symbol(
                        "refresh.svg",
                        GpuiThemeIcon::SMALL.symbol_size(),
                        theme.accent(),
                    ));
                let retry = retry.clone();
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .child(warning)
                    .child(control.pressed_button(
                        button,
                        false,
                        move |window, cx| retry(window, cx),
                        cx,
                    ))
                    .into_any_element()
            }
        })
    }
}

/// One identifier in the band: its kind and its value.
pub struct GpuiIdentifierChip {
    /// Names the chip among its band's chips.
    pub id: SharedString,
    pub label: SharedString,
    pub content: ChipContent,
    pub style: IdentifierChipStyle,
    pub trailing: ChipTrailing,
    /// What the pointer resting on the chip shows.
    pub help: Option<SharedString>,
    /// What pressing the chip does, where it does something.
    pub press: Option<WindowAction>,
    /// Off, the chip's buttons take no press.
    pub enabled: bool,
}

impl GpuiIdentifierChip {
    /// The chip `id` that says nothing ran here: its name, any value it holds and a dash.
    pub fn dash(id: SharedString, label: SharedString, content: ChipContent) -> Self {
        let style = match content {
            ChipContent::Empty => IdentifierChipStyle::Dash,
            ChipContent::Value(_) | ChipContent::Values(_) => IdentifierChipStyle::On,
        };
        Self {
            id,
            label,
            content,
            style,
            trailing: ChipTrailing::Dash,
            help: None,
            press: None,
            enabled: true,
        }
    }

    /// What a screen reader reads for a chip that is one button: its parts, with a comma
    /// between.
    fn spoken(&self, strings: &Strings) -> SharedString {
        let mut parts = vec![self.label.to_string()];
        match &self.content {
            ChipContent::Empty => {}
            ChipContent::Value(value) => parts.push(value.to_string()),
            ChipContent::Values(values) => parts.push(values.shown.clone()),
        }
        if let ChipTrailing::Wait(wait) = self.trailing {
            parts.push(wait.words(strings).to_string());
        }
        parts.join(", ").into()
    }

    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id = self.id.clone();
        let toggle = keyed_focus(format!("{id}-toggle"), window, cx);
        let retry = keyed_focus(format!("{id}-retry"), window, cx);
        let values = match &self.content {
            ChipContent::Values(values) => {
                Some(ValuesHandles::keyed(&id, values, theme, stack, window, cx))
            }
            ChipContent::Empty | ChipContent::Value(_) => None,
        };
        let cx: &App = cx;
        let strings = strings.read(cx);
        let trailing = self.trailing.element(&id, &retry, self.enabled, theme, strings, cx);
        // A button cannot hold another, so a failed chip that toggles is a box of two
        // controls: the toggle, which holds the name and value, and the trailing part.
        let separate = matches!(self.trailing, ChipTrailing::Failed { .. });
        let style = self.style;
        let help = self.help.clone();
        let Some(press) = self.press.clone() else {
            let parts = self.parts(true, values, theme, strings, cx);
            // A dash chip is its name alone, which is the whole chip's element.
            let dash = style == IdentifierChipStyle::Dash;
            return style
                .frame(theme)
                .id(id)
                .map(|frame| match dash {
                    true => frame.role(Role::Label).aria_label(self.label.clone()),
                    false => frame.role(Role::Group).aria_label(self.label.clone()),
                })
                .when_some(help, |frame, help| {
                    frame.aria_description(help.clone()).tooltip(help_tip(help, theme))
                })
                .children(parts)
                .children(trailing)
                .into_any_element();
        };
        let control = Control::new(id, self.spoken(strings), &toggle).enabled(self.enabled);
        let parts = self.parts(false, values, theme, strings, cx);
        let view = match separate {
            true => div().flex().min_w_0().items_center().gap(ThemeSpace::COMPACT),
            false => style.frame(theme),
        };
        let mut button = control.element(view, Role::Button, theme);
        if let Some(help) = help {
            button = button.aria_description(help.clone()).tooltip(help_tip(help, theme));
        }
        let button = button.children(parts);
        let press = move |window: &mut Window, cx: &mut App| press(window, cx);
        match separate {
            // The toggle beside a failure is drawn as the name and value alone, not as a
            // button's face.
            true => style
                .frame(theme)
                .child(control.action(button, false, press))
                .children(trailing)
                .into_any_element(),
            false => control.pressed_button(button.children(trailing), false, press, cx),
        }
    }

    /// The name and what the chip holds. `read` gives each part an element of its own, which
    /// a button's parts do not have.
    fn parts(
        &self,
        read: bool,
        handles: Option<ValuesHandles>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Vec<AnyElement> {
        let id = &self.id;
        let part = |view: Div, name: &str, words: SharedString| -> AnyElement {
            let view = view.child(shot_text(words.clone(), cx));
            match read {
                true => view
                    .id(SharedString::from(format!("{id}-{name}")))
                    .role(Role::Label)
                    .aria_label(words)
                    .into_any_element(),
                false => view.into_any_element(),
            }
        };
        let value = || {
            value_inset(theme)
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .mr(ThemeSpace::LINE - ThemeSpace::COMPACT)
                .text_color(self.style.value_color(theme))
        };
        let name = chip_name(self.style, theme, strings);
        let mut parts = vec![part(name, "name", self.label.clone())];
        match &self.content {
            ChipContent::Empty => {}
            ChipContent::Value(words) => {
                parts.push(part(value(), "value", words.clone()));
            }
            ChipContent::Values(values) => {
                let shown = SharedString::from(values.shown.clone());
                parts.push(part(value(), "value", shown));
                if let (Some(more), Some(handles)) = (values.more_title(strings), handles) {
                    parts.push(self.more_button(values, more, handles, theme, strings, cx));
                }
            }
        }
        parts
    }

    /// The +N button, whose popover lists every value. The button reads every value, as the
    /// first alone would leave the rest unheard.
    fn more_button(
        &self,
        values: &IdentifierChipValues,
        more: String,
        handles: ValuesHandles,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let ValuesHandles { focus, anchor, popover, stack } = handles;
        let id = SharedString::from(format!("{}-more", self.id));
        let control = Control::new(id, more.clone(), &focus).enabled(self.enabled);
        let button = control
            .element(caption(strings).relative(), Role::Button, theme)
            .aria_description(values.spoken(strings))
            .text_color(self.style.name_color(theme))
            .child(anchor.record())
            .child(shot_text(more, cx));
        control.pressed_button(
            button,
            false,
            move |window, cx| {
                let request = PopoverRequest {
                    anchor: anchor.get(),
                    placement: PopoverPlacement::Centred,
                    width: IDENTIFIER_VALUES_WIDTH,
                    flush: false,
                    content: popover.clone().into(),
                    focus: popover.read(cx).focus.clone(),
                };
                stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
            },
            cx,
        )
    }
}

/// What a chip that holds several values keeps from one draw to the next.
struct ValuesHandles {
    focus: FocusHandle,
    anchor: AnchorBounds,
    popover: Entity<GpuiIdentifierValuesPopover>,
    /// The window's stack, which opens the popover.
    stack: Entity<Presentations>,
}

impl ValuesHandles {
    fn keyed(
        id: &SharedString,
        values: &IdentifierChipValues,
        theme: GpuiTheme,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let focus = keyed_focus(format!("{id}-more-focus"), window, cx);
        let anchor = window
            .use_keyed_state(SharedString::from(format!("{id}-anchor")), cx, |_, _| {
                AnchorBounds::default()
            })
            .read(cx)
            .clone();
        let popover =
            window.use_keyed_state(SharedString::from(format!("{id}-values")), cx, |_, cx| {
                GpuiIdentifierValuesPopover::new(Vec::new(), theme, cx)
            });
        // The popovers draw after the chips, so an open one lists what the chip holds now.
        popover.update(cx, |popover, _| {
            popover.lines.clone_from(&values.all);
            popover.theme = theme;
        });
        Self { focus, anchor, popover, stack: stack.clone() }
    }
}

/// Every value of a chip, one a line, as the chip's popover shows them. No value is a button.
pub struct GpuiIdentifierValuesPopover {
    lines: Vec<String>,
    theme: GpuiTheme,
    /// The values have no control, so the list takes the keys.
    focus: FocusHandle,
}

impl GpuiIdentifierValuesPopover {
    pub fn new(lines: Vec<String>, theme: GpuiTheme, cx: &mut Context<Self>) -> Self {
        Self { lines, theme, focus: cx.focus_handle() }
    }
}

impl Render for GpuiIdentifierValuesPopover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let lines = self.lines.iter().enumerate().map(|(at, line)| {
            div()
                .id(("identifier-value", at))
                .role(Role::Label)
                .aria_label(line.clone())
                .flex_none()
                .child(shot_text(line.clone(), cx))
        });
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .id("identifier-values")
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .max_h(GpuiPopover::BODY_HEIGHT)
            .overflow_y_scroll()
            .p(ThemeSpace::GROUP)
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(lines)
    }
}

pub(crate) fn keyed_focus(key: String, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state(SharedString::from(key), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

/// The chip type, in the face of the reader's language.
pub(crate) fn caption(strings: &Strings) -> Div {
    let style = GpuiThemeTextStyle::CHIP;
    style.styled_div(true).font(style.font_for(strings.locales().translation()))
}

/// The caption naming the value after it.
pub(crate) fn chip_name(style: IdentifierChipStyle, theme: GpuiTheme, strings: &Strings) -> Div {
    caption(strings).flex_none().whitespace_nowrap().text_color(style.name_color(theme))
}

/// A value's inset. It is a hairline taller than the detail line on each side and overlaps
/// the chip's padding there, so it never makes the chip taller.
pub(crate) fn value_inset(theme: GpuiTheme) -> Div {
    GpuiThemeTextStyle::DETAIL
        .styled_div(true)
        .px(ThemeSpace::COMPACT - ThemeSpace::HAIRLINE)
        .py(ThemeSpace::HAIRLINE)
        .my(-ThemeSpace::LINE)
        .rounded(ThemeRadius::CHIP - ThemeSpace::HAIRLINE)
        .bg(theme.surfaces().background.opacity(0.7))
}
