//! The screens the main window shows besides the welcome and the open library.
use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{text, theme::GpuiTheme, BridgeMessage};
#[cfg(all(feature = "dev-reset", unix))]
use bae_gpui_bae_kit_services::LibrarySetupSteps;
use bae_gpui_bae_kit_services::{
    LibraryBootstrapHost, LibraryClosingSteps, LibraryOpenProgress, RestoreFinishing,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::{GpuiProgressContainer, GpuiStep, GpuiStepActions};
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_welcome_screen::{GpuiWelcomeReset, ResetChoice, ResetPrompt};
use gpui::{AnyElement, App, Context, Entity, IntoElement, Window};

use crate::{startup_failure::StartupFailure, RootView};

/// What the main window shows: what it waits on, or the window's home.
pub(super) enum AppScreen<H: LibraryBootstrapHost> {
    Loading(LoadingWork),
    StartupFailure(Entity<StartupFailure>),
    /// Nothing else is up: the open library when one is open, else the welcome.
    Home,
    KeychainLocked {
        library_id: String,
    },
    /// This computer's copy of the library can't be used until a reset loads it again: core
    /// offers one, or finishing one that stopped partway failed.
    ResetRequired {
        library_id: String,
        prompt: ResetPrompt,
    },
    /// The person restores over this computer's copy with their current restore code, which the
    /// welcome asks for over the closed library, saying `warning` first.
    RestoreRequired {
        library_id: String,
        warning: BridgeMessage,
    },
    /// A restore of this computer's copy stopped partway. The welcome shows core finishing it, or
    /// asks for the person's current restore code once that stopped.
    RestoreUnfinished {
        library_id: String,
        finishing: RestoreFinishing<H>,
    },
}

/// What the loading screen waits on, which it names while no step of it runs.
pub(super) enum LoadingWork {
    /// Reading which libraries this computer holds, at launch.
    FindingLibraries,
    Opening(ProgressScreen<Rc<LibraryOpenProgress>>),
    /// Opening a library that a create, restore, join or reset prepared.
    OpeningPrepared(Entity<GpuiProgressContainer>),
    Closing(ProgressScreen<LibraryClosingSteps>),
    /// Resetting this computer's copy of a library.
    Resetting(Entity<GpuiProgressContainer>),
    /// A development build's dev reset, which makes a library.
    #[cfg(all(feature = "dev-reset", unix))]
    SettingUp(ProgressScreen<LibrarySetupSteps>),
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
            Self::OpeningPrepared(view) | Self::Resetting(view) => Some(view),
            #[cfg(all(feature = "dev-reset", unix))]
            Self::SettingUp(progress) => Some(&progress.view),
        }
    }
}

/// The keychain is locked: the person unlocks the computer and tries the open again.
pub(super) fn keychain_locked<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    view: &RootView<H>,
    theme: GpuiTheme,
    cx: &mut Context<RootView<H>>,
) -> AnyElement {
    let strings = view.strings.read(cx);
    let title = text!(strings, Localizable, "Library locked").into_owned();
    let line = text!(strings, Core, "ui.gpui.library_locked.line").into_owned();
    let retry_label = text!(strings, Localizable, "Try again");
    let request = cx.listener(|root, _: &(), _, cx| root.retry_locked_open(cx));
    let button = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
        .element(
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

/// The screen that asks to reset this computer's copy of a library, or to finish a reset that
/// stopped partway.
pub(super) fn reset<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    view: &RootView<H>,
    library_id: &str,
    prompt: &ResetPrompt,
    theme: GpuiTheme,
    cx: &mut Context<RootView<H>>,
) -> AnyElement {
    let library_id = library_id.to_owned();
    let weak = cx.entity().downgrade();
    let asked = prompt.clone();
    let choose = Rc::new(move |choice: ResetChoice, _: &mut Window, cx: &mut App| {
        // A released screen has nothing left to reset.
        weak.update_unless_released(cx, |root, cx| {
            root.reset_chosen(&library_id, asked.clone(), choice, cx)
        });
    });
    GpuiWelcomeReset {
        prompt: prompt.clone(),
        error: view.load_error(cx).cloned(),
        choose,
        stack: view.presentations.clone(),
        theme,
        strings: view.strings.clone(),
    }
    .into_any_element()
}
