//! The Sync page: the state sync is in, with its cause, its fix and when it last finished, then
//! where the library is stored and its restore code. On an S3 library the page replaces the
//! library's key.

use std::{rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LastSyncedWords, StatusTone, StatusWords, SyncWords},
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCountdown, BridgeError, BridgeMemberAccess, BridgeStorageLocation, BridgeSyncFix,
};
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, DeviceTimeZone, RestoreCodeReveal, S3KeyReplacement, Sync as LibrarySync,
    SyncStatusStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, CountdownLine, GpuiButton, GpuiSection, WindowAction,
};
use bae_gpui_components::GpuiRestoreCode;
use bae_gpui_services::{
    cloud_sync_setup::CloudSyncSetup, ui_store::show_error, web_links::open_website,
};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Task, Window,
};

use crate::{
    cloud_home::{CloudHomeKey, GpuiCloudHome},
    gpui_settings_sync_s3_replace_key::GpuiSettingsSyncS3ReplaceKey,
    gpui_settings_sync_setup::{open_error_details, print_restore_code, PrintRestoreCode},
    gpui_sync_status::GpuiSyncStatus,
    pane_column::pane_column,
    settings_pane_parts::SettingsPaneParts,
    sync_fix_button::{SyncFixActions, SyncFixButton, SyncFixParts},
    sync_sign_in::SyncSignIn,
    undone_setup_line::UndoneSetupLine,
};

/// What the Sync page takes from the window and the Library pane.
pub(crate) struct SyncPageParts<S, C> {
    parts: SettingsPaneParts,
    pub(crate) sync: Arc<S>,
    pub(crate) cloud: Arc<C>,
    pub(crate) status: SyncStatusStore,
    pub(crate) config: ConfigStore,
    /// The restore code, which the Library pane keeps and the setup sheet shows too.
    pub(crate) reveal: Entity<RestoreCodeReveal>,
    pub(crate) print: PrintRestoreCode,
    pub(crate) reporter: BugReports,
    pub(crate) zone: Entity<DeviceTimeZone>,
    /// The time that *Last synced* and a countdown are told from.
    pub(crate) now: Rc<dyn Fn() -> SystemTime>,
    pub(crate) actions: SyncFixActions,
    /// Opens the sheet of *Set up sync…*.
    pub(crate) set_up: WindowAction,
}

impl<S, C> SyncPageParts<S, C> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        sync: Arc<S>,
        cloud: Arc<C>,
        status: SyncStatusStore,
        config: ConfigStore,
        reveal: Entity<RestoreCodeReveal>,
        print: PrintRestoreCode,
        reporter: BugReports,
        zone: Entity<DeviceTimeZone>,
        now: Rc<dyn Fn() -> SystemTime>,
        actions: SyncFixActions,
        set_up: WindowAction,
    ) -> Self {
        Self {
            parts,
            sync,
            cloud,
            status,
            config,
            reveal,
            print,
            reporter,
            zone,
            now,
            actions,
            set_up,
        }
    }
}

pub(crate) struct GpuiSettingsSync<S: LibrarySync, C> {
    of: SyncPageParts<S, C>,
    restore_code: Entity<GpuiRestoreCode>,
    /// The S3 key sheet and the line after a save, which go as the page closes.
    key: Entity<S3KeyReplacement>,
    key_sheet_open: bool,
    countdown: Option<(BridgeCountdown, Entity<CountdownLine>)>,
    fix: Option<(BridgeSyncFix, Entity<SyncFixButton<S, C>>)>,
    /// The sign-in that a fix starts, which goes as the page closes.
    sign_in: Entity<SyncSignIn<S, C>>,
    undone: Entity<UndoneSetupLine<S>>,
    set_up: FocusHandle,
    /// The print dialog's request, which closing the page or its window drops.
    printing: Task<()>,
    _subscriptions: [Subscription; 7],
}

