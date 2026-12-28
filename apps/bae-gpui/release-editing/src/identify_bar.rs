//! The bar of identify entries over a release's draft.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, progress_indicator, shot_elements::shown_text,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiMenuItem, MenuEntry,
    MenuLines, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiMoreMenu, MoreMenuLook};
use gpui::{
    div, AnyElement, AnyView, App, ElementId, Entity, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window,
};

use crate::GpuiImportDestination;

/// A command of the Metadata menu, which replaces the draft's metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReleaseMetadataCommand {
    /// Replace the values with what the release's own files say.
    ResetToFileMetadata,
    ClearMetadata,
}

impl ReleaseMetadataCommand {
    const ALL: [Self; 2] = [Self::ResetToFileMetadata, Self::ClearMetadata];

    pub fn title(self, strings: &Strings) -> SharedString {
        match self {
            Self::ResetToFileMetadata => {
                text!(strings, Localizable, "Reset to file metadata")
            }
            Self::ClearMetadata => text!(strings, Localizable, "Clear metadata"),
        }
        .into_owned()
        .into()
    }
}

/// What an import's end of the bar offers.
pub struct ImportCommit {
    /// How many tracks of the draft nobody has named. The bar states it and Import stays on.
    pub untitled_tracks: u32,
    /// Left out by a library with no cloud storage.
    pub destination: Option<GpuiImportDestination>,
    /// None while the draft is blank, which leaves nothing to import.
    pub action: Option<ImportAction>,
}

pub struct ImportAction {
    /// The last attempt failed, so the button says *Retry import*.
    pub retry: bool,
    /// Off while the release takes no change.
    pub enabled: bool,
    pub import: WindowAction,
}

/// What picking a command of the Metadata menu runs.
pub type MetadataAction = Rc<dyn Fn(ReleaseMetadataCommand, &mut Window, &mut App)>;

/// What a saved release's end of the bar offers.
#[derive(Clone)]
pub struct ReleaseSave {
    /// Whether the form differs from the saved release. Cancel is off until it does.
    pub changed: bool,
    pub cancel: WindowAction,
    pub save: WindowAction,
}

impl ReleaseSave {
    /// Whether *Cancel* is on, where `takes_input` says whether the form takes input now.
    pub(crate) fn offers_cancel(&self, takes_input: bool) -> bool {
        self.changed && takes_input
    }
}

/// The group at the bar's end.
pub enum IdentifyBarEnd {
    Import(ImportCommit),
    /// `enabled` while the form takes input: both buttons are off while a command on it runs,
    /// and while the editor takes no change.
    Save {
        save: ReleaseSave,
        enabled: bool,
    },
}

/// What a save shows before the buttons while it measures the release's audio.
pub struct BarWait {
    /// The ring that fills as the save measures.
    pub ring: AnyView,
    /// The line beside the ring while the save reads audio files first.
    pub words: Option<SharedString>,
}

/// The *Identify* label, Automatic and Search, the Metadata menu, and at the end what commits the
/// draft. The end group goes to a second line when the pane has no room for it beside the
/// identify group.
pub struct GpuiIdentifyBar {
    pub id: ElementId,
    /// Whether the identify controls take input, which a read or save in flight stops.
    pub identify_enabled: bool,
    /// What a save shows while it measures audio. The end group's buttons are off until the
    /// save ends.
    pub wait: Option<BarWait>,
    pub automatic: WindowAction,
    pub search: WindowAction,
    /// Runs the command the Metadata menu picks.
    pub metadata: MetadataAction,
    pub stack: Entity<Presentations>,
    pub end: IdentifyBarEnd,
    pub theme: GpuiTheme,
}

