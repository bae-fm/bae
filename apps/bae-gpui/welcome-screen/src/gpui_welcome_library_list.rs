use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_reset_words,
    bridge_words::{LibraryStateWords, StatusTone, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSize, ThemeSpace},
    BridgeLibrary, BridgeLibraryState,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, progress_indicator, shot_elements::shown_text,
    AnchorBounds, ButtonAction, ButtonKind, ButtonSize, ButtonTone, ContextMenu, GpuiButton,
    GpuiMenuItem, GpuiRow, MenuEntry, MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest,
    NoticeButtons, NoticeLook, NoticeRow, Presentations, RowPress, RowPressKind, RowText,
};
use bae_gpui_components::{
    BoxRow, GpuiBox, GpuiMoreMenu, GpuiProgressContainer, GpuiSheetFooter, MoreMenuLook,
};
use bae_gpui_services::{library_removal_confirmation::RemovalEnding, load_error::LoadError};
use gpui::{
    div, AnyElement, App, ElementId, Entity, FocusHandle, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};

use crate::{
    failure_notice::load_error_notice, gpui_welcome_home::COLUMN_WIDTH, WelcomeChoice,
    WelcomeChoose,
};

/// What a library's row shows of the removal that runs on it, or of the count before it.
#[derive(Clone)]
pub struct RowRemoval {
    /// The step it is on, in words.
    pub line: Entity<GpuiProgressContainer>,
    /// The ring of how far that step has got.
    pub ring: Entity<GpuiProgressContainer>,
}

/// The libraries on this computer in a box of rows: a click opens one, and its ⋯ menu, or a right
/// click, holds what finishes a removal that stopped partway, then Details for one that opens,
/// then Remove, or Delete for one that never synced. Under the box, Add library… creates one, or
/// opens the code screen to scan a code or enter one.
#[derive(IntoElement)]
pub struct GpuiWelcomeLibraryList {
    pub libraries: Vec<BridgeLibrary>,
    /// A failed open of one of `libraries`, shown joined under its row.
    pub open_failure: Option<LoadError>,
    /// The library of an unfinished join or restore this computer can't read, which shows after
    /// the libraries.
    pub unreadable_installation: Option<String>,
    /// The library whose removal or its count runs, and what its row shows of it.
    pub running: Option<(String, RowRemoval)>,
    /// Whether a removal runs, which turns the other rows off.
    pub disabled: bool,
    /// The library that is open, whose row offers no removal.
    pub open_library: Option<String>,
    pub choose: WelcomeChoose,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeLibraryList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut rows = Vec::with_capacity(self.libraries.len());
        for library in &self.libraries {
            rows.push(BoxRow::Control(self.row(library, window, cx)));
            let failure = self
                .open_failure
                .as_ref()
                .filter(|failure| failure.failed_open() == Some(library.id.as_str()));
            if let Some(failure) = failure {
                let look = NoticeLook::Filled(NoticeRow {
                    buttons: NoticeButtons::Below,
                    ..Default::default()
                });
                let notice = load_error_notice(
                    failure,
                    look,
                    &self.choose,
                    &self.stack,
                    self.theme,
                    &self.strings,
                    window,
                    cx,
                );
                if let Some(notice) = notice {
                    rows.push(BoxRow::JoinedNotice(notice));
                }
            }
        }
        if let Some(library_id) = &self.unreadable_installation {
            rows.push(BoxRow::Row(Box::new(self.unreadable_row(library_id, window, cx))));
        }
        let footer =
            GpuiSheetFooter { leading: Vec::new(), trailing: vec![self.add_library(window, cx)] };
        let strings = self.strings.read(cx);
        let heading = text!(strings, Localizable, "Your libraries").into_owned();
        let list = GpuiBox { rows, empty: None }.element(self.theme, strings, window, cx);
        div()
            .w_full()
            .max_w(COLUMN_WIDTH)
            // The space above a section.
            .pt(ThemeSpace::GROUP + ThemeSpace::LINE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .px(ThemeSpace::INLINE)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(heading, cx)),
            )
            .child(list)
            .child(footer)
    }
}