impl<S, C> GpuiSettingsSync<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    pub(crate) fn new(
        of: SyncPageParts<S, C>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = cx.new(|_| S3KeyReplacement::default());
        let undone = cx.new(|cx| {
            UndoneSetupLine::new(of.parts.clone(), of.status.clone(), of.sync.clone(), cx)
        });
        let restore_code = Self::restore_code(&of, cx);
        let sign_in = cx.new(|cx| {
            let (parts, sync, cloud) = (of.parts.clone(), of.sync.clone(), of.cloud.clone());
            SyncSignIn::new(parts, sync, cloud, of.reporter.clone(), cx)
        });
        let subscriptions = [
            cx.observe(&of.parts.strings, |page, _, cx| page.name_restore_code(cx)),
            cx.observe(&of.parts.theme, |_, _, cx| cx.notify()),
            cx.observe(of.status.snapshot(), |page, _, cx| page.status_changed(cx)),
            cx.observe(of.status.read_error(), |page, _, cx| page.status_changed(cx)),
            cx.observe(&sign_in, |_, _, cx| cx.notify()),
            cx.observe(of.config.recorded(), |page, _, cx| page.storage_changed(cx)),
            cx.observe_in(&key, window, Self::key_changed),
        ];
        let mut page = Self {
            restore_code,
            key,
            key_sheet_open: false,
            countdown: None,
            fix: None,
            sign_in,
            undone,
            set_up: cx.focus_handle(),
            printing: Task::ready(()),
            _subscriptions: subscriptions,
            of,
        };
        page.storage_changed(cx);
        page.status_changed(cx);
        page
    }

    fn restore_code(of: &SyncPageParts<S, C>, cx: &mut Context<Self>) -> Entity<GpuiRestoreCode> {
        let page = cx.weak_entity();
        let (stack, strings) = (of.parts.presentations.downgrade(), of.parts.strings.clone());
        let reporter = of.reporter.clone();
        cx.new(|cx| {
            GpuiRestoreCode::new(
                of.reveal.clone(),
                of.parts.strings.clone(),
                of.parts.theme.clone(),
                move |code, window, cx| {
                    // A released page has closed.
                    page.update_unless_released(cx, |page, cx| page.print(code, window, cx));
                },
                move |error: &DisplayError, window, cx| {
                    open_error_details(
                        "Open the restore code failure's details",
                        error,
                        error.line.clone().into(),
                        stack.clone(),
                        &strings,
                        &reporter,
                        window,
                        cx,
                    )
                },
                cx,
            )
        })
    }

    /// Makes the restore code of a library with recorded storage, which the code names, and
    /// words its section for that storage.
    fn storage_changed(&mut self, cx: &mut Context<Self>) {
        if self.of.config.syncs(cx) {
            let (sync, unanswered) = (self.of.sync.clone(), self.of.parts.unanswered());
            self.of.reveal.update(cx, |reveal, cx| reveal.ensure_open(sync, unanswered, cx));
        }
        self.name_restore_code(cx);
    }

    /// The restore code's heading, and whether an S3 key has to come with the code.
    fn name_restore_code(&mut self, cx: &mut Context<Self>) {
        let strings = self.of.parts.strings.read(cx);
        let title: SharedString = text!(strings, Localizable, "Restore code").into_owned().into();
        let needs_s3_key =
            matches!(self.of.config.storage(cx), Some(BridgeStorageLocation::S3 { .. }));
        self.restore_code.update(cx, |code, cx| {
            code.title = Some(title);
            code.needs_s3_key = needs_s3_key;
            cx.notify();
        });
        cx.notify();
    }

    /// Print the restore code's page, and say in the window why it did not print.
    fn print(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(location) = self.of.config.storage(cx).cloned() else {
            let detail = "The Sync page offers Print for a library with no storage recorded";
            self.of.reporter.report("Print the restore code", detail);
            let parts = &self.of.parts;
            let window = window.window_handle().window_id();
            show_error(&parts.ui, &parts.strings, window, &BridgeError::internal(detail), None, cx);
            return;
        };
        let parts = &self.of.parts;
        self.printing = print_restore_code(
            &self.of.print,
            code,
            &location,
            parts.ui.clone(),
            parts.strings.clone(),
            window,
            cx,
        );
    }

    /// Makes the countdown and the fix's button of what the status says now, and drops those of
    /// what it said before.
    fn status_changed(&mut self, cx: &mut Context<Self>) {
        let shown = self.of.status.shown(cx);
        let countdown = shown.and_then(|shown| shown.cause_countdown()).cloned();
        let fix = shown.and_then(|shown| shown.fix.clone());
        if countdown.as_ref() != self.countdown.as_ref().map(|(shown, _)| shown) {
            let (strings, theme) = (self.of.parts.strings.clone(), self.of.parts.theme.clone());
            let reporter = self.of.reporter.clone();
            let report: Rc<dyn Fn(AppBug)> =
                Rc::new(move |bug| reporter.report("Count down to the next sync", bug));
            self.countdown = countdown.map(|countdown| {
                let now = (self.of.now)();
                let line = cx.new(|cx| {
                    CountdownLine::new(
                        countdown.clone(),
                        &GpuiThemeTextStyle::DETAIL,
                        GpuiThemeColor::TEXT_SECONDARY,
                        strings.clone(),
                        theme.clone(),
                        now,
                        report.clone(),
                        cx,
                    )
                });
                (countdown, line)
            });
        }
        if fix.as_ref() != self.fix.as_ref().map(|(shown, _)| shown) {
            let of = self.fix_parts();
            let reporter = self.of.reporter.clone();
            self.fix = fix.map(|fix| {
                let button = cx.new(|cx| SyncFixButton::new(fix.clone(), of, reporter, cx));
                (fix, button)
            });
        }
        cx.notify();
    }

    fn fix_parts(&self) -> SyncFixParts<S, C> {
        let key = self.key.downgrade();
        SyncFixParts::new(
            self.of.parts.clone(),
            self.of.sync.clone(),
            self.sign_in.clone(),
            self.of.zone.clone(),
            self.of.actions.clone(),
            Rc::new(move |_, cx| {
                // A released page has closed.
                key.update_unless_released(cx, |key, cx| key.open(cx));
            }),
        )
    }

    fn key_changed(
        &mut self,
        key: Entity<S3KeyReplacement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = key.read(cx).is_open();
        if std::mem::replace(&mut self.key_sheet_open, open) != open && open {
            GpuiSettingsSyncS3ReplaceKey::present(
                self.of.parts.clone(),
                key,
                self.of.sync.clone(),
                window,
                cx,
            );
        }
        cx.notify();
    }

    /// The state, or that it couldn't be read; nothing until it is first read.
    fn status(&self, cx: &App) -> Option<GpuiSyncStatus> {
        let strings = self.of.parts.strings.read(cx);
        if self.of.status.unreadable(cx) {
            let status = text!(strings, Localizable, "Could not read sync status");
            let cause = text!(strings, Core, "ui.gpui.sync.status_unreadable");
            return Some(GpuiSyncStatus {
                status: status.into_owned().into(),
                tone: Some(StatusTone::Danger),
                cause: Some(cause.into_owned().into()),
                countdown: None,
                fix: self.under_cause(None, cx),
                last_synced: None,
            });
        }
        let shown = self.of.status.shown(cx)?;
        // Core words no cause and names no fix for a library with no cloud home.
        let no_cloud_home = !self.of.status.has_cloud_home(cx);
        let status = shown.status_line(strings).into_owned().into();
        // A state that is neither good nor wrong has no color and no dot.
        let tone = Some(shown.status_tone()).filter(|tone| *tone != StatusTone::Neutral);
        let cause = if no_cloud_home {
            Some(text!(strings, Core, "ui.gpui.sync.set_up_cause"))
        } else {
            let zone = self.of.zone.read(cx).snapshot();
            shown.cause_line((self.of.now)(), zone.as_ref(), strings)
        };
        let cause = cause.map(|cause| cause.into_owned().into());
        let last_synced = shown.last_synced_line((self.of.now)(), strings).map(SharedString::from);
        let countdown = self.countdown.as_ref().map(|(_, line)| CountdownLine::element(line, cx));
        let button = if no_cloud_home {
            Some(self.set_up_button(cx))
        } else {
            self.fix.as_ref().map(|(_, button)| button.clone().into_any_element())
        };
        let fix = self.under_cause(button, cx);
        Some(GpuiSyncStatus { status, tone, cause, countdown, fix, last_synced })
    }

    /// What shows under the cause: `button`, then the sign-in's steps or failure, which stay
    /// while core offers no fix. None when there is neither.
    fn under_cause(&self, button: Option<AnyElement>, cx: &App) -> Option<AnyElement> {
        if !self.sign_in.read(cx).has_content() {
            return button;
        }
        let column = div().w_full().flex().flex_col().gap(ThemeSpace::RELATED);
        Some(column.children(button).child(self.sign_in.clone()).into_any_element())
    }

    fn set_up_button(&self, cx: &App) -> AnyElement {
        let theme = self.of.parts.theme.read(cx).theme();
        let strings = self.of.parts.strings.read(cx);
        let label = text!(strings, Localizable, "Set up sync…").into_owned();
        let set_up = self.of.set_up.clone();
        div()
            .flex()
            .child(
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("sync-set-up", label, &self.set_up),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| set_up(window, cx),
                        cx,
                    ),
            )
            .into_any_element()
    }

    /// The key this computer uses, when the library is on S3 and it has an access key.
    fn access_key(&self, location: &BridgeStorageLocation, cx: &App) -> Option<CloudHomeKey> {
        if !matches!(location, BridgeStorageLocation::S3 { .. }) {
            return None;
        }
        let Some(BridgeMemberAccess::S3AccessKey { access_key_id }) =
            self.of.config.storage_access(cx)
        else {
            return None;
        };
        let line = self.key.read(cx).line().cloned();
        let (replace, dismiss) = (self.key.clone(), self.key.clone());
        let (stack, strings) =
            (self.of.parts.presentations.downgrade(), self.of.parts.strings.clone());
        let reporter = self.of.reporter.clone();
        Some(CloudHomeKey {
            id: access_key_id.into(),
            line,
            replace: Rc::new(move |_, cx| replace.update(cx, |key, cx| key.open(cx))),
            dismiss_line: Rc::new(move |_, cx| dismiss.update(cx, |key, cx| key.dismiss_line(cx))),
            open_causes: Rc::new(move |title, error, window, cx| {
                open_error_details(
                    "Open the S3 key failure's details",
                    error,
                    title,
                    stack.clone(),
                    &strings,
                    &reporter,
                    window,
                    cx,
                )
            }),
        })
    }
}

