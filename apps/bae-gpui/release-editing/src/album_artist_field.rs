//! The credit line of a release or a track, which opens the people picker.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_credit_line,
    bridge_words::{BridgeText, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace},
    BridgeArtistField, BridgeCredited, BridgePeopleStanding, BridgeTrackArtistDisplay,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{self, shot_button, shown_text, Semantics},
    view_work_counter::ViewWorkCounter,
    AnchorBounds, PopoverPlacement, PopoverRequest, PresentationId, Presentations, StatusChip,
};
use bae_gpui_components::GpuiPickList;
use bae_gpui_form_fields::FieldChrome;
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled,
    Subscription, WeakEntity, Window,
};

use crate::{CreditsEditAction, GpuiPeoplePicker, PeoplePickerServices};

/// How wide the closed field draws.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlbumArtistFieldWidth {
    /// Its value's width, on a line of a release's identity.
    Value,
    /// Its column's, in a track's row.
    Column,
}

/// What a field that names no artist shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlbumArtistPlaceholder {
    /// A release's field.
    AlbumArtist,
    /// A track's own field.
    Artist,
}

impl AlbumArtistPlaceholder {
    fn words(self, strings: &Strings) -> String {
        match self {
            Self::AlbumArtist => text!(strings, Localizable, "Album artist").into_owned(),
            Self::Artist => text!(strings, Localizable, "Artist").into_owned(),
        }
    }
}

/// A closed artist field's words: the names as one credit line, and the badge that core's read
/// gives the whole field, which is none when every artist is in the library.
#[derive(Debug, PartialEq, Eq)]
pub struct ArtistAssignmentsSummary {
    pub names: String,
    pub badge: Option<String>,
}

impl ArtistAssignmentsSummary {
    /// `None` when the field names no artist, so the field shows its placeholder.
    pub fn new(field: Option<&BridgeArtistField>, strings: &Strings) -> Option<Self> {
        let field = field?;
        let credits = credited(Some(field));
        let badge = match field.standing {
            BridgePeopleStanding::Library => None,
            BridgePeopleStanding::New => Some(text!(strings, Localizable, "New").into_owned()),
            BridgePeopleStanding::SomeNew { count } => {
                Some(text!(strings, Localizable, "%lld new", count).into_owned())
            }
        };
        Some(Self { names: bridge_credit_line(credits).text(strings), badge })
    }
}

/// The people a field credits.
pub(crate) fn credited(field: Option<&BridgeArtistField>) -> Vec<BridgeCredited> {
    field
        .into_iter()
        .flat_map(|field| &field.credits)
        .map(|credit| credit.credited.clone())
        .collect()
}

/// The credits the field names itself, which its picker changes.
pub(crate) fn own(shown: &BridgeTrackArtistDisplay) -> Option<&BridgeArtistField> {
    match shown {
        BridgeTrackArtistDisplay::Own { field } => Some(field),
        BridgeTrackArtistDisplay::AlbumArtist | BridgeTrackArtistDisplay::Empty => None,
    }
}

/// A button drawn as the value it holds until the pointer is over it, which opens the people
/// picker under itself. A track that takes the album's artists shows *Album artist*.
pub struct GpuiAlbumArtistField<S, H> {
    shown: BridgeTrackArtistDisplay,
    look: AlbumArtistFieldLook,
    services: PeoplePickerServices<S, H>,
    stack: Entity<Presentations>,
    on_edit: CreditsEditAction,
    /// Whether the field opens its picker.
    enabled: bool,
    focus: FocusHandle,
    anchor: AnchorBounds,
    /// The dropdown the field opened last, which its popover keeps while it is open.
    open: Option<(PresentationId, WeakEntity<GpuiPeoplePicker<S, H>>)>,
    _observe: [Subscription; 3],
}

/// How a field looks and what it shows while it names no artist.
#[derive(Clone, Copy)]
pub struct AlbumArtistFieldLook {
    pub placeholder: AlbumArtistPlaceholder,
    pub width: AlbumArtistFieldWidth,
    /// Its names in the secondary color, as in a release's identity.
    pub secondary: bool,
}

