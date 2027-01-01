//! A release's storage: where its files are, the change on its way, what needs the person and
//! what the person can do.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LocalizedFailure, StatusTone, StorageActionWords, StorageWords},
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeReleaseDownloadStatus, BridgeReleaseStorageAction, BridgeReleaseStorageBand,
    BridgeReleaseStorageState, BridgeStorageRowStatus, BridgeUploadStep,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton, GpuiNotice, KeptMeasure, NoticeAction, NoticeHeading, NoticeLook,
    Presentations, WindowAction,
};
use bae_gpui_storage_cells::{
    transfer_chip_box, GpuiStorageChip, StorageChipParts, StorageChipRelease,
};
use bae_gpui_storage_manager::{notice_details, MoveFailureNotice, OriginalNotice};
use gpui::{
    div, AnyElement, App, AppContext, AvailableSpace, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Render, SharedString, Size, Styled, Subscription, Window,
};

use crate::GpuiStorageState;

/// Runs one of the storage actions that core offers on the release.
pub(crate) type RunStorageAction = Rc<dyn Fn(BridgeReleaseStorageAction, &mut Window, &mut App)>;

/// Shows the original of the file of this name in the file manager.
pub(crate) type ShowFileOriginal = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// What the band's buttons do with its release.
#[derive(Clone)]
pub struct StorageBandActions {
    pub run: RunStorageAction,
    pub cancel_pin: WindowAction,
    /// Ask again for the pin that waits for an original.
    pub retry_pin: WindowAction,
    /// End the release's failed move to the library's home.
    pub cancel_upload: WindowAction,
    pub show_original: ShowFileOriginal,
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
    retry_pin: FocusHandle,
    move_failure: FocusHandle,
    cancel_upload: FocusHandle,
    upload_failure: FocusHandle,
    original: FocusHandle,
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
    /// The band's laid out height, until its storage, its words or its look change.
    height: KeptMeasure<Pixels>,
    _subscriptions: [Subscription; 3],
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
        let language = cx.observe(&chips.strings, |band: &mut Self, _, cx| band.lay_out_again(cx));
        let appearance = cx.observe(&chips.theme, |band: &mut Self, _, cx| band.lay_out_again(cx));
        let home = cx.observe(&chips.home, |band: &mut Self, _, cx| band.lay_out_again(cx));
        let focus = BandFocus {
            upload: cx.focus_handle(),
            pin: cx.focus_handle(),
            unpin: cx.focus_handle(),
            move_to_this_device: cx.focus_handle(),
            export: cx.focus_handle(),
            save_as: cx.focus_handle(),
            pin_failure: cx.focus_handle(),
            retry_pin: cx.focus_handle(),
            move_failure: cx.focus_handle(),
            cancel_upload: cx.focus_handle(),
            upload_failure: cx.focus_handle(),
            original: cx.focus_handle(),
        };
        let mut band = Self {
            release_id,
            storage,
            chips,
            chip: None,
            presentations,
            actions,
            focus,
            height: KeptMeasure::default(),
            _subscriptions: [language, appearance, home],
        };
        band.follow_transfer(cx);
        band
    }

    /// Show what the release's storage reads as now.
    pub fn show(&mut self, storage: BridgeReleaseStorageBand, cx: &mut Context<Self>) {
        self.storage = storage;
        self.follow_transfer(cx);
        self.lay_out_again(cx);
    }

    fn lay_out_again(&mut self, cx: &mut Context<Self>) {
        self.height.clear();
        cx.notify();
    }

    /// The height the band takes at `width`, for a container that caches it. The chip's room
    /// is its box without the chip, so that no view draws twice in one frame.
    pub(crate) fn laid_out_height(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Pixels {
        if let Some(height) = self.height.get(window) {
            return height;
        }
        let strings = self.chips.strings.read(cx);
        let chip = self.chip.as_ref();
        let chip = chip.map(|_| transfer_chip_box(strings).child("\u{a0}").into_any_element());
        let mut element = div().w(width).child(self.content(chip, cx)).into_any_element();
        let room =
            Size { width: AvailableSpace::Definite(width), height: AvailableSpace::MaxContent };
        let height = element.layout_as_root(room, window, cx).height;
        self.height.keep(height, window);
        height
    }

    fn follow_transfer(&mut self, cx: &mut Context<Self>) {
        let status = match &self.storage.change {
            // The band's notice shows a pin that waits for an original.
            None | Some(BridgeStorageRowStatus::WaitingToPin { .. }) => {
                self.chip = None;
                return;
            }
            Some(status) => status,
        };
        let parts = self.chips.clone();
        let chip = self.chip.get_or_insert_with(|| cx.new(|cx| GpuiStorageChip::new(parts, cx)));
        let release = StorageChipRelease { release_id: &self.release_id, status, long: true };
        chip.update(cx, |chip, cx| chip.bind(release, cx));
    }

    /// A pin or a move to this computer that failed, whose Details say why.
    fn failure(
        &self,
        id: &'static str,
        title: SharedString,
        error: &BridgeError,
        focus: &FocusHandle,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let heading = NoticeHeading::Titled { title: title.clone(), advice: None, listed: vec![] };
        let look = NoticeLook::Filled(Default::default());
        let mut notice = GpuiNotice::new(id, heading, StatusTone::Danger, look);
        notice.details = error.display_error(strings).and_then(|error| {
            notice_details(error, title, None, focus, &self.presentations, &self.chips.strings)
        });
        notice.element(theme, strings, cx)
    }

    fn notices(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Vec<AnyElement> {
        let mut notices = Vec::new();
        if let BridgeReleaseStorageState::OnThisComputer { unavailable: Some(originals) } =
            &self.storage.storage_state
        {
            let (show, file) = (self.actions.show_original.clone(), originals.file_name.clone());
            let notice = OriginalNotice {
                id: "storage-original",
                originals,
                focus: &self.focus.original,
                on_show: Rc::new(move |window, cx| show(file.clone(), window, cx)),
            };
            notices.push(notice.notice(NoticeLook::Filled, strings).element(theme, strings, cx));
        }
        if let Some(failure) = &self.storage.move_failure {
            let notice = MoveFailureNotice {
                id: "storage-upload-failed",
                failure,
                home: self.chips.home.read(cx),
                cancel: &self.focus.cancel_upload,
                details: &self.focus.upload_failure,
                on_cancel: self.actions.cancel_upload.clone(),
                presentations: &self.presentations,
            };
            let notice = notice.notice(NoticeLook::Filled, &self.chips.strings, cx);
            notices.push(notice.element(theme, strings, cx).into_any_element());
        }
        if let Some(BridgeStorageRowStatus::Uploading {
            step: BridgeUploadStep::WaitingForFile { file_name: missing },
        }) = &self.storage.change
        {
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
        if let Some(BridgeReleaseDownloadStatus::Waiting { original }) =
            &self.storage.download_status
        {
            let heading = NoticeHeading::Titled {
                title: StorageWords::waiting_to_pin(strings).into_owned().into(),
                advice: Some(original.text(strings).into()),
                listed: vec![],
            };
            let look = NoticeLook::Filled(Default::default());
            let mut notice =
                GpuiNotice::new("storage-pin-waiting", heading, StatusTone::Warning, look);
            let retry = text!(strings, Localizable, "Retry").into_owned();
            let retry = Control::new("storage-pin-waiting-action", retry, &self.focus.retry_pin);
            let press = self.actions.retry_pin.clone();
            notice.action = Some(NoticeAction::new(retry, move |window, cx| press(window, cx)));
            notices.push(notice.element(theme, strings, cx));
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
        if let Some(error) = &self.storage.move_to_this_device_error {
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
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
            control,
            theme,
            ButtonAction::Press,
            press,
            cx,
        )
    }

    /// The button of an action core offers. A pin that waits its turn, or for an original,
    /// offers its cancel in place of the pin.
    fn action(
        &self,
        action: BridgeReleaseStorageAction,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let queued = matches!(
            self.storage.download_status,
            Some(BridgeReleaseDownloadStatus::Queued | BridgeReleaseDownloadStatus::Waiting { .. })
        );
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
        Self::button(
            id,
            action.label(self.chips.home.read(cx), strings).into_owned().into(),
            focus,
            press,
            theme,
            cx,
        )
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
        div()
            .flex()
            .flex_wrap()
            .gap(ThemeSpace::RELATED)
            .children(actions)
            .child(export)
            .child(save_as)
    }
}

impl GpuiStorageBand {
    /// The band, with `chip` as the change on its way.
    fn content(&self, chip: Option<AnyElement>, cx: &App) -> gpui::Div {
        let theme = self.chips.theme.read(cx).theme();
        let strings = self.chips.strings.read(cx);
        let home = self.chips.home.read(cx);
        let state =
            GpuiStorageState(self.storage.storage_state.clone()).element(home, theme, strings, cx);
        let notices = self.notices(theme, strings, cx);
        let buttons = (!self.storage.transitioning).then(|| self.buttons(theme, strings, cx));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::EDGE)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(state)
                    .children(chip.map(|chip| div().flex_none().child(chip))),
            )
            .children(notices)
            .children(buttons)
    }
}

impl Render for GpuiStorageBand {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let chip = self.chip.clone().map(IntoElement::into_any_element);
        self.content(chip, cx)
    }
}
