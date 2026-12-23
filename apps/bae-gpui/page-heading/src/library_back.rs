use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::DisplayName, strings::Strings, theme::GpuiWindowTheme, BridgeError,
};
use bae_gpui_bae_kit_services::{Library, LibrarySessionHandle};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiBackButton;
use bae_gpui_library_kit::{LibraryBackStep, LibraryBackTarget, LibraryBrowseSession};
use bae_gpui_services::ui_store::UiStore;
use gpui::{App, AppContext, Context, Empty, Entity, FocusHandle, IntoElement, Render, Window};

use crate::back_title_reader::BackTitleReader;

/// The Library's Back button, which follows what the Library shows: it names the place it goes
/// back to and takes that one step. It draws nothing while there is nothing to go back to.
pub struct GpuiLibraryBack {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    titles: Entity<BackTitleReader>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    focus: FocusHandle,
    destination: Option<(LibraryBackTarget, LibraryBackStep)>,
}

impl GpuiLibraryBack {
    pub fn new<H: LibrarySessionHandle>(
        library: &Library<H>,
        session: Entity<LibraryBrowseSession>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        unanswered: UnansweredCount,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        cancel_failed: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let titles = cx.new(|_| BackTitleReader::new(library, unanswered, report, cancel_failed));
        cx.observe(&session, |back, _, cx| back.follow(cx)).detach();
        cx.observe(&ui, |back, _, cx| back.follow(cx)).detach();
        cx.observe(&titles, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let mut back = Self {
            session,
            ui,
            titles,
            strings,
            theme,
            focus: cx.focus_handle(),
            destination: None,
        };
        back.follow(cx);
        back
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let mode = self.ui.read(cx).library_browser_mode();
        let session = self.session.read(cx);
        let destination = session.back_target(mode, cx).zip(session.back_step(mode, cx));
        if destination == self.destination {
            return;
        }
        let target = destination.as_ref().map(|(target, _)| target);
        self.titles.update(cx, |titles, cx| titles.show(target, cx));
        self.destination = destination;
        cx.notify();
    }
}

impl Render for GpuiLibraryBack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some((target, step)) = self.destination.clone() else {
            return Empty.into_any_element();
        };
        let strings = self.strings.read(cx);
        let name = match &target {
            LibraryBackTarget::SeeAll { person_name } => Some(Cow::from(person_name.as_str())),
            LibraryBackTarget::View(mode) => Some(mode.display_name(strings)),
            LibraryBackTarget::Album(_) | LibraryBackTarget::Page(_) => {
                self.titles.read(cx).title().map(Cow::from)
            }
        };
        let session = self.session.clone();
        GpuiBackButton::element(
            "library-back",
            name.as_deref(),
            &self.focus,
            self.theme.read(cx).theme(),
            strings,
            move |_, cx| session.update(cx, |session, cx| session.go_back(step.clone(), cx)),
            cx,
        )
    }
}
