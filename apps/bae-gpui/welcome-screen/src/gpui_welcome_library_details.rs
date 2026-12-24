use std::{rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{LastSyncedWords, StatusWords, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeLibrary, BridgeLibraryState, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{HostWiring, LibraryBootstrapHost, LibraryStandingRead};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiRow, GpuiSection, GpuiSpinner, PopoverPlacement,
    PopoverRequest, Presentations, RowText, RowValue,
};
use bae_gpui_bae_kit_views::{NoticeLook, NoticeRow};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_settings_window::GpuiCloudHome;
use gpui::{
    div, px, App, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Styled, Window,
};

use crate::failure_notice::{FailureNotice, UnderTitle};

/// The popover's inset at its sides and bottom.
const INSET: Pixels = px(14.);
/// The width of the box of rows.
const CONTENT_WIDTH: Pixels = px(320.);

/// A library in a popover off its row, its name the title of its one section: how it stands with
/// its storage, when it last synced, and where it is stored. A library that never synced says so
/// and has nothing more to show.
pub(crate) struct GpuiWelcomeLibraryDetails {
    library: BridgeLibrary,
    standing: Entity<LibraryStandingRead>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    now: Rc<dyn Fn() -> SystemTime>,
    /// The details have no control of their own, so the view takes the keys.
    focus: FocusHandle,
}

impl GpuiWelcomeLibraryDetails {
    /// Read how `library` stands, when it has storage, and show it under `anchor`.
    pub(crate) fn open<H: LibraryBootstrapHost>(
        library: BridgeLibrary,
        anchor: Bounds<Pixels>,
        wiring: &HostWiring<H>,
        stack: &Entity<Presentations>,
        theme: &Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        now: Rc<dyn Fn() -> SystemTime>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let standing = cx.new(|cx| {
            let mut standing = LibraryStandingRead::default();
            if storage(&library).is_some() {
                standing.show(wiring.host().clone(), library.id.clone(), wiring.unanswered(), cx);
            }
            standing
        });
        let details = cx.new(|cx| {
            cx.observe(&standing, |_, _, cx| cx.notify()).detach();
            cx.observe(theme, |_, _, cx| cx.notify()).detach();
            cx.observe(strings, |_, _, cx| cx.notify()).detach();
            Self {
                library,
                standing,
                stack: stack.clone(),
                theme: theme.clone(),
                strings: strings.clone(),
                now,
                focus: cx.focus_handle(),
            }
        });
        let request = PopoverRequest {
            anchor,
            placement: PopoverPlacement::Trailing,
            width: CONTENT_WIDTH + INSET * 2.,
            flush: true,
            content: details.clone().into(),
            focus: details.read(cx).focus.clone(),
        };
        stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
    }

    fn rows(&self, theme: GpuiTheme, window: &mut Window, cx: &mut App) -> Vec<BoxRow> {
        let Some(location) = storage(&self.library) else {
            let strings = self.strings.read(cx);
            let mut row = status_row(strings);
            row.value = Some(text!(strings, Localizable, "Not synced").into_owned().into());
            return vec![BoxRow::Row(Box::new(row))];
        };
        let mut rows = match self.standing.read(cx).answer().cloned() {
            None => {
                let spinner = GpuiSpinner::unnamed(self.strings.read(cx), theme);
                vec![BoxRow::Content(spinner.into_any_element())]
            }
            Some(Err(error)) => {
                let notice = FailureNotice {
                    id: "library-standing",
                    title: None,
                    under: UnderTitle::ErrorLine,
                    error: &error,
                    button: None,
                    look: NoticeLook::Filled(NoticeRow::default()),
                }
                .element(&self.stack, theme, &self.strings, window, cx);
                notice.map(BoxRow::Notice).into_iter().collect()
            }
            Some(Ok(standing)) => {
                let strings = self.strings.read(cx);
                let mut row = status_row(strings);
                row.value = Some(RowValue::Line(RowText {
                    text: standing.status_line(strings).into_owned().into(),
                    tone: Some(standing.status_tone()),
                }));
                let mut rows = vec![BoxRow::Row(Box::new(row))];
                if let Some(synced) = standing.last_synced_line((self.now)(), strings) {
                    let label = text!(strings, Localizable, "Last synced").into_owned();
                    let mut row = GpuiRow::new(label);
                    row.value = Some(synced.into());
                    rows.push(BoxRow::Row(Box::new(row)));
                }
                rows
            }
        };
        rows.extend(GpuiCloudHome::provider_rows(location, self.strings.read(cx)));
        rows
    }
}

fn status_row(strings: &Strings) -> GpuiRow {
    GpuiRow::new(text!(strings, Localizable, "Status").into_owned())
}

/// Where `library` is stored, when it syncs.
fn storage(library: &BridgeLibrary) -> Option<&BridgeStorageLocation> {
    match &library.state {
        BridgeLibraryState::Openable { storage } => storage.as_ref(),
        BridgeLibraryState::Unreadable { .. }
        | BridgeLibraryState::NameUnreadable
        | BridgeLibraryState::ReplacementUnfinished { .. }
        | BridgeLibraryState::DeletionUnfinished { .. } => None,
    }
}

impl Render for GpuiWelcomeLibraryDetails {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let rows = self.rows(theme, window, cx);
        let strings = self.strings.read(cx);
        let section = GpuiSection {
            eyebrow: None,
            title: Some(self.library.title(strings).into_owned().into()),
            content: GpuiBox { rows, empty: None }
                .element(theme, strings, window, cx)
                .into_any_element(),
            footer: None,
        }
        .element(theme, cx);
        div()
            .id("library-details-popover")
            .debug_selector(|| "library-details-popover".into())
            .track_focus(&self.focus)
            .px(INSET)
            .pt(INSET + ThemeSpace::INLINE)
            .pb(INSET)
            .child(section)
    }
}
