//! A release's storage: where its files are, the change on its way, what needs the person and
//! what the person can do.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone, StorageActionWords, StorageWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeDownloadEntryStep, BridgeMoveToThisDeviceStatus, BridgeReleaseDownloadStatus,
    BridgeReleaseStorageAction, BridgeReleaseStorageBand, BridgeStorageRowStatus,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    GpuiButton, GpuiNotice, NoticeHeading, NoticeLook, Presentations, WindowAction,
};
use bae_gpui_storage_cells::{GpuiStorageChip, StorageChipParts, StorageChipRelease};
use bae_gpui_storage_manager::notice_details;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, AppContext, Context, Entity, FocusHandle,
    IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Window,
};

use crate::GpuiStorageState;

/// Runs one of the storage actions that core offers on the release.
pub(crate) type RunStorageAction = Rc<dyn Fn(BridgeReleaseStorageAction, &mut Window, &mut App)>;

/// What the band's buttons do with its release.
#[derive(Clone)]
pub struct StorageBandActions {
    pub run: RunStorageAction,
    pub cancel_pin: WindowAction,
    pub export: WindowAction,
    pub save_as: WindowAction,
}

struct BandFocus {
    upload: FocusHandle,
    pin: FocusHandle,
    unpin: FocusHandle,
    move_to_this_device: FocusHandle,
    export: FocusHandle,
    save_as: FocusHandle,
    pin_failure: FocusHandle,
    move_failure: FocusHandle,
}

/// The state a release rests in and at most one chip for the change on its way, a notice for
/// what needs the person, and the storage actions core offers. The actions hide while a change
/// is under way.
pub struct GpuiStorageBand {
    release_id: String,
    storage: BridgeReleaseStorageBand,
    chips: StorageChipParts,
    /// The chip of the change on its way, which follows the bytes as they move.
    chip: Option<Entity<GpuiStorageChip>>,
    presentations: Entity<Presentations>,
    actions: StorageBandActions,
    focus: BandFocus,
    _subscriptions: [Subscription; 2],
}

/// The status of the change on the release's way, as its chip words it. A release at rest, or
/// one whose pin or move failed, has none.
fn transfer(storage: &BridgeReleaseStorageBand) -> Option<BridgeStorageRowStatus> {
    if storage.upload.is_some() {
        return Some(BridgeStorageRowStatus::Uploading);
    }
    match storage.download_status {
        Some(BridgeReleaseDownloadStatus::Queued) => {
            return Some(BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Queued });
        }
        Some(BridgeReleaseDownloadStatus::Downloading) => {
            return Some(BridgeStorageRowStatus::Pinning {
                step: BridgeDownloadEntryStep::Running,
            });
        }
        Some(
            BridgeReleaseDownloadStatus::Downloaded
            | BridgeReleaseDownloadStatus::Available
            | BridgeReleaseDownloadStatus::Failed { .. },
        )
        | None => {}
    }
    let step = match storage.move_to_this_device {
        Some(BridgeMoveToThisDeviceStatus::Queued) => BridgeDownloadEntryStep::Queued,
        Some(BridgeMoveToThisDeviceStatus::Making) => BridgeDownloadEntryStep::Running,
        Some(BridgeMoveToThisDeviceStatus::Failed { .. }) | None => return None,
    };
    Some(BridgeStorageRowStatus::MovingToThisDevice { step })
}

impl GpuiStorageBand {
    pub fn new(
        release_id: String,
        storage: BridgeReleaseStorageBand,
        chips: StorageChipParts,
        presentations: Entity<Presentations>,
        actions: StorageBandActions,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = cx.observe(&chips.strings, |_, _, cx| cx.notify());
        let appearance = cx.observe(&chips.theme, |_, _, cx| cx.notify());
        let focus = BandFocus {
            upload: cx.focus_handle(),
            pin: cx.focus_handle(),
            unpin: cx.focus_handle(),
            move_to_this_device: cx.focus_handle(),
            export: cx.focus_handle(),
            save_as: cx.focus_handle(),
            pin_failure: cx.focus_handle(),
            move_failure: cx.focus_handle(),
        };
        let mut band = Self {
            release_id,
            storage,
            chips,
            chip: None,
            presentations,
            actions,
            focus,
            _subscriptions: [language, appearance],
        };
        band.follow_transfer(cx);
        band
    }

    /// Show what the release's storage reads as now.
    pub fn show(&mut self, storage: BridgeReleaseStorageBand, cx: &mut Context<Self>) {
        self.storage = storage;
        self.follow_transfer(cx);
        cx.notify();
    }

    fn follow_transfer(&mut self, cx: &mut Context<Self>) {
        let Some(status) = transfer(&self.storage) else {
            self.chip = None;
            return;
        };
        let parts = self.chips.clone();
        let chip = self.chip.get_or_insert_with(|| cx.new(|cx| GpuiStorageChip::new(parts, cx)));
        let release = StorageChipRelease {
            release_id: &self.release_id,
            upload: self.storage.upload.as_ref(),
            status: &status,
            long: true,
        };
        chip.update(cx, |chip, cx| chip.bind(release, cx));
    }

