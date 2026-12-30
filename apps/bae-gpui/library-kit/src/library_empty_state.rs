use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme, BridgeConfig};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton,
};
use bae_gpui_components::{AddDiscogsKeyButton, GpuiContentUnavailable};
use bae_gpui_services::ui_store::{LibraryBrowserMode, UiStore};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Window,
};

use crate::LibraryBrowseSession;

type OpenKeySettings = Rc<dyn Fn(&mut Window, &mut App)>;

/// A library browser mode with nothing to show, and why. Core's album count decides which: a
/// library with no albums has nothing imported, so the view offers Import folder, and Add Discogs
/// key while Discogs wants a key. A library with albums has credited nobody that the mode
/// lists, and the view says only that.
pub struct LibraryEmptyState {
    mode: LibraryBrowserMode,
    session: Entity<LibraryBrowseSession>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    import_actions: Entity<ImportActions>,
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
        LibraryBrowseSession::observe_album_total(&session, cx).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let import_actions = cx.new(|cx| {
            cx.observe(&config, |actions: &mut ImportActions, config, cx| {
                let discogs_key_needed = config.read(cx).discogs_key_needed;
                if actions.discogs_key_needed != discogs_key_needed {
                    actions.discogs_key_needed = discogs_key_needed;
                    cx.notify();
                }
            })
            .detach();
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&theme, |_, _, cx| cx.notify()).detach();
            ImportActions {
                ui,
                discogs_key_needed: config.read(cx).discogs_key_needed,
                strings: strings.clone(),
                theme: theme.clone(),
                open_key_settings: Rc::new(open_key_settings),
                import_focus: cx.focus_handle(),
                key_focus: cx.focus_handle(),
            }
        });
        Self { mode, session, strings, theme, import_actions }
    }
}

/// The buttons that start a library with nothing imported. They are a view of their own, which
/// alone follows the config, so that a config change draws nothing while the empty view offers no
/// button.
struct ImportActions {
    ui: Entity<UiStore>,
    /// Whether Discogs can be asked, as the config says. The buttons keep the value because a view
    /// that reads the config as it draws is drawn again for each setting.
    discogs_key_needed: bool,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    open_key_settings: OpenKeySettings,
    import_focus: FocusHandle,
    key_focus: FocusHandle,
}

impl Render for ImportActions {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.strings.read(cx);
        let theme = self.theme.read(cx).theme();
        let ui = self.ui.clone();
        let import =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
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
            self.discogs_key_needed,
            theme,
            strings,
            move |window, cx| open(window, cx),
            cx,
        );
        GpuiContentUnavailable::actions_row().child(import).children(add_key)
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
        let pane = match (self.session.read(cx).album_total(cx), nothing_credited) {
            (Some(0), _) | (_, None) => GpuiContentUnavailable {
                title,
                description: Some(
                    text!(strings, Localizable, "Import some music to get started")
                        .into_owned()
                        .into(),
                ),
                actions: vec![self.import_actions.clone().into_any_element()],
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
