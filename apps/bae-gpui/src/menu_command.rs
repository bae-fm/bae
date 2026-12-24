//! The commands of the menus: what each is called and which keys run it.

use bae_gpui_bae_kit::{strings::Strings, text, BridgeRepeatMode};
use bae_gpui_bae_kit_views::{control, focus, PRESENTED_CONTEXT};
use bae_gpui_form_fields::{edit_actions, EDITOR_CONTEXT};
use bae_gpui_services::ui_store::LibraryBrowserMode;
use gpui::{Action, App, KeyBinding, KeyBindingContextPredicate, SharedString};

/// One command of the app's menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuCommand {
    CheckForUpdates,
    Settings,
    Quit,
    NewLibrary,
    ScanCode,
    EnterCode,
    /// Open the library with this id.
    OpenLibrary(String),
    /// Open the library at this place in the listing, from 0, as its key does.
    OpenListed(usize),
    PreviousLibrary,
    NextLibrary,
    ImportFolder,
    RenameLibrary,
    SyncNow,
    OpenLibraryFolder,
    CopyLibraryId,
    CloseLibrary,
    /// Close the window.
    Close,
    Edit(EditCommand),
    ShowLibrary,
    ShowImport,
    StorageManager,
    Browse(LibraryBrowserMode),
    FullWidth(bool),
    Search,
    GoToNowPlaying,
    ToggleQueue,
    /// Enter full screen (`true`) or leave it.
    FullScreen(bool),
    PlayPause,
    NextTrack,
    PreviousTrack,
    Mute,
    CycleRepeat,
    Repeat(BridgeRepeatMode),
    PauseBetweenSides(bool),
    /// Restore the last session as bae opens a library (`true`), or don't.
    RestoreOnLaunch(bool),
    ShuffleLibrary,
    Minimize,
    /// Maximize the window (`true`), or restore it.
    Zoom(bool),
    About,
}

/// A command of the *Edit* menu, which the field that has the keys carries out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditCommand {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    PasteAndMatchStyle,
    Delete,
    SelectAll,
}

impl EditCommand {
    pub(crate) fn action(self) -> Box<dyn Action> {
        match self {
            Self::Undo => Box::new(edit_actions::Undo),
            Self::Redo => Box::new(edit_actions::Redo),
            Self::Cut => Box::new(edit_actions::Cut),
            Self::Copy => Box::new(edit_actions::Copy),
            Self::Paste => Box::new(edit_actions::Paste),
            Self::PasteAndMatchStyle => Box::new(edit_actions::PastePlainText),
            Self::Delete => Box::new(edit_actions::Delete),
            Self::SelectAll => Box::new(edit_actions::SelectAll),
        }
    }
}

/// Runs a command, as its key does.
#[derive(Clone, Debug, PartialEq, Action)]
#[action(namespace = bae, no_json)]
pub(crate) struct RunMenuCommand(pub(crate) MenuCommand);

gpui::actions!(
    bae,
    [
        /// Open the menu bar's first menu.
        OpenMenuBar,
        /// Enter full screen, or leave it. Its key runs it, since a key shows no words that say
        /// which of the two it does.
        ToggleFullScreen
    ]
);

/// What a focused view keeps of its keys before a command's binding takes them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Yields {
    /// A menu, a sheet and an alert keep each key.
    Presented,
    /// A text field keeps it too: it types with it or selects with it.
    Text,
    /// A focused control keeps it too: Space presses the control.
    Control,
}

impl Yields {
    fn context(self) -> String {
        let window = focus::WINDOW;
        let mut context = format!("{window} && !{PRESENTED_CONTEXT}");
        if self != Self::Presented {
            context = format!("{context} && !{EDITOR_CONTEXT}");
        }
        if self == Self::Control {
            let control = control::CONTEXT;
            context = format!("{context} && !{control}");
        }
        context
    }
}

/// How many libraries of the listing have a key of their own.
pub(crate) const KEYED_LIBRARIES: usize = 9;

