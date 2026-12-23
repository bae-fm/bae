//! The pieces the identifier band is built from: one identifier's chip, the view that draws
//! it, its look and what trails its value.

use bae_gpui_bae_kit::{
    bridge_words::{LookupFailureWords, StatusTone},
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme,
        ThemeOpacity, ThemeRadius, ThemeSpace,
    },
    BridgeChipLook, BridgeChipTrailing, BridgeLookupChoiceEdit, BridgeLookupFailure,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, GpuiPopover, PopoverPlacement, PopoverRequest, StatusGlyph, WindowAction,
};
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext, AvailableSpace,
    BoxShadow, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Rgba, Role, SharedString, Size, StatefulInteractiveElement, StyleRefinement,
    Styled, Subscription, Window,
};

use crate::identifier_band::{IdentifierBandActions, IdentifierBandWindow};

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
#[derive(Clone, Debug, PartialEq, Eq)]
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChipTrailing {
    /// Every lookup answered, and the chip's look shows what they found.
    Nothing,
    /// The dash that says nothing ran here.
    Dash,
    Wait(ChipWait),
    /// A lookup failed: a warning, and Retry, which asks again the lookups that failed.
    Failed {
        failure: BridgeLookupFailure,
    },
}

impl ChipTrailing {
    /// What core says trails a chip's value while its lookups are out or failed.
    pub fn of_lookups(trailing: &BridgeChipTrailing) -> Self {
        match trailing {
            BridgeChipTrailing::Nothing => Self::Nothing,
            BridgeChipTrailing::Searching => Self::Wait(ChipWait::Searching),
            BridgeChipTrailing::Failed { failure } => Self::Failed { failure: failure.clone() },
        }
    }

