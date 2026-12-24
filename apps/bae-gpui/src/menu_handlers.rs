//! What the app does for the commands that need a window or a sheet.

use std::rc::Rc;

use gpui::{App, Window};

use crate::menu_command::MenuCommand;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type Available = Rc<dyn Fn(&App) -> bool>;
type OpenHandler = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The app's handlers of the commands that a menu cannot carry out over a library's stores. A
/// command whose handler the app has not given, or says is not available now, is off.
#[derive(Clone, Default)]
pub struct MenuHandlers {
    commands: Vec<(MenuCommand, Handler, Option<Available>)>,
    open_library: Option<OpenHandler>,
}

impl MenuHandlers {
    /// Run `command` with `handler`.
    pub fn on(
        mut self,
        command: MenuCommand,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.commands.push((command, Rc::new(handler), None));
        self
    }

    /// Run `command` with `handler`, while `available` says it can be used.
    pub(crate) fn on_while(
        mut self,
        command: MenuCommand,
        available: impl Fn(&App) -> bool + 'static,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.commands.push((command, Rc::new(handler), Some(Rc::new(available))));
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

    /// The handler of `command`, when the app gave one that can be used now.
    pub(crate) fn of(&self, command: &MenuCommand, cx: &App) -> Option<&Handler> {
        let (_, handler, available) = self.commands.iter().find(|(given, ..)| given == command)?;
        available.as_ref().is_none_or(|available| available(cx)).then_some(handler)
    }

    pub(crate) fn opens_libraries(&self) -> Option<&OpenHandler> {
        self.open_library.as_ref()
    }
}