impl<S, C> Render for GpuiSettingsSync<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.of.parts.theme.read(cx).theme();
        let status = self.status(cx);
        let strings_entity = self.of.parts.strings.clone();
        let location = self.of.config.storage(cx).cloned();
        let key = location.as_ref().and_then(|location| self.access_key(location, cx));
        let undone = self
            .of
            .status
            .snapshot()
            .read(cx)
            .as_ref()
            .is_some_and(|snapshot| snapshot.undone_setup.is_some());
        let status = status.map(|status| {
            strings_entity.update(cx, |strings, cx| status.element(theme, strings, window, cx))
        });
        let bare = |content| GpuiSection { eyebrow: None, title: None, content, footer: None };
        let undone = undone.then(|| self.undone.clone().into_any_element());
        let mut sections: Vec<_> = [undone, status].into_iter().flatten().map(bare).collect();
        if let Some(location) = location {
            let home = GpuiCloudHome {
                id: "sync-cloud-home".into(),
                location,
                key,
                bugs: self.of.reporter.clone(),
                open_page: Rc::new(open_website),
            };
            sections.push(
                strings_entity.update(cx, |strings, cx| home.section(theme, strings, window, cx)),
            );
            sections.push(bare(self.restore_code.clone().into_any_element()));
        }
        pane_column("settings-pane-sync", sections, theme, cx)
    }
}