impl MenuCommand {
    /// The keys that run the command, in GPUI's spelling.
    pub(crate) fn keys(&self) -> Option<&'static str> {
        const LIBRARIES: [&str; KEYED_LIBRARIES] = [
            "ctrl-shift-1",
            "ctrl-shift-2",
            "ctrl-shift-3",
            "ctrl-shift-4",
            "ctrl-shift-5",
            "ctrl-shift-6",
            "ctrl-shift-7",
            "ctrl-shift-8",
            "ctrl-shift-9",
        ];
        Some(match self {
            Self::Settings => "ctrl-,",
            Self::Quit => "ctrl-q",
            Self::NewLibrary => "ctrl-shift-n",
            Self::OpenListed(place) => return LIBRARIES.get(*place).copied(),
            Self::PreviousLibrary => "ctrl-shift-[",
            Self::NextLibrary => "ctrl-shift-]",
            Self::ImportFolder => "ctrl-i",
            Self::CloseLibrary => "ctrl-shift-w",
            Self::Close => "ctrl-w",
            Self::Edit(EditCommand::Undo) => "ctrl-z",
            Self::Edit(EditCommand::Redo) => "ctrl-shift-z",
            Self::Edit(EditCommand::Cut) => "ctrl-x",
            Self::Edit(EditCommand::Copy) => "ctrl-c",
            Self::Edit(EditCommand::Paste) => "ctrl-v",
            Self::Edit(EditCommand::PasteAndMatchStyle) => "ctrl-shift-v",
            Self::Edit(EditCommand::Delete) => "delete",
            Self::Edit(EditCommand::SelectAll) => "ctrl-a",
            Self::ShowLibrary => "ctrl-1",
            Self::ShowImport => "ctrl-2",
            Self::StorageManager => "ctrl-0",
            Self::Search => "/",
            Self::GoToNowPlaying => "ctrl-l",
            Self::ToggleQueue => "ctrl-shift-s",
            Self::FullScreen(_) => "f11",
            Self::PlayPause => "space",
            Self::NextTrack => "ctrl-shift-right",
            Self::PreviousTrack => "ctrl-shift-left",
            Self::Mute => "ctrl-shift-m",
            Self::CycleRepeat => "ctrl-r",
            _ => return None,
        })
    }

    /// The command's words.
    pub(crate) fn title(&self, strings: &Strings) -> SharedString {
        let words = match self {
            Self::CheckForUpdates => text!(strings, Localizable, "Check for updates…"),
            Self::Settings => text!(strings, Localizable, "Settings…"),
            Self::Quit => text!(strings, Localizable, "Quit bae"),
            Self::NewLibrary => text!(strings, Core, "ui.gpui.menu.new_library"),
            Self::ScanCode => text!(strings, Localizable, "Scan code…"),
            Self::EnterCode => text!(strings, Localizable, "Enter code…"),
            // A library's line names the library.
            Self::OpenLibrary(_) | Self::OpenListed(_) => {
                text!(strings, Core, "ui.gpui.menu.open_library")
            }
            Self::PreviousLibrary => text!(strings, Core, "ui.gpui.menu.previous_library"),
            Self::NextLibrary => text!(strings, Core, "ui.gpui.menu.next_library"),
            Self::ImportFolder => text!(strings, Localizable, "Import folder…"),
            Self::RenameLibrary => text!(strings, Core, "ui.gpui.menu.rename_library"),
            Self::SyncNow => text!(strings, Core, "ui.gpui.menu.sync_now"),
            Self::OpenLibraryFolder => {
                text!(strings, Core, "ui.gpui.menu.open_library_folder")
            }
            Self::CopyLibraryId => text!(strings, Core, "ui.gpui.menu.copy_library_id"),
            Self::CloseLibrary => text!(strings, Core, "ui.gpui.menu.close_library"),
            Self::Close => text!(strings, Localizable, "Close"),
            Self::Edit(EditCommand::Undo) => text!(strings, Localizable, "Undo"),
            Self::Edit(EditCommand::Redo) => text!(strings, Localizable, "Redo"),
            Self::Edit(EditCommand::Cut) => text!(strings, Localizable, "Cut"),
            Self::Edit(EditCommand::Copy) => text!(strings, Localizable, "Copy"),
            Self::Edit(EditCommand::Paste) => text!(strings, Localizable, "Paste"),
            Self::Edit(EditCommand::PasteAndMatchStyle) => {
                text!(strings, Core, "ui.gpui.menu.paste_and_match_style")
            }
            Self::Edit(EditCommand::Delete) => text!(strings, Localizable, "Delete"),
            Self::Edit(EditCommand::SelectAll) => text!(strings, Core, "ui.gpui.menu.select_all"),
            Self::ShowLibrary => text!(strings, Localizable, "Library"),
            Self::ShowImport => text!(strings, Localizable, "Import"),
            Self::StorageManager => text!(strings, Localizable, "Storage manager"),
            Self::Browse(LibraryBrowserMode::Albums) => text!(strings, Localizable, "Albums"),
            Self::Browse(LibraryBrowserMode::Artists) => text!(strings, Localizable, "Artists"),
            Self::Browse(LibraryBrowserMode::Composers) => {
                text!(strings, Localizable, "Composers")
            }
            Self::FullWidth(_) => text!(strings, Core, "ui.gpui.menu.full_width_library"),
            Self::Search => text!(strings, Localizable, "Search"),
            Self::GoToNowPlaying => text!(strings, Localizable, "Go to Now Playing"),
            Self::ToggleQueue => text!(strings, Core, "ui.gpui.menu.toggle_queue"),
            Self::FullScreen(true) => text!(strings, Core, "ui.gpui.menu.enter_full_screen"),
            Self::FullScreen(false) => text!(strings, Core, "ui.gpui.menu.exit_full_screen"),
            Self::PlayPause => text!(strings, Core, "ui.gpui.menu.play_pause"),
            Self::NextTrack => text!(strings, Core, "ui.gpui.menu.next_track"),
            Self::PreviousTrack => text!(strings, Core, "ui.gpui.menu.previous_track"),
            Self::Mute => text!(strings, Localizable, "Mute"),
            Self::CycleRepeat => text!(strings, Core, "ui.gpui.menu.cycle_repeat_mode"),
            Self::Repeat(BridgeRepeatMode::Off) => text!(strings, Localizable, "Off"),
            Self::Repeat(BridgeRepeatMode::Context) => text!(strings, Localizable, "All"),
            Self::Repeat(BridgeRepeatMode::Track) => text!(strings, Localizable, "One"),
            Self::PauseBetweenSides(_) => {
                text!(strings, Localizable, "Pause between sides and discs")
            }
            Self::RestoreOnLaunch(_) => text!(strings, Localizable, "Restore on launch"),
            Self::ShuffleLibrary => text!(strings, Core, "ui.gpui.menu.shuffle_library"),
            Self::Minimize => text!(strings, Localizable, "Minimize"),
            Self::Zoom(true) => text!(strings, Core, "ui.gpui.window.maximize"),
            Self::Zoom(false) => text!(strings, Core, "ui.gpui.window.restore"),
            Self::About => text!(strings, Localizable, "About bae"),
        };
        words.into_owned().into()
    }
}

