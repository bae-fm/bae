//! The menu that binds some of a CUE sheet's FILE lines to audio files: one line's choices, or a
//! submenu for each of several.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    unless_released::UpdateUnlessReleased,
    BridgeError, BridgeSheetBindingOption, BridgeSheetLine, BridgeSheetLineChoices,
    BridgeSheetLineOptions, BridgeSheetLines,
};
use bae_gpui_bae_kit_views::{
    GpuiMenuItem, MenuEntry, MenuSubmenu, PresentationId, Presentations, SubmenuOpened,
};
use gpui::{App, Context, Entity, Subscription, WeakEntity, Window};

use crate::{
    import_mapping_actions::{SheetCaptionActions, SheetLineSource, TakeSheetLineAnswer},
    import_sheet_binding_menu::{line_choices, BindLine},
};

/// The FILE lines that one menu of a caption binds.
#[derive(Clone)]
pub(crate) struct MenuSheetLines {
    pub(crate) sheet_id: String,
    pub(crate) lines: BridgeSheetLines,
    pub(crate) actions: SheetCaptionActions,
}

/// What a line's menu lists.
enum Choices {
    Reading,
    /// The read failed, with why where core said it.
    Unread(Option<DisplayError>),
    Read(Vec<BridgeSheetBindingOption>),
}

/// The line whose choices the open menu lists, by its text, and what the read of them has
/// returned.
struct Listed {
    line: String,
    choices: Choices,
}

struct OpenMenu {
    id: PresentationId,
    lines: MenuSheetLines,
    listed: Option<Listed>,
}

/// A caption's open menu of FILE lines. The menu asks for the choices of an import candidate's
/// line as it lists them, and shows *Reading…* until core answers.
pub(crate) struct SheetLinesMenu {
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    open: Option<OpenMenu>,
    _stack_changes: Subscription,
}

impl SheetLinesMenu {
    pub(crate) fn new(
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let changes = cx.observe(&stack, |menu, stack, cx| {
            if menu.open.as_ref().is_some_and(|open| !stack.read(cx).is_open(open.id)) {
                menu.open = None;
            }
        });
        // A caption that leaves the window takes its open menu with it.
        cx.on_release_in(window, |menu, window, cx| {
            if let Some(open) = &menu.open {
                menu.stack.update(cx, |stack, cx| stack.withdraw(open.id, window, cx));
            }
        })
        .detach();
        Self { stack, strings, open: None, _stack_changes: changes }
    }

    /// Takes the menu `id` of `lines` that opened, and lists its one line's choices.
    pub(crate) fn opened(
        &mut self,
        id: PresentationId,
        lines: MenuSheetLines,
        cx: &mut Context<Self>,
    ) {
        let only = match &lines.lines {
            BridgeSheetLines::One { line } => Some(line.clone()),
            BridgeSheetLines::None | BridgeSheetLines::Several { .. } => None,
        };
        self.open = Some(OpenMenu { id, lines, listed: None });
        if let Some(line) = only {
            self.list(&line, cx);
        }
    }

    /// Asks for the choices of `line`, which the open menu lists now. A line whose submenu opens
    /// again keeps what the menu has of it, and asks again after a failure.
    fn list(&mut self, line: &BridgeSheetLine, cx: &mut Context<Self>) {
        if !matches!(line.choices, BridgeSheetLineChoices::ReadOnOpen) {
            return;
        }
        let Some(open) = &self.open else { return };
        let listed = open.listed.as_ref().filter(|listed| listed.line == line.file_reference);
        if listed.is_some_and(|listed| !matches!(listed.choices, Choices::Unread(_))) {
            return;
        }
        let line = line.file_reference.clone();
        let reads = match &open.lines.actions.choices {
            SheetLineSource::Read(reads) => reads.clone(),
            SheetLineSource::Listed(bugs) => {
                bugs.report("List a FILE line's choices", "a library release's line lists none");
                return self.show(line, Choices::Unread(None), cx);
            }
        };
        let (id, sheet_id) = (open.id, open.lines.sheet_id.clone());
        self.show(line.clone(), Choices::Reading, cx);
        let menu = cx.weak_entity();
        let take: TakeSheetLineAnswer = Rc::new(move |line, answer, cx| {
            menu.update_unless_released(cx, |menu, cx| menu.answered(line, answer, cx));
        });
        if let Err(error) = (reads.read)(id, sheet_id, line.clone(), take, cx) {
            let error = error.display_error(self.strings.read(cx));
            self.show(line, Choices::Unread(error), cx);
        }
    }