impl<S: PersonSources, H: ImageCore> GpuiAlbumArtistField<S, H> {
    /// `on_edit` changes the credits of the field, and `stack` holds the window's popovers.
    pub fn new(
        shown: BridgeTrackArtistDisplay,
        look: AlbumArtistFieldLook,
        services: PeoplePickerServices<S, H>,
        stack: Entity<Presentations>,
        on_edit: CreditsEditAction,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(&stack, |_, _, cx| cx.notify()),
            cx.observe(services.theme(), |_, _, cx| cx.notify()),
            cx.observe(services.strings(), |_, _, cx| cx.notify()),
        ];
        Self {
            shown,
            look,
            services,
            stack,
            on_edit,
            enabled: true,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            open: None,
            _observe: observe,
        }
    }

    /// A field that shows its artists and opens no picker, for credits that cannot change.
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// Turns the field off while the form takes no change.
    pub fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.enabled != enabled {
            self.enabled = enabled;
            cx.notify();
        }
    }

    /// Takes what the field shows after a change, which its open picker shows too.
    pub fn set_shown(&mut self, shown: BridgeTrackArtistDisplay, cx: &mut Context<Self>) {
        self.shown = shown;
        if let Some(picker) = self.open.as_ref().and_then(|(_, picker)| picker.upgrade()) {
            let field = own(&self.shown).cloned();
            picker.update(cx, |picker, cx| picker.set_field(field, cx));
        }
        cx.notify();
    }

    /// The field's press: sets whether the picker is open.
    fn set_picker_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.open.as_ref().map(|(id, _)| *id);
        if !self.stack.update(cx, |stack, cx| stack.set_open(shown, open, window, cx)) {
            return;
        }
        let field = own(&self.shown).cloned();
        let services = self.services.clone();
        let on_edit = self.on_edit.clone();
        let entry = Rc::new(Cell::new(None));
        let (closes, stack) = (entry.clone(), self.stack.clone());
        let on_close = Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
            let id = closes.get().expect("an open dropdown has its entry");
            stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
        });
        let alerts = self.stack.clone();
        let picker = cx.new(|cx| {
            GpuiPeoplePicker::new(field, services, alerts, on_edit, on_close, window, cx)
        });
        let request = PopoverRequest {
            anchor: self.anchor.get(),
            placement: PopoverPlacement::Centred,
            width: GpuiPickList::WIDTH,
            flush: true,
            content: picker.clone().into(),
            focus: picker.read(cx).search_field().focus_handle(cx),
        };
        let id = self.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
        entry.set(id);
        self.open = id.map(|id| (id, picker.downgrade()));
        cx.notify();
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiAlbumArtistField<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme().read(cx).theme();
        let strings = self.services.strings().read(cx);
        let summary = ArtistAssignmentsSummary::new(own(&self.shown), strings);
        let is_open = self.open.as_ref().is_some_and(|(id, _)| self.stack.read(cx).is_open(*id));
        let tertiary = theme.color(GpuiThemeColor::TEXT_TERTIARY);
        let words = |words: String| {
            div().min_w_0().truncate().child(shown_text(SharedString::from(words), cx))
        };
        let chrome = FieldChrome::Inline
            .element(theme, self.enabled, is_open, false)
            .when(!self.enabled, |field| field.opacity(ThemeOpacity::OFF))
            .gap(ThemeSpace::INLINE)
            .min_w_0()
            .when(self.look.width == AlbumArtistFieldWidth::Column, |field| field.w_full())
            .text_color(theme.color(if self.look.secondary {
                GpuiThemeColor::TEXT_SECONDARY
            } else {
                GpuiThemeColor::TEXT_PRIMARY
            }));
        let (content, name) = match (&self.shown, &summary) {
            (BridgeTrackArtistDisplay::AlbumArtist, _) => {
                let shown = text!(strings, Localizable, "Album artist").into_owned();
                (chrome.child(words(shown.clone()).text_color(tertiary)), shown)
            }
            (_, None) => {
                let shown = self.look.placeholder.words(strings);
                (chrome.child(words(shown.clone()).text_color(tertiary)), shown)
            }
            (_, Some(summary)) => {
                let badge = summary.badge.as_ref().map(|badge| {
                    let chip = StatusChip {
                        label: badge.clone().into(),
                        tone: StatusTone::Accent,
                        icon: None,
                        solid: false,
                    };
                    div().flex_none().child(chip.element(theme, strings, cx))
                });
                let name = match &summary.badge {
                    Some(badge) => text!(
                        strings,
                        Localizable,
                        "album-artist-field.name",
                        &summary.names,
                        badge
                    )
                    .into_owned(),
                    None => summary.names.clone(),
                };
                (chrome.child(words(summary.names.clone())).children(badge), name)
            }
        };
        let control =
            Control::new("album-artist-field", name.clone(), &self.focus).enabled(self.enabled);
        let view = control.element(content, Role::Button, theme).aria_expanded(is_open);
        let field = cx.entity().downgrade();
        let button = control.action(view, OnReturn::PassOn, move |window, cx| {
            field
                .update(cx, |field, cx| field.set_picker_open(!is_open, window, cx))
                .expect("the pressed field is shown");
        });
        let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
        semantics.label = Some(name);
        semantics.enabled = self.enabled;
        // The box reaches out by the room beside its words, which keeps them on the column's
        // edge.
        let direction = TextDirection::translated(self.services.strings().read(cx));
        let reaching = GpuiThemeTextStyle::BODY.styled_div(true).flex().min_w_0();
        direction.margin(reaching, -FieldChrome::INLINE_PULL, Pixels::ZERO).child(
            div()
                .relative()
                .flex()
                .min_w_0()
                .when(self.look.width == AlbumArtistFieldWidth::Column, |field| field.flex_1())
                .child(shot_button(button, semantics, &self.focus, cx))
                .child(self.anchor.record()),
        )
    }
}