/// `keys`, in GPUI's spelling, as a menu shows them.
pub(crate) fn key_words(keys: &str, strings: &Strings) -> SharedString {
    keys.split('-')
        .map(|key| match key {
            "ctrl" => text!(strings, Core, "ui.gpui.key.control").into_owned(),
            "shift" => text!(strings, Core, "ui.gpui.key.shift").into_owned(),
            "delete" => text!(strings, Core, "ui.gpui.key.delete").into_owned(),
            "space" => text!(strings, Core, "ui.gpui.key.space").into_owned(),
            "left" => "←".to_owned(),
            "right" => "→".to_owned(),
            key => key.to_uppercase(),
        })
        .collect::<Vec<_>>()
        .join("+")
        .into()
}

/// The commands that the menu bar binds keys to, beside the libraries' keys and full screen's.
/// A text field binds the keys of the *Edit* commands, and the window binds
/// *Close*'s.
const BOUND: [(MenuCommand, Yields); 18] = [
    (MenuCommand::Settings, Yields::Presented),
    (MenuCommand::Quit, Yields::Presented),
    (MenuCommand::NewLibrary, Yields::Presented),
    (MenuCommand::PreviousLibrary, Yields::Presented),
    (MenuCommand::NextLibrary, Yields::Presented),
    (MenuCommand::ImportFolder, Yields::Presented),
    (MenuCommand::CloseLibrary, Yields::Presented),
    (MenuCommand::ShowLibrary, Yields::Presented),
    (MenuCommand::ShowImport, Yields::Presented),
    (MenuCommand::StorageManager, Yields::Presented),
    (MenuCommand::Search, Yields::Text),
    (MenuCommand::GoToNowPlaying, Yields::Presented),
    (MenuCommand::ToggleQueue, Yields::Presented),
    (MenuCommand::PlayPause, Yields::Control),
    (MenuCommand::NextTrack, Yields::Text),
    (MenuCommand::PreviousTrack, Yields::Text),
    (MenuCommand::Mute, Yields::Presented),
    (MenuCommand::CycleRepeat, Yields::Presented),
];

