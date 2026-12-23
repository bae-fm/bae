//! The screens the main window shows besides the welcome and the open library.
use bae_gpui_bae_kit::{text, theme::GpuiTheme};
use bae_gpui_bae_kit_services::{LibraryBootstrapHost, LibraryClosingSteps, LibraryOpenProgress};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, ButtonKind, GpuiButton};
use bae_gpui_components::{GpuiProgressContainer, GpuiStep, GpuiStepActions};
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{AnyElement, Context, Entity, IntoElement};

use crate::{library_lifecycle::LibraryRequest, startup_failure::StartupFailure, RootView};

/// What the main window shows: what it waits on, or the window's home.
pub(super) enum AppScreen {
    Loading(LoadingWork),
    StartupFailure(Entity<StartupFailure>),
    /// Nothing else is up: the open library when one is open, else the welcome.
    Home,
    KeychainLocked {
        library_id: String,
    },
}

/// What the loading screen waits on, which it names while no step of it runs.
pub(super) enum LoadingWork {
    /// Reading which libraries this computer holds, at launch.
    FindingLibraries,
    Opening(ProgressScreen<LibraryOpenProgress>),
    Closing(ProgressScreen<LibraryClosingSteps>),
}

/// The view of a call's steps, and what reads them while the view is shown.
pub(super) struct ProgressScreen<P> {
    pub(super) view: Entity<GpuiProgressContainer>,
    pub(super) _read: P,
}

impl LoadingWork {
    pub(super) fn view(&self) -> Option<&Entity<GpuiProgressContainer>> {
        match self {
            Self::FindingLibraries => None,
            Self::Opening(progress) => Some(&progress.view),
            Self::Closing(progress) => Some(&progress.view),
        }
    }
}

/// The keychain is locked: the person unlocks the computer and tries the open again.
pub(super) fn keychain_locked<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    view: &RootView<H>,
    library_id: &str,
    theme: GpuiTheme,
    cx: &mut Context<RootView<H>>,
) -> AnyElement {
    let strings = view.strings.read(cx);
    let title = text!(strings, Localizable, "Library locked").into_owned();
    let line = text!(strings, Core, "ui.gpui.library_locked.line").into_owned();
    let retry_label = text!(strings, Localizable, "Try again");
    let retry = LibraryRequest::Open(library_id.to_owned());
    let request = cx.listener(move |root, _: &(), _, cx| root.request(retry.clone(), cx));
    let button = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
        Control::new("retry-library", retry_label, &view.retry_focus),
        theme,
        ButtonAction::Press,
        move |window, cx| request(&(), window, cx),
        cx,
    );
    GpuiStep { title: title.into(), text: Some(line.into()), theme }
        .element(
            "library-locked-title",
            [GpuiStepActions::element(vec![button]).into_any_element()],
        )
        .into_any_element()
}