impl GpuiWelcomeLibraryList {
    fn row(&self, library: &BridgeLibrary, window: &mut Window, cx: &mut App) -> AnyElement {
        let running = self
            .running
            .as_ref()
            .filter(|(library_id, _)| *library_id == library.id)
            .map(|(_, removal)| removal.clone());
        // The row that runs keeps its look.
        let enabled = !self.disabled || running.is_some();
        let strings = self.strings.read(cx);
        let title = library.title(strings).into_owned();
        let line = library.state_line(strings).map(|line| line.into_owned());
        let loading = SharedString::from(text!(strings, Controls, "Loading"));
        let unreadable = matches!(library.state, BridgeLibraryState::Unreadable { .. });
        let more_id = row_id("library-more", &library.id);
        let more_focus = kept_focus(more_id.clone(), window, cx);
        let anchor = window
            .use_keyed_state(row_id("library-row", &library.id), cx, |_, _| AnchorBounds::default())
            .read(cx)
            .clone();
        let press = (library.is_openable() && running.is_none()).then(|| {
            let id = row_id("open-library", &library.id);
            let focus = kept_focus(id.clone(), window, cx);
            let (choose, library_id) = (self.choose.clone(), library.id.clone());
            RowPress {
                kind: RowPressKind::Label { shows_chevron: false },
                id,
                focus,
                perform: Rc::new(move |window, cx| {
                    choose(WelcomeChoice::Open(library_id.clone()), window, cx)
                }),
            }
        });
        let menu_focus = press.as_ref().map_or_else(|| more_focus.clone(), |p| p.focus.clone());
        // The details hang off the ⋯.
        let more_anchor = window
            .use_keyed_state(row_id("library-more-anchor", &library.id), cx, |_, _| {
                AnchorBounds::default()
            })
            .read(cx)
            .clone();
        let entries = self.menu_entries(library, &more_anchor);
        let is_open = self.is_open(library);
        let control = if let Some(removal) = &running {
            let ring =
                div().size(ThemeSize::HIT_TARGET).flex().items_center().justify_center().child(
                    progress_indicator(
                        row_id("library-ring", &library.id),
                        loading,
                        None,
                        removal.ring.clone(),
                        cx,
                    ),
                );
            Some(ring.into_any_element())
        } else if matches!(library.state, BridgeLibraryState::NameUnreadable) {
            (!is_open).then(|| self.remove_button(library, window, cx))
        } else {
            let more = self.more_menu(more_id, more_focus, entries.clone(), enabled, cx);
            Some(div().relative().child(more).child(more_anchor.record()).into_any_element())
        };
        let note = running.is_none().then_some(line.clone()).flatten();
        let row = GpuiRow {
            note: note.map(|line| RowText {
                text: line.into(),
                tone: unreadable.then_some(StatusTone::Danger),
            }),
            note_view: running.map(|removal| removal.line.into_any_element()),
            strong: true,
            enabled,
            press,
            controls: control.into_iter().collect(),
            ..GpuiRow::new(title)
        };
        let view = div()
            .relative()
            .w_full()
            .child(row.element(self.theme, self.strings.read(cx), cx))
            .child(anchor.record());
        if !enabled {
            return view.into_any_element();
        }
        let menu = ContextMenu { stack: self.stack.clone(), focus: menu_focus, anchor, entries };
        menu.attach(view).into_any_element()
    }

    /// Whether `library` is the one that is open.
    fn is_open(&self, library: &BridgeLibrary) -> bool {
        self.open_library.as_deref() == Some(library.id.as_str())
    }

