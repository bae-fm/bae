//! A folder that looked like a release but failed validation, drawn the way a Found row is: its
//! own cover, what its tags call the release, or its folder's name when they name none, and
//! under that why bae cannot import it.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{ThemeOpacity, ThemeSpace},
    BridgeInvalidCandidate,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore};
use bae_gpui_bae_kit_views::{
    control::help_tip, focus::kept_focus, spoken_row_name, AnchorBounds, ContextMenu, GpuiMenuItem,
    MenuEntry, MenuLines,
};
use bae_gpui_release_editing::{
    GpuiImportReleaseSummary, ImportReleaseSummary, ImportReleaseSummaryStyle,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    import_list_row_layout::{ImportFolderNameLine, ImportListRowLayout, ImportRowStateText},
    ImportCandidateTableLayout, ImportListEntryActions, ImportListRowEnvironment,
};

pub struct InvalidCandidateRow {
    pub id: ElementId,
    pub invalid: BridgeInvalidCandidate,
    pub selected: bool,
}

impl InvalidCandidateRow {
    pub fn element<H: ImageCore>(
        self,
        environment: &ImportListRowEnvironment<H>,
        actions: &ImportListEntryActions,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = environment.theme.read(cx).theme();
        let Self { id, invalid, selected } = self;
        let focus = kept_focus(id.clone(), window, cx);
        let anchor = window
            .use_keyed_state((id.clone(), "anchor"), cx, |_, _| AnchorBounds::default())
            .read(cx)
            .clone();
        let source = invalid.cover.clone().map(ImageContent::from);
        let cover = environment.cover((id.clone(), "cover"), source, theme, window, cx);
        let strings = environment.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let reason: SharedString = invalid.reason.text(strings).into();
        let release =
            invalid.tags.as_ref().map(|tags| ImportReleaseSummary::from_tags(tags, strings));
        let spoken = {
            let title: SharedString = release
                .as_ref()
                .and_then(|release| release.title.clone())
                .unwrap_or_else(|| invalid.source_folder_name.clone())
                .into();
            let artist: Option<SharedString> =
                release.as_ref().and_then(|release| release.artist.clone()).map(Into::into);
            spoken_row_name([Some(&title), artist.as_ref(), Some(&reason)], strings)
        };
        let heading = match release {
            Some(summary) => GpuiImportReleaseSummary {
                id: (id.clone(), "summary").into(),
                summary,
                style: ImportReleaseSummaryStyle::Sidebar,
                title_accessory: None,
                theme,
            }
            .element(strings, cx),
            None => ImportFolderNameLine {
                folder_name: invalid.source_folder_name.clone().into(),
                theme,
            }
            .element(direction, cx)
            .into_any_element(),
        };
        let meta = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(heading)
            .child(ImportRowStateText { text: reason.clone(), theme }.element(cx))
            .into_any_element();
        let row = ImportListRowLayout { cover, meta, trailing: None, grouped: false }
            .element(theme, direction)
            .h(ImportCandidateTableLayout::height_for_invalid(&invalid))
            .when(selected, |row| row.bg(theme.accent().opacity(ThemeOpacity::TINT)))
            .child(anchor.record())
            .id(id)
            .track_focus(&focus)
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(selected)
            .tooltip(help_tip(reason, theme));
        let entries = menu_entries(&invalid, actions, strings);
        ContextMenu { stack: environment.menus.clone(), focus, anchor, entries }
            .attach(row)
            .into_any_element()
    }
}

/// The row's menu: the folder in the file manager and, for folders a grouping reads as one, their
/// separation, which an unreadable combined folder has no other way to.
fn menu_entries(
    invalid: &BridgeInvalidCandidate,
    actions: &ImportListEntryActions,
    strings: &Strings,
) -> MenuLines {
    let show_title = text!(strings, Core, "ui.gpui.file_manager.show_folder").into_owned();
    let separate_title = text!(strings, Localizable, "Keep as separate releases").into_owned();
    let (folder, show) = (invalid.folder_path.clone(), actions.show_folder.clone());
    let (key, separate, separable) =
        (invalid.candidate_key.clone(), actions.separate.clone(), invalid.separable);
    Rc::new(move |_| {
        let (folder, show) = (folder.clone(), show.clone());
        let mut entries =
            vec![MenuEntry::Item(GpuiMenuItem::new(show_title.clone(), move |window, cx| {
                show(&folder, window, cx)
            }))];
        if separable {
            let (key, separate) = (key.clone(), separate.clone());
            entries.push(MenuEntry::Item(GpuiMenuItem::new(
                separate_title.clone(),
                move |window, cx| separate(&key, window, cx),
            )));
        }
        entries
    })
}
