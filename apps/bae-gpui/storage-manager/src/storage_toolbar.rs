use std::rc::Rc;

use bae_gpui_bae_kit::{
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle},
    BridgeStorageFilter,
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    shot_elements::shot_text,
    ButtonAction,
};
use bae_gpui_components::{
    GpuiIconButton, GpuiSearchField, GpuiSegmentedControl, IconButtonLook, SearchEvent,
    SearchFieldKind, Segment, TitledToolbar,
};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use gpui::{
    div, px, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::StorageBarLook;

/// What the toolbar's controls act on.
#[derive(Clone, PartialEq)]
pub enum StorageToolbarState {
    /// No library is open: each control shows its off state and does nothing.
    Unavailable,
    /// The open library's list: which storage it shows, what narrows it and whether the inspector
    /// shows beside it.
    Active { filter: BridgeStorageFilter, search: String, inspector: bool },
}

type ChooseFilter = Box<dyn Fn(BridgeStorageFilter, &mut Window, &mut App)>;
type Search = Box<dyn Fn(String, &mut Window, &mut App)>;
type ShowInspector = Box<dyn Fn(bool, &mut Window, &mut App)>;
type UnknownSegment = Box<dyn Fn(&str, &mut Window, &mut App)>;

/// What the person asks of the view that shows the toolbar.
pub struct StorageToolbarHandlers {
    pub choose_filter: ChooseFilter,
    pub search: Search,
    pub show_inspector: ShowInspector,
    /// Takes a segment of the control that names no filter, which is a bug.
    pub unknown_segment: UnknownSegment,
}

/// The segments of the filter control, each with the filter it chooses.
const SEGMENTS: [(&str, BridgeStorageFilter); 3] = [
    ("all", BridgeStorageFilter::All),
    ("local", BridgeStorageFilter::Local),
    ("cloud", BridgeStorageFilter::Remote),
];

impl StorageToolbarHandlers {
    /// Choose the filter of the chosen segment. A segment that names none keeps the filter.
    pub fn choose_segment(&self, segment: &str, window: &mut Window, cx: &mut App) {
        match SEGMENTS.iter().find(|(name, _)| *name == segment) {
            Some(&(_, filter)) => (self.choose_filter)(filter, window, cx),
            None => (self.unknown_segment)(segment, window, cx),
        }
    }
}

/// The Storage Manager window's toolbar: its title, the All / Local / Cloud control, the Filter
/// field and the Inspector button.
pub struct GpuiStorageToolbar {
    state: StorageToolbarState,
    handlers: Rc<StorageToolbarHandlers>,
    look: StorageBarLook,
    search: SearchField,
    inspector: FocusHandle,
    _observe: [Subscription; 2],
}

/// The Filter field and the subscription that hears it.
struct SearchField {
    field: Entity<GpuiSearchField>,
    _events: Subscription,
}

impl GpuiStorageToolbar {
    pub fn new(
        state: StorageToolbarState,
        handlers: Rc<StorageToolbarHandlers>,
        look: StorageBarLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // The field keeps the words and colours it is made with, so a change to either makes it
        // again.
        let observe = [
            cx.observe_in(&look.strings, window, |toolbar, _, window, cx| {
                toolbar.make_search(window, cx)
            }),
            cx.observe_in(&look.theme, window, |toolbar, _, window, cx| {
                toolbar.make_search(window, cx)
            }),
        ];
        let search = search_field(&handlers, &look, window, cx);
        let toolbar =
            Self { state, handlers, look, search, inspector: cx.focus_handle(), _observe: observe };
        toolbar.fill_search(window, cx);
        toolbar
    }

    /// Show what the controls act on now.
    pub fn show(
        &mut self,
        state: StorageToolbarState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state != state {
            self.state = state;
            self.fill_search(window, cx);
            cx.notify();
        }
    }

    fn make_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search = search_field(&self.handlers, &self.look, window, cx);
        self.fill_search(window, cx);
        cx.notify();
    }

    fn fill_search(&self, window: &mut Window, cx: &mut App) {
        let (enabled, text) = match &self.state {
            StorageToolbarState::Unavailable => (false, ""),
            StorageToolbarState::Active { search, .. } => (true, search.as_str()),
        };
        let editor = self.search.field.read(cx).editor().clone();
        editor.update(cx, |editor, cx| {
            editor.set_enabled(enabled, window, cx);
            if editor.text() != text {
                editor.set_text(text.to_owned(), window, cx);
            }
        });
    }

    /// The toolbar's parts, which the window lays out with its own buttons.
    pub fn toolbar(&self, window: &mut Window, cx: &mut App) -> TitledToolbar {
        let strings = self.look.strings.read(cx);
        let theme = self.look.theme.read(cx).theme();
        let direction = TextDirection::translated(strings);
        let (enabled, filter, inspector) = match &self.state {
            StorageToolbarState::Unavailable => (false, BridgeStorageFilter::All, false),
            StorageToolbarState::Active { filter, inspector, .. } => (true, *filter, *inspector),
        };
        let selected = SEGMENTS
            .iter()
            .find(|(_, segment)| *segment == filter)
            .map(|&(name, _)| SharedString::from(name));
        let labels: [SharedString; 3] = [
            text!(strings, Localizable, "All").into(),
            text!(strings, Localizable, "Local").into(),
            text!(strings, Localizable, "Cloud").into(),
        ];
        let title: SharedString = text!(strings, Localizable, "Storage Manager").into();
        let inspector_label = text!(strings, Localizable, "Inspector");

        let title = GpuiThemeTextStyle::HEADING
            .styled_div(true)
            .id("storage-title")
            .role(Role::Heading)
            .aria_label(title.clone())
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .whitespace_nowrap()
            .child(shot_text(title, cx))
            .into_any_element();
        let handlers = self.handlers.clone();
        let center = GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "storage-filter".into(),
                label: "".into(),
                selected,
                enabled,
                direction,
                theme,
            },
            segments: SEGMENTS
                .iter()
                .zip(labels)
                .map(|(&(name, _), label)| Segment { choice: Choice::new(name, label), icon: None })
                .collect(),
            fills_width: false,
        }
        .element(
            move |segment, window, cx| handlers.choose_segment(segment, window, cx),
            window,
            cx,
        );
        let handlers = self.handlers.clone();
        let button = GpuiIconButton {
            control: Control::new("storage-inspector", inspector_label, &self.inspector)
                .enabled(enabled),
            icon: "right_panel_open.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            look: IconButtonLook::Hover { active: inspector, faint: false },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| (handlers.show_inspector)(!inspector, window, cx),
            cx,
        );
        let controls = direction
            .row(div())
            .items_center()
            .child(self.search.field.clone())
            .child(div().w(px(36.)).flex().flex_none().justify_center().child(button))
            .into_any_element();
        TitledToolbar { title, center, controls }
    }
}

fn search_field(
    handlers: &Rc<StorageToolbarHandlers>,
    look: &StorageBarLook,
    window: &mut Window,
    cx: &mut App,
) -> SearchField {
    let strings = look.strings.read(cx);
    let label: SharedString = text!(strings, Localizable, "Filter").into();
    let direction = TextDirection::translated(strings);
    let options = EditorOptions {
        id: "storage-search".into(),
        label: label.clone(),
        placeholder: label,
        input: InputKind::Text,
    };
    let theme = look.theme.read(cx).theme();
    let field = cx.new(|cx| {
        GpuiSearchField::new(
            SearchFieldKind::Filter,
            options,
            String::new(),
            theme,
            direction,
            window,
            cx,
        )
    });
    let typed = handlers.clone();
    // The window hears the field, so that `search` runs outside the toolbar's own update and can
    // show the toolbar the new text.
    let events = window.subscribe(&field, cx, move |_, event, window, cx| match event {
        SearchEvent::Edited(text) => (typed.search)(text.clone(), window, cx),
        SearchEvent::Escaped => window.blur(cx),
    });
    SearchField { field, _events: events }
}
