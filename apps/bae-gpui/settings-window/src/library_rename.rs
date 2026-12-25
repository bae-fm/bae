//! Renaming the library: the sheet, and the action that opens it on the name core has now.

use std::rc::Rc;

use bae_gpui_bae_kit::{diagnostics::error_failed_call, text};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle, Sync};
use bae_gpui_services::{
    library_name_store::{LibraryNameCalls, LibraryNameStore},
    ui_store,
};
use gpui::{App, Entity, Task, Window};

use crate::{
    name_sheet::{open_name_sheet, NameSheetKind, NameSheetWords},
    settings_pane_parts::SettingsPaneParts,
};

const RENAME_LIBRARY: NameSheetKind = NameSheetKind {
    field_id: "library-rename-name",
    cancel_id: "library-rename-cancel",
    save_id: "library-rename-commit",
    failed_id: "library-rename-failed",
    operation: "Rename the library",
    words: |strings, _| NameSheetWords {
        title: text!(strings, Localizable, "Rename library").into_owned().into(),
        field: text!(strings, Localizable, "New name").into_owned().into(),
        save: text!(strings, Localizable, "Rename").into_owned().into(),
        failure: None,
    },
};

/// Reads the list of libraries again, which *Open library* shows.
pub type ReloadLibraries = Rc<dyn Fn(&mut App)>;

/// What renaming the library takes: the library and its name, the read of the list of libraries,
/// and the window the sheet opens over.
pub struct LibraryRename<C: LibraryNameCalls, H: LibrarySessionHandle> {
    names: Entity<LibraryNameStore<C>>,
    library: Rc<Library<H>>,
    reload_libraries: ReloadLibraries,
    parts: SettingsPaneParts,
}

impl<C: LibraryNameCalls, H: LibrarySessionHandle + LibraryCalls> LibraryRename<C, H> {
    /// The rename of `library` over the window of `parts`.
    pub fn new(
        names: Entity<LibraryNameStore<C>>,
        library: Rc<Library<H>>,
        reload_libraries: ReloadLibraries,
        parts: SettingsPaneParts,
    ) -> Self {
        Self { names, library, reload_libraries, parts }
    }

    /// Reads the name core has now and opens Rename library on it. A failed read shows in the
    /// window's alert. The caller keeps the task: dropping it before the name arrives opens
    /// nothing, so a newer press replaces an older one. A name that core takes from the sheet
    /// reads the list of libraries again.
    pub fn open(self, window: &mut Window, cx: &mut App) -> Task<()> {
        let current = self.names.read(cx).current();
        let mut read = self.parts.command();
        window.spawn(cx, async move |cx| {
            let name = read.run(current).await;
            // A closed window has no place for the sheet or the failure.
            drop(cx.update(|window, cx| match name {
                Ok(name) => {
                    let sync = self.library.sync();
                    let (reload, app) = (self.reload_libraries, cx.to_async());
                    // The write reads the list, since it runs on after the sheet closes.
                    let write = move |name| {
                        let renamed = sync.clone().rename_library(name);
                        let (reload, app) = (reload.clone(), app.clone());
                        async move {
                            renamed.await?;
                            app.update(|cx| reload(cx));
                            Ok(())
                        }
                    };
                    open_name_sheet(RENAME_LIBRARY, name, write, self.parts, window, cx);
                }
                Err(error) => {
                    error_failed_call("Read the library name", &error);
                    let window = window.window_handle().window_id();
                    let (ui, strings) = (&self.parts.ui, &self.parts.strings);
                    ui_store::show_error(ui, strings, window, &error, None, cx);
                }
            }));
            drop(read);
        })
    }
}