/// What the keyboard types for Ctrl+Shift and a digit or a bracket on Linux,
/// where GPUI names the shifted character in place of the key.
#[cfg(target_os = "linux")]
const SHIFTED: [(&str, MenuCommand); 11] = [
    ("ctrl-!", MenuCommand::OpenListed(0)),
    ("ctrl-@", MenuCommand::OpenListed(1)),
    ("ctrl-#", MenuCommand::OpenListed(2)),
    ("ctrl-$", MenuCommand::OpenListed(3)),
    ("ctrl-%", MenuCommand::OpenListed(4)),
    ("ctrl-^", MenuCommand::OpenListed(5)),
    ("ctrl-&", MenuCommand::OpenListed(6)),
    ("ctrl-*", MenuCommand::OpenListed(7)),
    ("ctrl-(", MenuCommand::OpenListed(8)),
    ("ctrl-{", MenuCommand::PreviousLibrary),
    ("ctrl-}", MenuCommand::NextLibrary),
];

struct BoundMenuKeys;
impl gpui::Global for BoundMenuKeys {}

/// Bind the menus' keys, once for the app.
pub(crate) fn bind_keys(cx: &mut App) {
    if cx.has_global::<BoundMenuKeys>() {
        return;
    }
    cx.set_global(BoundMenuKeys);
    let libraries =
        (0..KEYED_LIBRARIES).map(|place| (MenuCommand::OpenListed(place), Yields::Presented));
    let mut bindings: Vec<KeyBinding> = BOUND
        .into_iter()
        .chain(libraries)
        .map(|(command, yields)| {
            let keys = command.keys().expect("a bound command has keys");
            binding(keys, command, yields, cx)
        })
        .collect();
    #[cfg(target_os = "linux")]
    bindings.extend(
        SHIFTED.into_iter().map(|(keys, command)| binding(keys, command, Yields::Presented, cx)),
    );
    let context = Yields::Presented.context();
    bindings.push(KeyBinding::new("f10", OpenMenuBar, Some(&context)));
    let full_screen = MenuCommand::FullScreen(true).keys().expect("full screen has a key");
    bindings.push(KeyBinding::new(full_screen, ToggleFullScreen, Some(&context)));
    cx.bind_keys(bindings);
}

/// The binding of `keys` as this keyboard types them: Windows names a shifted
/// digit or bracket by the character it types.
fn binding(keys: &str, command: MenuCommand, yields: Yields, cx: &App) -> KeyBinding {
    let context = KeyBindingContextPredicate::parse(&yields.context())
        .expect("the context of a command's keys is well formed");
    KeyBinding::load(keys, Box::new(RunMenuCommand(command)), Some(context.into()), false, None, cx)
        .expect("a command's keys are well formed")
}