impl GpuiIdentifyBar {
    pub fn element(self, strings: &Strings, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self { id, identify_enabled, wait, automatic, search, metadata, stack, end, theme } =
            self;
        let direction = TextDirection::translated(strings);
        let button = Buttons { bar: id.clone(), theme };
        let menu_id: ElementId = (id.clone(), "metadata").into();
        let menu_focus = kept_focus(menu_id.clone(), window, cx);
        let menu_label = text!(strings, Localizable, "Metadata").into_owned();
        let commands = ReleaseMetadataCommand::ALL.map(|command| (command, command.title(strings)));
        let entries: MenuLines = Rc::new(move |_| {
            commands
                .iter()
                .map(|(command, title)| {
                    let (command, metadata) = (*command, metadata.clone());
                    MenuEntry::Item(GpuiMenuItem::new(title.clone(), move |window, cx| {
                        metadata(command, window, cx)
                    }))
                })
                .collect()
        });
        let identify = div()
            .flex_none()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .flex()
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(text!(strings, Localizable, "Identify").into_owned(), cx)),
            )
            .child(button.element(
                Push {
                    name: "automatic",
                    label: text!(strings, Localizable, "Automatic").into_owned(),
                    kind: ButtonKind::Secondary,
                    enabled: identify_enabled,
                    press: automatic,
                },
                window,
                cx,
            ))
            .child(button.element(
                Push {
                    name: "search",
                    label: text!(strings, Localizable, "Search").into_owned(),
                    kind: ButtonKind::Secondary,
                    enabled: identify_enabled,
                    press: search,
                },
                window,
                cx,
            ))
            .child(
                GpuiMoreMenu {
                    control: Control::new(menu_id, menu_label, &menu_focus)
                        .enabled(identify_enabled),
                    look: MoreMenuLook::Push,
                    concealed: false,
                    entries,
                    stack,
                    theme,
                }
                .render(window, cx),
            );

        let idle = wait.is_none();
        // The wait stands further from the buttons than they stand from each other.
        let wait = wait.map(|BarWait { ring, words }| {
            let name = words
                .clone()
                .unwrap_or_else(|| text!(strings, Localizable, "Saving").into_owned().into());
            let words = words.map(|words| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .min_w_0()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(words, cx))
            });
            direction
                .margin(div(), Pixels::ZERO, ThemeSpace::INLINE)
                .flex()
                .items_center()
                .gap(ThemeSpace::RELATED)
                .child(progress_indicator((id.clone(), "wait"), name, None, ring, cx))
                .children(words)
        });
        let trailing = direction
            .margin_leading_auto(div().flex_none().items_center().gap(ThemeSpace::RELATED).flex());
        let trailing = match end {
            IdentifyBarEnd::Import(commit) => {
                let untitled = (commit.untitled_tracks > 0).then(|| {
                    let line =
                        text!(strings, Core, "ui.import.commit.unanswered", commit.untitled_tracks);
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::WARNING))
                        .child(shown_text(line.into_owned(), cx))
                });
                let destination =
                    commit.destination.map(|destination| destination.element(theme, strings));
                let action = commit.action.map(|action| {
                    let label = if action.retry {
                        text!(strings, Localizable, "Retry import")
                    } else {
                        text!(strings, Localizable, "Import")
                    };
                    button.element(
                        Push {
                            name: "import",
                            label: label.into_owned(),
                            kind: ButtonKind::Primary,
                            enabled: idle && action.enabled,
                            press: action.import,
                        },
                        window,
                        cx,
                    )
                });
                trailing.children(untitled).children(destination).children(wait).children(action)
            }
            IdentifyBarEnd::Save { save, enabled } => trailing
                .children(wait)
                .child(button.element(
                    Push {
                        name: "cancel",
                        label: text!(strings, Localizable, "Cancel").into_owned(),
                        kind: ButtonKind::Secondary,
                        enabled: save.offers_cancel(idle && enabled),
                        press: save.cancel,
                    },
                    window,
                    cx,
                ))
                .child(button.element(
                    Push {
                        name: "save",
                        label: text!(strings, Localizable, "Save").into_owned(),
                        kind: ButtonKind::Primary,
                        enabled: idle && enabled,
                        press: save.save,
                    },
                    window,
                    cx,
                )),
        };
        div()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .flex()
            .child(identify)
            .child(trailing)
            .into_any_element()
    }
}

/// One push button of the bar.
struct Push {
    name: &'static str,
    label: String,
    kind: ButtonKind,
    enabled: bool,
    press: WindowAction,
}

/// The bar's push buttons, each with a focus of its own.
struct Buttons {
    bar: ElementId,
    theme: GpuiTheme,
}

impl Buttons {
    fn element(&self, push: Push, window: &mut Window, cx: &mut App) -> AnyElement {
        let Push { name, label, kind, enabled, press } = push;
        let id: ElementId = (self.bar.clone(), name).into();
        let focus = kept_focus(id.clone(), window, cx);
        GpuiButton::new(kind, ButtonSize::Regular, ButtonTone::Inherited).element(
            Control::new(id, label, &focus).enabled(enabled),
            self.theme,
            ButtonAction::Press,
            move |window, cx| press(window, cx),
            cx,
        )
    }
}