    /// Shows what core answered about the choices of `line`.
    fn answered(
        &mut self,
        line: String,
        answer: Result<Option<BridgeSheetLineOptions>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        let choices = match answer {
            // A line with no audio file to list returns no value.
            Ok(value) => Choices::Read(value.map(|value| value.options).unwrap_or_default()),
            Err(error) => Choices::Unread(error.display_error(self.strings.read(cx))),
        };
        self.show(line, choices, cx);
    }

    fn show(&mut self, line: String, choices: Choices, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else { return };
        let listed = &*open.listed.insert(Listed { line, choices });
        let Some(menu) = self.stack.read(cx).menu(open.id) else { return };
        let entries = open.lines.entries(Some(listed), &cx.weak_entity(), self.strings.read(cx));
        menu.update(cx, |menu, cx| menu.show(entries, cx));
    }
}

impl MenuSheetLines {
    /// The menu's lines as it opens; none where the caption has no line for it.
    pub(crate) fn first_entries(
        &self,
        menu: &WeakEntity<SheetLinesMenu>,
        strings: &Strings,
    ) -> Vec<MenuEntry> {
        self.entries(None, menu, strings)
    }

    fn entries(
        &self,
        listed: Option<&Listed>,
        menu: &WeakEntity<SheetLinesMenu>,
        strings: &Strings,
    ) -> Vec<MenuEntry> {
        match &self.lines {
            BridgeSheetLines::None => Vec::new(),
            BridgeSheetLines::One { line } => self.choices(line, listed, strings),
            BridgeSheetLines::Several { lines } => {
                let submenus = lines.iter().map(|line| {
                    MenuEntry::Submenu(MenuSubmenu {
                        id: line.file_reference.clone().into(),
                        title: line_title(line, strings).into(),
                        entries: self.choices(line, listed, strings).into(),
                        accessory: None,
                        opened: Some(lists(menu.clone(), line.clone())),
                    })
                });
                submenus.collect()
            }
        }
    }

    fn choices(
        &self,
        line: &BridgeSheetLine,
        listed: Option<&Listed>,
        strings: &Strings,
    ) -> Vec<MenuEntry> {
        let options = match &line.choices {
            BridgeSheetLineChoices::Listed { options } => options,
            BridgeSheetLineChoices::ReadOnOpen => {
                match listed.filter(|listed| listed.line == line.file_reference) {
                    None | Some(Listed { choices: Choices::Reading, .. }) => {
                        return vec![MenuEntry::reading(strings)]
                    }
                    Some(Listed { choices: Choices::Unread(error), .. }) => {
                        return self.unread(error.clone(), strings)
                    }
                    Some(Listed { choices: Choices::Read(options), .. }) => options,
                }
            }
        };
        let (bind, sheet_id) = (self.actions.bind.clone(), self.sheet_id.clone());
        let bind: BindLine =
            Rc::new(move |line, file, window, cx| bind(sheet_id.clone(), line, file, window, cx));
        line_choices(line, options, &bind, strings)
    }

    /// That the library could not be read, then Details….
    fn unread(&self, error: Option<DisplayError>, strings: &Strings) -> Vec<MenuEntry> {
        let words = text!(strings, Localizable, "Could not read your library").into_owned();
        let note = MenuEntry::Note(words.into());
        let (Some(error), SheetLineSource::Read(read)) = (error, self.actions.choices.clone())
        else {
            return vec![note];
        };
        let title = text!(strings, Localizable, "Details…").into_owned();
        let details = GpuiMenuItem::new(title, move |_, cx| (read.show_details)(error.clone(), cx));
        vec![note, MenuEntry::Item(details)]
    }
}

/// Lists the choices of `line` in `menu` when the line's submenu opens.
fn lists(menu: WeakEntity<SheetLinesMenu>, line: BridgeSheetLine) -> SubmenuOpened {
    Rc::new(move |cx: &mut App| {
        menu.update_unless_released(cx, |menu, cx| menu.list(&line, cx));
    })
}

/// A line as its submenu names it: what the sheet asked for, and the audio it plays; a line that
/// plays none is named alone.
fn line_title(line: &BridgeSheetLine, strings: &Strings) -> String {
    match &line.bound {
        Some(bound) => {
            text!(strings, Localizable, "%@ → %@", &line.file_reference, &bound.name).into_owned()
        }
        None => line.file_reference.clone(),
    }
}
