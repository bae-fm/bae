use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme, BridgeConfig};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, GpuiButton,
};
use bae_gpui_components::{AddDiscogsKeyButton, GpuiContentUnavailable};
use bae_gpui_services::ui_store::{LibraryBrowserMode, UiStore};
use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, IntoElement, Render, SharedString, Window,
};

use crate::LibraryBrowseSession;

type OpenKeySettings = Rc<dyn Fn(&mut Window, &mut App)>;

/// A library browser mode with nothing to show, and why. Core's album count decides which: a
/// library with no albums has nothing imported, so the view offers Import folder, and Add Discogs
/// key while Discogs can't be asked. A library with albums has credited nobody that the mode
/// lists, and the view says only that.
pub struct LibraryEmptyState {
    mode: LibraryBrowserMode,
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    open_key_settings: OpenKeySettings,
    import_focus: FocusHandle,
    key_focus: FocusHandle,
}

impl LibraryEmptyState {
    pub fn new(
        mode: LibraryBrowserMode,
        session: Entity<LibraryBrowseSession>,
        ui: Entity<UiStore>,
        config: Entity<BridgeConfig>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&config, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            mode,
            session,
            ui,
            config,
            strings,
            theme,
            open_key_settings: Rc::new(open_key_settings),
            import_focus: cx.focus_handle(),
            key_focus: cx.focus_handle(),
        }
    }

    /// The buttons that start a library with nothing imported.
    fn import_actions(&self, cx: &App) -> Vec<AnyElement> {
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let ui = self.ui.clone();
        let import = GpuiButton::default().element(
            Control::new(
                "import-folder",
                text!(strings, Localizable, "Import folder…"),
                &self.import_focus,
            ),
            theme,
            ButtonAction::Press,
            move |_, cx| {
                ui.update(cx, |ui, cx| ui.set_import_folder_picker_presented(true, cx));
            },
            cx,
        );
        let open = self.open_key_settings.clone();
        let add_key = AddDiscogsKeyButton { focus: &self.key_focus }.element(
            self.config.read(cx),
            theme,
            strings,
            move |window, cx| open(window, cx),
            cx,
        );
        std::iter::once(import).chain(add_key).collect()
    }
}

impl Render for LibraryEmptyState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.strings.read(cx);
        // What the mode lists, for a library with nothing imported, and what the mode is missing,
        // for a library that has albums. The albums mode is empty only when the library is.
        let (title, nothing_credited) = match self.mode {
            LibraryBrowserMode::Albums => (text!(strings, Localizable, "No albums"), None),
            LibraryBrowserMode::Artists => (
                text!(strings, Localizable, "No artists"),
                Some(text!(strings, Localizable, "No artist credits in your library")),
            ),
            LibraryBrowserMode::Composers => (
                text!(strings, Localizable, "No composers"),
                Some(text!(strings, Localizable, "No composer credits in your library")),
            ),
        };
        let title = SharedString::from(title.into_owned());
        let nothing_credited = nothing_credited.map(|words| SharedString::from(words.into_owned()));
        let pane = match (self.session.read(cx).album_total(), nothing_credited) {
            (Some(0), _) | (_, None) => GpuiContentUnavailable {
                title,
                description: Some(
                    text!(strings, Localizable, "Import some music to get started")
                        .into_owned()
                        .into(),
                ),
                actions: self.import_actions(cx),
            },
            (Some(_), Some(nothing_credited)) => GpuiContentUnavailable {
                title: nothing_credited,
                description: None,
                actions: Vec::new(),
            },
            // Core has not counted the albums yet, and the title alone is true either way.
            (None, Some(_)) => {
                GpuiContentUnavailable { title, description: None, actions: Vec::new() }
            }
        };
        pane.element(self.theme.read(cx).theme(), cx)
    }
}
