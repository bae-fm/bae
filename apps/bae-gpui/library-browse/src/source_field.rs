//! A field of the person editor whose value comes from a source, and the lines of the menu that
//! names it.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_discogs_data_notice,
    bridge_words::{bridge_musicbrainz_busy_line, SourceNamed, SourceNames},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgePersonSource,
};
use bae_gpui_bae_kit_services::{SourceMenuAnswer, SourceMenuLine};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiMenuItem, MenuDetail, MenuEntry};
use bae_gpui_components::{OpenWebPage, SelectableText};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window,
};

/// Which field of a person a source menu fills.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PersonField {
    Name,
    Bio,
    Links,
}

impl PersonField {
    pub(crate) fn label(self, strings: &Strings) -> SharedString {
        match self {
            Self::Name => text!(strings, Localizable, "Name"),
            Self::Bio => text!(strings, Localizable, "Bio"),
            Self::Links => text!(strings, Localizable, "Links"),
        }
        .into_owned()
        .into()
    }

    /// What a source with nothing for the field says in the field's menu.
    fn none(self, strings: &Strings) -> SharedString {
        match self {
            Self::Name => text!(strings, Person, "No name"),
            Self::Bio => text!(strings, Person, "No bio"),
            Self::Links => text!(strings, Person, "No links"),
        }
        .into_owned()
        .into()
    }

    /// The line a field's menu says about the sources core could not reach.
    fn offline(self, sources: &[BridgePersonSource], strings: &Strings) -> SharedString {
        let sources = sources.named(strings);
        match self {
            Self::Name => text!(
                strings,
                Person,
                "bae cannot reach %@ offline, so the name stays as it is.",
                sources
            ),
            Self::Bio => text!(
                strings,
                Person,
                "bae cannot reach %@ offline, so the bio stays as it is.",
                sources
            ),
            Self::Links => text!(
                strings,
                Person,
                "bae cannot reach %@ offline, so the links stay as they are.",
                sources
            ),
        }
        .into_owned()
        .into()
    }
}

/// Picks the value a source gives for the field.
pub type PickSource<V> = Rc<dyn Fn(BridgePersonSource, &V, &mut Window, &mut App)>;

/// The lines of the menu of a source field: a row for each source with its value under its name,
/// a source with nothing for the field or that needs a key off, one line that says a busy
/// MusicBrainz keeps the sources asking, one line that names the sources core could not reach,
/// last Discogs' data notice as a link that `open` opens while a row shows a value from Discogs.
/// The menu of a person who links no record is one line that says so, and the menu is a spinner
/// until core has answered (`answer` is none). `shown` words a value for its row, and `checked`
/// is the source the field's value came from.
pub fn source_menu_lines<V: Clone + 'static>(
    field: PersonField,
    answer: Option<SourceMenuAnswer<V>>,
    checked: Option<BridgePersonSource>,
    shown: impl Fn(&V) -> String,
    pick: PickSource<V>,
    open: OpenWebPage,
    strings: &Strings,
) -> Vec<MenuEntry> {
    let model = match answer {
        None => return vec![MenuEntry::Waiting],
        Some(SourceMenuAnswer::NoLinkedRecord) => {
            let line = text!(strings, Person, "No linked record").into_owned();
            return vec![MenuEntry::Note(line.into())];
        }
        Some(SourceMenuAnswer::Sources(model)) => model,
    };
    let mut entries: Vec<_> = model
        .rows
        .into_iter()
        .map(|row| {
            let source = row.source;
            let name = source.name(strings).into_owned();
            let (detail, value) = match row.line {
                SourceMenuLine::Asking => (MenuDetail::Reading, None),
                SourceMenuLine::Gives(value) => {
                    (MenuDetail::Text(shown(&value).into()), Some(value))
                }
                SourceMenuLine::Nothing => (MenuDetail::Text(field.none(strings)), None),
                SourceMenuLine::NeedsKey => {
                    let needs = text!(strings, Localizable, "Needs a key").into_owned();
                    (MenuDetail::Text(needs.into()), None)
                }
            };
            let gives = value.is_some();
            let pick = pick.clone();
            let mut item = GpuiMenuItem::new(name, move |window, cx| {
                // A row without a value is off.
                if let Some(value) = &value {
                    pick(source, value, window, cx);
                }
            })
            .enabled(gives)
            .checked(gives && checked == Some(source));
            item.detail = Some(detail);
            MenuEntry::Item(item)
        })
        .collect();
    if model.musicbrainz_busy {
        let busy = strings.message(&bridge_musicbrainz_busy_line()).into_owned();
        entries.push(MenuEntry::Note(busy.into()));
    }
    if let Some(unreachable) = model.unreachable {
        entries.push(MenuEntry::Note(field.offline(&unreachable, strings)));
    }
    if let Some(page) = model.discogs_page {
        let words = bridge_discogs_data_notice();
        let item = GpuiMenuItem::link(words, move |window, cx| open(page.clone(), window, cx));
        entries.extend([MenuEntry::Divider, MenuEntry::Item(item)]);
    }
    entries
}

/// A field of the person editor: its label, its value as text the person can't type into, and
/// the pop-up that names the source it came from.
#[derive(IntoElement)]
pub struct GpuiSourceField {
    pub id: ElementId,
    pub label: SharedString,
    pub value: SharedString,
    pub pop_up: AnyElement,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiSourceField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let value = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .when_some(GpuiThemeTextStyle::BODY.line_height, |value, height| {
                value.line_height(height)
            })
            .flex_1()
            .min_w_0()
            .pt(ThemeSpace::COMPACT)
            .child(SelectableText {
                id: self.id,
                text: self.value,
                cut: None,
                single_line: false,
                theme,
            });
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(self.label, cx)),
            )
            .child(
                div().flex().items_start().gap(ThemeSpace::GROUP).child(value).child(self.pop_up),
            )
    }
}