    /// A pin or a move to this computer that failed, whose Details say why.
    fn failure(
        &self,
        id: &'static str,
        title: SharedString,
        error: &str,
        focus: &FocusHandle,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let heading = NoticeHeading::Titled { title: title.clone(), advice: None, listed: vec![] };
        let look = NoticeLook::Filled(Default::default());
        let mut notice = GpuiNotice::new(id, heading, StatusTone::Danger, look);
        notice.details = notice_details(
            DisplayError::new(error.to_owned()),
            title,
            None,
            focus,
            &self.presentations,
            &self.chips.strings,
        );
        notice.element(theme, strings, cx)
    }

    fn notices(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Vec<AnyElement> {
        let mut notices = Vec::new();
        let missing = self.storage.upload.as_ref().and_then(|upload| upload.missing.as_ref());
        if let Some(missing) = missing {
            let heading = NoticeHeading::Titled {
                title: text!(strings, Localizable, "%@ is missing", missing).into_owned().into(),
                advice: Some(
                    text!(strings, Localizable, "Restore it to finish uploading.")
                        .into_owned()
                        .into(),
                ),
                listed: vec![],
            };
            let look = NoticeLook::Filled(Default::default());
            notices.push(
                GpuiNotice::new("storage-missing", heading, StatusTone::Warning, look)
                    .element(theme, strings, cx),
            );
        }
        if let Some(BridgeReleaseDownloadStatus::Failed { error }) = &self.storage.download_status {
            let title = text!(strings, Localizable, "Could not pin").into_owned().into();
            let focus = &self.focus.pin_failure;
            notices.push(self.failure(
                "storage-pin-failed",
                title,
                error,
                focus,
                theme,
                strings,
                cx,
            ));
        }
        if let Some(BridgeMoveToThisDeviceStatus::Failed { error }) =
            &self.storage.move_to_this_device
        {
            let title = StorageWords::failed(strings).into_owned().into();
            let focus = &self.focus.move_failure;
            notices.push(self.failure(
                "storage-move-failed",
                title,
                error,
                focus,
                theme,
                strings,
                cx,
            ));
        }
        notices
    }

    fn button(
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        press: WindowAction,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let control = Control::new(id, label, focus);
        let press = move |window: &mut Window, cx: &mut App| press(window, cx);
        GpuiButton::default().element(control, theme, ButtonAction::Press, press, cx)
    }

    /// The button of an action core offers. A pin that waits its turn offers its cancel in
    /// place of the pin.
    fn action(
        &self,
        action: BridgeReleaseStorageAction,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let queued = self.storage.download_status == Some(BridgeReleaseDownloadStatus::Queued);
        let (id, focus) = match action {
            BridgeReleaseStorageAction::Upload => ("storage-move-to-cloud", &self.focus.upload),
            BridgeReleaseStorageAction::Pin if queued => {
                let label = text!(strings, Localizable, "Cancel pinning").into_owned().into();
                let press = self.actions.cancel_pin.clone();
                return Self::button(
                    "storage-cancel-pinning",
                    label,
                    &self.focus.pin,
                    press,
                    theme,
                    cx,
                );
            }
            BridgeReleaseStorageAction::Pin => ("storage-pin", &self.focus.pin),
            BridgeReleaseStorageAction::Unpin => ("storage-unpin", &self.focus.unpin),
            BridgeReleaseStorageAction::MoveToThisDevice => {
                ("storage-move-to-this-device", &self.focus.move_to_this_device)
            }
        };
        let run = self.actions.run.clone();
        let press: WindowAction = Rc::new(move |window, cx| run(action, window, cx));
        Self::button(id, action.label(strings).into_owned().into(), focus, press, theme, cx)
    }

    /// The actions core offers, then Export and Save as, which change nothing and so go with
    /// every release.
    fn buttons(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> gpui::Div {
        let actions = self.storage.storage_actions.iter();
        let actions = actions.map(|&action| self.action(action, theme, strings, cx));
        let export = Self::button(
            "storage-export",
            text!(strings, Localizable, "Export…").into_owned().into(),
            &self.focus.export,
            self.actions.export.clone(),
            theme,
            cx,
        );
        let save_as = Self::button(
            "storage-save-as",
            text!(strings, Localizable, "Save as…").into_owned().into(),
            &self.focus.save_as,
            self.actions.save_as.clone(),
            theme,
            cx,
        );
        TextDirection::translated(strings)
            .row(div())
            .flex_wrap()
            .gap(ThemeSpace::RELATED)
            .children(actions)
            .child(export)
            .child(save_as)
    }
}

impl Render for GpuiStorageBand {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.chips.theme.read(cx).theme();
        let strings = self.chips.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let state = GpuiStorageState(self.storage.storage_state).element(theme, strings, cx);
        // Why this computer can't play the release.
        let unplayable = self.storage.unplayable_line.as_ref().map(|line| {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shot_text(SharedString::from(strings.message(line).into_owned()), cx))
        });
        let notices = self.notices(theme, strings, cx);
        let buttons = (!self.storage.transitioning).then(|| self.buttons(theme, strings, cx));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::EDGE)
            .when(direction.is_rtl(), |band| band.text_right())
            .child(
                direction
                    .row(div())
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(state)
                    .children(self.chip.clone().map(|chip| div().flex_none().child(chip))),
            )
            .children(notices)
            .children(unplayable)
            .children(buttons)
    }
}