    /// The trailing part of the chip `id`, whose Retry takes `focus` and calls `retry`.
    pub(crate) fn element(
        &self,
        id: &SharedString,
        focus: &FocusHandle,
        retry: &WindowAction,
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
            Self::Failed { failure } => {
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuiIdentifierChip {
    /// Names the chip among its band's chips.
    pub id: SharedString,
    pub label: SharedString,
    pub content: ChipContent,
    pub style: IdentifierChipStyle,
    pub trailing: ChipTrailing,
    /// What the pointer resting on the chip shows.
    pub help: Option<SharedString>,
    /// The edit that pressing the chip sends, where a press does something.
    pub press: Option<BridgeLookupChoiceEdit>,
    /// Off, the chip's buttons take no press.
    pub enabled: bool,
}

impl GpuiIdentifierChip {
    /// The chip `id` of a kind of identifier with no value here, and `help` that says why.
    pub(crate) fn empty(id: SharedString, label: SharedString, help: Option<SharedString>) -> Self {
        Self { help, ..Self::dash(id, label, ChipContent::Empty) }
    }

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

    /// What a screen reader reads for a chip that is one button: its parts, as a list in the
    /// reader's language.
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
        parts.join(&text!(strings, Core, "core.label.list_separator")).into()
    }
}

/// One chip as a view of its own, so that a change to one identifier redraws its chip alone.
pub struct GpuiIdentifierChipView {
    chip: GpuiIdentifierChip,
    actions: IdentifierBandActions,
    window: IdentifierBandWindow,
    toggle: FocusHandle,
    retry: FocusHandle,
    /// Held while the chip holds several values.
    values: Option<ValuesHandles>,
    /// The room the chip takes, until what it shows changes.
    size: Option<Size<Pixels>>,
    _words: Subscription,
}

impl GpuiIdentifierChipView {
    pub fn new(
        chip: GpuiIdentifierChip,
        actions: IdentifierBandActions,
        band_window: IdentifierBandWindow,
        cx: &mut Context<Self>,
    ) -> Self {
        // The words set the chip's width.
        let words = cx.observe(&band_window.strings, |view, _, cx| {
            view.size = None;
            cx.notify();
        });
        let mut view = Self {
            chip,
            actions,
            window: band_window,
            toggle: cx.focus_handle(),
            retry: cx.focus_handle(),
            values: None,
            size: None,
            _words: words,
        };
        view.follow_values(cx);
        view
    }

    pub(crate) fn id(&self) -> &SharedString {
        &self.chip.id
    }

    /// Draw `chip`, where it differs from what the view shows.
    pub(crate) fn show(&mut self, chip: GpuiIdentifierChip, cx: &mut Context<Self>) {
        if chip == self.chip {
            return;
        }
        self.chip = chip;
        self.size = None;
        self.follow_values(cx);
        cx.notify();
    }

    /// The room the chip takes with all the width it asks for.
    pub(crate) fn laid_out_size(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Size<Pixels> {
        match self.size {
            Some(size) => size,
            None => {
                let size = laid_out_size(self.content(cx), window, cx);
                self.size = Some(size);
                size
            }
        }
    }

    /// Keep the +N button's handles and its popover's list in step with the chip's values.
    fn follow_values(&mut self, cx: &mut Context<Self>) {
        let ChipContent::Values(values) = &self.chip.content else {
            self.values = None;
            return;
        };
        let lines = values.all.clone();
        match &self.values {
            Some(handles) => handles.popover.update(cx, |popover, cx| popover.show(lines, cx)),
            None => {
                let theme = self.window.theme.clone();
                self.values = Some(ValuesHandles {
                    focus: cx.focus_handle(),
                    anchor: AnchorBounds::default(),
                    popover: cx.new(|cx| GpuiIdentifierValuesPopover::new(lines, theme, cx)),
                });
            }
        }
    }

    fn content(&self, cx: &App) -> AnyElement {
        let theme = self.window.theme.read(cx).theme();
        let strings = self.window.strings.read(cx);
        let chip = &self.chip;
        let id = chip.id.clone();
        let trailing = chip.trailing.element(
            &id,
            &self.retry,
            &self.actions.retry_failed,
            chip.enabled,
            theme,
            strings,
            cx,
        );
        // A button cannot hold another, so a failed chip that toggles is a box of two
        // controls: the toggle, which holds the name and value, and the trailing part.
        let separate = matches!(chip.trailing, ChipTrailing::Failed { .. });
        let style = chip.style;
        let help = chip.help.clone();
        let Some(edit) = chip.press.clone() else {
            let parts = self.parts(true, theme, strings, cx);
            // A dash chip is its name alone, which is the whole chip's element.
            let dash = style == IdentifierChipStyle::Dash;
            return style
                .frame(theme)
                .id(id)
                .map(|frame| match dash {
                    true => frame.role(Role::Label).aria_label(chip.label.clone()),
                    false => frame.role(Role::Group).aria_label(chip.label.clone()),
                })
                .when_some(help, |frame, help| {
                    frame.aria_description(help.clone()).tooltip(help_tip(help, theme))
                })
                .children(parts)
                .children(trailing)
                .into_any_element();
        };
        let control = Control::new(id, chip.spoken(strings), &self.toggle).enabled(chip.enabled);
        let parts = self.parts(false, theme, strings, cx);
        let view = match separate {
            true => div().flex().min_w_0().items_center().gap(ThemeSpace::COMPACT),
            false => style.frame(theme),
        };
        let mut button = control.element(view, Role::Button, theme);
        if let Some(help) = help {
            button = button.aria_description(help.clone()).tooltip(help_tip(help, theme));
        }
        let button = button.children(parts);
        let send = self.actions.edit.clone();
        let press = move |window: &mut Window, cx: &mut App| send(edit.clone(), window, cx);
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
    fn parts(&self, read: bool, theme: GpuiTheme, strings: &Strings, cx: &App) -> Vec<AnyElement> {
        let chip = &self.chip;
        let id = &chip.id;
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
                .text_color(chip.style.value_color(theme))
        };
        let name = chip_name(chip.style, theme, strings);
        let mut parts = vec![part(name, "name", chip.label.clone())];
        match &chip.content {
            ChipContent::Empty => {}
            ChipContent::Value(words) => {
                parts.push(part(value(), "value", words.clone()));
            }
            ChipContent::Values(values) => {
                let shown = SharedString::from(values.shown.clone());
                parts.push(part(value(), "value", shown));
                if let Some(more) = values.more_title(strings) {
                    let handles = self.values.as_ref().expect("a chip with values has its handles");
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
        handles: &ValuesHandles,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let ValuesHandles { focus, anchor, popover } = handles.clone();
        let stack = self.window.stack.clone();
        let id = SharedString::from(format!("{}-more", self.chip.id));
        let control = Control::new(id, more.clone(), &focus).enabled(self.chip.enabled);
        let button = control
            .element(caption(strings).relative(), Role::Button, theme)
            .aria_description(values.spoken(strings))
            .text_color(self.chip.style.name_color(theme))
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

impl Render for GpuiIdentifierChipView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.content(cx)
    }
}

/// What a chip that holds several values keeps from one draw to the next.
#[derive(Clone)]
struct ValuesHandles {
    focus: FocusHandle,
    anchor: AnchorBounds,
    popover: Entity<GpuiIdentifierValuesPopover>,
}

/// Every value of a chip, one a line, as the chip's popover shows them. No value is a button.
pub struct GpuiIdentifierValuesPopover {
    lines: Vec<String>,
    theme: Entity<GpuiWindowTheme>,
    /// The values have no control, so the list takes the keys.
    focus: FocusHandle,
}

impl GpuiIdentifierValuesPopover {
    pub fn new(lines: Vec<String>, theme: Entity<GpuiWindowTheme>, cx: &mut Context<Self>) -> Self {
        Self { lines, theme, focus: cx.focus_handle() }
    }

    fn show(&mut self, lines: Vec<String>, cx: &mut Context<Self>) {
        self.lines = lines;
        cx.notify();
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
            .text_color(self.theme.read(cx).theme().color(GpuiThemeColor::TEXT_PRIMARY))
            .children(lines)
    }
}

/// The room `element` takes with all the width and height it asks for.
pub(crate) fn laid_out_size(
    mut element: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> Size<Pixels> {
    let room = Size { width: AvailableSpace::MaxContent, height: AvailableSpace::MaxContent };
    element.layout_as_root(room, window, cx)
}

/// `view` as a leaf of `size`, which GPUI draws again only when the view changes.
pub(crate) fn leaf<View: Render>(
    view: Entity<View>,
    size: Size<Pixels>,
    window: &Window,
) -> AnyElement {
    let view = AnyView::from(view);
    // GPUI builds a screen reader's tree from the views it draws in a frame, so a view it
    // reused would leave the tree.
    if window.is_a11y_active() {
        return view.into_any_element();
    }
    let room = StyleRefinement::default().flex_none().max_w_full().w(size.width).h(size.height);
    view.cached(room).into_any_element()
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