    /// The row's menu: what finishes a removal that stopped partway, Details for a library that
    /// opens, then its removal, which the open library has none of.
    fn menu_entries(&self, library: &BridgeLibrary, anchor: &AnchorBounds) -> MenuLines {
        let is_open = self.is_open(library);
        let (library, anchor) = (library.clone(), anchor.clone());
        let (choose, strings) = (self.choose.clone(), self.strings.clone());
        Rc::new(move |cx| {
            let strings = strings.read(cx);
            let item = |title: String, choice: Rc<dyn Fn() -> WelcomeChoice>| {
                let choose = choose.clone();
                MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                    choose(choice(), window, cx)
                }))
            };
            let mut entries = Vec::new();
            match library.state {
                BridgeLibraryState::DeletionUnfinished { .. } => {
                    let title = text!(strings, Localizable, "Finish removing").into_owned();
                    let library = library.clone();
                    entries.push(item(
                        title,
                        Rc::new(move || WelcomeChoice::FinishDeletion(library.clone())),
                    ));
                }
                BridgeLibraryState::Openable { .. } => {
                    let title = text!(strings, Localizable, "Details…").into_owned();
                    let (library, anchor) = (library.clone(), anchor.clone());
                    entries.push(item(
                        title,
                        Rc::new(move || WelcomeChoice::Details {
                            library: library.clone(),
                            anchor: anchor.get(),
                        }),
                    ));
                }
                BridgeLibraryState::ResetUnfinished { ref from, .. } => {
                    let title = strings.message(&bridge_reset_words(from.clone()).finish);
                    let id = library.id.clone();
                    entries.push(item(
                        title.into_owned(),
                        // Opening the library finishes its reset.
                        Rc::new(move || WelcomeChoice::Open(id.clone())),
                    ));
                }
                BridgeLibraryState::RestoreUnfinished { .. } => {
                    let title = text!(strings, Localizable, "Finish restoring").into_owned();
                    let id = library.id.clone();
                    // Opening the library finishes its restore.
                    entries.push(item(title, Rc::new(move || WelcomeChoice::Open(id.clone()))));
                }
                BridgeLibraryState::Unreadable { .. } | BridgeLibraryState::NameUnreadable => {}
            }
            if !is_open {
                let title = RemovalEnding::of(&library).menu_item(strings);
                let library = library.clone();
                entries.push(item(title, Rc::new(move || WelcomeChoice::Remove(library.clone()))));
            }
            entries
        })
    }

    fn more_menu(
        &self,
        id: ElementId,
        focus: FocusHandle,
        entries: MenuLines,
        enabled: bool,
        cx: &App,
    ) -> AnyElement {
        let strings = self.strings.read(cx);
        let label = text!(strings, Localizable, "More").into_owned();
        GpuiMoreMenu {
            control: Control::new(id, label, &focus).enabled(enabled),
            look: MoreMenuLook::Plain,
            concealed: false,
            entries,
            stack: self.stack.clone(),
            theme: self.theme,
        }
        .into_any_element()
    }

    /// Remove… at the row's end, in place of the ⋯ menu, for a library whose name can't be read:
    /// removing is all it offers.
    fn remove_button(
        &self,
        library: &BridgeLibrary,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let label = RemovalEnding::of(library).menu_item(self.strings.read(cx));
        let id = row_id("library-remove", &library.id);
        let focus = kept_focus(id.clone(), window, cx);
        let (choose, library) = (self.choose.clone(), library.clone());
        let look =
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Destructive);
        look.element(
            Control::new(id, label, &focus).enabled(!self.disabled),
            self.theme,
            ButtonAction::Press,
            move |window, cx| choose(WelcomeChoice::Remove(library.clone()), window, cx),
            cx,
        )
    }

    fn add_library(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let label = text!(self.strings.read(cx), Localizable, "Add library…").into_owned();
        let id = ElementId::from("welcome-add-library");
        let focus = kept_focus(id.clone(), window, cx);
        let opener = MenuOpener::of(&id, &self.stack, window, cx);
        let expanded = opener.is_open();
        let record = opener.anchor().record();
        let (choose, strings) = (self.choose.clone(), self.strings.clone());
        let button =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(id, label, &focus).enabled(!self.disabled),
                    self.theme,
                    ButtonAction::Menu { expanded },
                    move |window, cx| {
                        let entries = add_library_entries(&choose, strings.read(cx));
                        opener.press(
                            |button, _| MenuRequest {
                                entries,
                                kind: MenuKind::Menu,
                                placement: MenuPlacement::UnderTrailing(button),
                                highlighted: None,
                            },
                            window,
                            cx,
                        );
                    },
                    cx,
                );
        div().relative().child(button).child(record).into_any_element()
    }

    fn unreadable_row(&self, library_id: &str, window: &mut Window, cx: &mut App) -> GpuiRow {
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Unfinished join that cannot be read").into_owned();
        let label = text!(strings, Localizable, "Discard…").into_owned();
        let focus = kept_focus("welcome-discard", window, cx);
        let choose = self.choose.clone();
        let discard =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("welcome-discard", label, &focus).enabled(!self.disabled),
                    self.theme,
                    ButtonAction::Press,
                    move |window, cx| choose(WelcomeChoice::DiscardInstallation, window, cx),
                    cx,
                );
        GpuiRow {
            note: Some(RowText { text: library_id.to_owned().into(), tone: None }),
            strong: true,
            enabled: !self.disabled,
            controls: vec![discard],
            ..GpuiRow::new(title)
        }
    }
}

/// The id of a row's control, unique to the library.
fn row_id(name: &'static str, library_id: &str) -> ElementId {
    ElementId::from((ElementId::from(name), library_id.to_owned()))
}

/// The Add library… menu's items.
fn add_library_entries(choose: &WelcomeChoose, strings: &Strings) -> Vec<MenuEntry> {
    [
        (text!(strings, Localizable, "Create new library…").into_owned(), WelcomeChoice::Create),
        (text!(strings, Localizable, "Scan code…").into_owned(), WelcomeChoice::ScanCode),
        (text!(strings, Localizable, "Enter code…").into_owned(), WelcomeChoice::EnterCode),
    ]
    .into_iter()
    .map(|(title, choice)| {
        let choose = choose.clone();
        MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
            choose(choice.clone(), window, cx)
        }))
    })
    .collect()
}
