//! The folder an import pane is about.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeTriageTab,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    focus::kept_focus,
    shot_elements::{shot_button, Role as ShotRole, Semantics},
    ButtonAction, StatusChip, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook, LineCut, SelectableText};
use bae_gpui_services::file_manager::FileManagerError;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, IntoElement, ParentElement, Role,
    SharedString, Styled, Task, Window,
};

/// What shows a folder in the file manager: `show_in_file_manager` with the app's bug reporter,
/// outside tests.
pub type ShowFolder =
    Rc<dyn Fn(Vec<u8>, &mut Window, &mut App) -> Task<Result<(), FileManagerError>>>;

/// Asks which folders a line's button shows, as coven's bytes for each path; `None` when they
/// can't be listed, which the asker has told the person.
pub type FolderPaths = Rc<dyn Fn(&mut App) -> Task<Option<Vec<Vec<u8>>>>>;

/// What hears why a folder didn't show.
pub type ReportFileManagerError = Rc<dyn Fn(FileManagerError, &mut Window, &mut App)>;

/// The queue tab the folder is on, which goes there, a button that shows the folder in the file
/// manager, and its selectable name.
pub struct GpuiImportFolderLine {
    pub id: ElementId,
    /// The tab the queue places the folder on. None for a folder the queue doesn't hold.
    pub tab: Option<BridgeTriageTab>,
    pub folder_name: SharedString,
    /// The folders the button shows, asked for as it is pressed.
    pub folder_paths: FolderPaths,
    pub navigate: WindowAction,
    pub show_folder: ShowFolder,
    pub report: ReportFileManagerError,
    pub theme: GpuiTheme,
}

impl GpuiImportFolderLine {
    pub fn label(tab: BridgeTriageTab, strings: &Strings) -> Cow<'static, str> {
        match tab {
            BridgeTriageTab::Pending => text!(strings, Localizable, "Found"),
            BridgeTriageTab::Done => text!(strings, Localizable, "Imported"),
            BridgeTriageTab::Skipped => text!(strings, Localizable, "Skipped"),
        }
    }

    pub fn element(self, strings: &Strings, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = self.theme;
        let direction = TextDirection::translated(strings);
        let placement = self.tab.map(|tab| {
            let focus = kept_focus((self.id.clone(), "tab"), window, cx);
            let label: SharedString = Self::label(tab, strings).into_owned().into();
            let chip = StatusChip {
                label: label.clone(),
                tone: StatusTone::Accent,
                icon: None,
                solid: false,
            }
            .element(theme, strings, cx);
            let control = Control::new((self.id.clone(), "tab"), label.clone(), &focus);
            let view = control.element(
                div().flex_none().rounded(ThemeRadius::CONTROL).child(chip),
                Role::Button,
                theme,
            );
            let navigate = self.navigate.clone();
            let button =
                control.action(view, OnReturn::PassOn, move |window, cx| navigate(window, cx));
            let mut semantics = Semantics::new(ShotRole::Button, "Button");
            semantics.label = Some(label.into());
            let chevron = symbol(
                direction.forward_symbol(),
                GpuiThemeIcon::SMALL.symbol_size(),
                theme.color(GpuiThemeColor::TEXT_TERTIARY),
            );
            [shot_button(button, semantics, &focus, cx), chevron.into_any_element()]
        });
        let focus = kept_focus((self.id.clone(), "show"), window, cx);
        let show_label: SharedString =
            text!(strings, Core, "ui.gpui.file_manager.show_folder").into_owned().into();
        let (folder_paths, show_folder, report) =
            (self.folder_paths, self.show_folder, self.report);
        // The show in flight, which a new press replaces and the line's end drops.
        let showing =
            window.use_keyed_state((self.id.clone(), "showing"), cx, |_, _| None::<Task<()>>);
        let show = GpuiIconButton {
            control: Control::new((self.id.clone(), "show"), show_label, &focus),
            icon: "folder.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Small,
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                let asked = folder_paths(cx);
                let (show_folder, report) = (show_folder.clone(), report.clone());
                let task = window.spawn(cx, async move |cx| {
                    let Some(paths) = asked.await else { return };
                    let shows = cx.update(|window, cx| {
                        let show = |path| show_folder(path, window, cx);
                        paths.into_iter().map(show).collect::<Vec<_>>()
                    });
                    let shows = match shows {
                        Ok(shows) => shows,
                        Err(closed) => {
                            tracing::debug!("No window to show a folder from: {closed}");
                            return;
                        }
                    };
                    for shown in shows {
                        if let Err(error) = shown.await {
                            // A closed window has no one left to tell.
                            if let Err(closed) = cx.update(|window, cx| report(error, window, cx)) {
                                tracing::debug!("No window to say {error:?} in: {closed}");
                            }
                        }
                    }
                });
                showing.update(cx, |showing, _| *showing = Some(task));
            },
            cx,
        );
        let name = GpuiThemeTextStyle::HEADING
            .styled_div(true)
            .min_w_0()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(SelectableText {
                id: (self.id.clone(), "name").into(),
                text: self.folder_name,
                cut: Some(LineCut::FileName),
                single_line: true,
                theme,
            });
        div()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .flex()
            .when_some(placement, |line, placement| line.children(placement))
            .child(show)
            .child(name)
            .into_any_element()
    }
}
