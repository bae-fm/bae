//! What the app does for the commands that need a window or a sheet.

use std::rc::Rc;

use gpui::{App, Window};

use crate::menu_command::MenuCommand;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(String, &mut Window, &mut App)>;
type ChoiceHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The app's handlers of the commands that a menu cannot carry out over a library's stores. A
/// command whose handler the app has not given is off.
#[derive(Clone, Default)]
pub struct MenuHandlers {
    commands: Vec<(MenuCommand, Handler)>,
    open_library: Option<OpenHandler>,
    restore_on_launch: Option<RestoreOnLaunch>,
}

/// This computer's choice to restore playback as a library opens.
#[derive(Clone)]
pub(crate) struct RestoreOnLaunch {
    pub(crate) restores: Rc<dyn Fn(&App) -> bool>,
    pub(crate) set: ChoiceHandler,
}

impl MenuHandlers {
    /// Run `command` with `handler`.
    pub fn on(
        mut self,
        command: MenuCommand,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.commands.push((command, Rc::new(handler)));
        self
    }

    /// Open the library with the id `handler` is given.
    pub fn open_library(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open_library = Some(Rc::new(handler));
        self
    }

    /// *Restore on Launch*: `restores` reads the choice and `set` saves it.
    pub fn restore_on_launch(
        mut self,
        restores: impl Fn(&App) -> bool + 'static,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.restore_on_launch =
            Some(RestoreOnLaunch { restores: Rc::new(restores), set: Rc::new(set) });
        self
    }

    pub(crate) fn of(&self, command: &MenuCommand) -> Option<&Handler> {
        self.commands.iter().find(|(given, _)| given == command).map(|(_, handler)| handler)
    }

    pub(crate) fn opens_libraries(&self) -> Option<&OpenHandler> {
        self.open_library.as_ref()
    }

    pub(crate) fn restoring(&self) -> Option<&RestoreOnLaunch> {
        self.restore_on_launch.as_ref()
    }
}
