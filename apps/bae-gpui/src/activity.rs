//! The Activity panel: what bae needs the person for and what it is moving.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone, SubsonicNotRunningWords},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeSubsonicNotRunning, BridgeSubsonicStatus,
};
use bae_gpui_bae_kit_services::{
    ActivityProblemId, ActivityProblems, AppProblem, DeviceTimeZone, LaunchProblems,
    SyncActivityStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, GpuiNotice, GpuiPopover, GpuiSection, NoticeAction, NoticeButtons, NoticeDetails,
    NoticeDismiss, NoticeHeading, NoticeLook, NoticeOpening, NoticeRow, Presentations,
    WindowAction,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_services::{
    load_error::LoadError,
    network_names::{NetworkNamesRead, ReadNetworkNames},
    settings_navigation::{SettingsNavigation, SettingsPage},
    subsonic_store::SubsonicStore,
};
use bae_gpui_storage_manager::{QueuePauses, StorageBarLook};
use gpui::{
    div, AnyElement, App, AppContext, Context, Div, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::transfer_line::{GpuiTransferLine, TransferLineKind};

/// What the Activity button and its panel show, and where their actions go.
#[derive(Clone)]
pub struct ActivityParts {
    pub activity: SyncActivityStore,
    pub subsonic: Entity<SubsonicStore>,
    /// What launch found wrong.
    pub launch: LaunchProblems,
    /// The library that failed to load while another stayed open.
    pub library_load: Entity<Option<LoadError>>,
    pub read_names: ReadNetworkNames,
    pub stack: Entity<Presentations>,
    pub navigation: Entity<SettingsNavigation>,
    /// Shows the Settings window, on the page `navigation` has selected.
    pub open_settings: WindowAction,
    pub open_storage_manager: WindowAction,
    pub look: StorageBarLook,
    /// The zone a queue's line words a retry's time in.
    pub time_zone: Entity<DeviceTimeZone>,
}

impl ActivityParts {
    /// The app's own problems, in the app's language.
    fn app_problems(&self, strings: &Strings, cx: &App) -> Vec<AppProblem> {
        let load = self.library_load.read(cx).as_ref().map(|load| load.problem(strings));
        self.launch.sign_in_problem(strings).into_iter().chain(load).collect()
    }

    /// List in `problems` the ones there are now, and say whether they are others than before.
    fn list_problems(&self, problems: &mut ActivityProblems, cx: &App) -> bool {
        problems.update(
            &self.app_problems(self.look.strings.read(cx), cx),
            self.activity.indicator().read(cx).as_ref(),
            self.activity.error(cx),
            &self.subsonic.read(cx).view().status,
        )
    }

    /// List the problems again with each change of `store`.
    fn relist_with<T: 'static>(&self, store: &Entity<T>, cx: &mut Context<ActivityProblems>) {
        let parts = self.clone();
        cx.observe(store, move |problems, _, cx| {
            if parts.list_problems(problems, cx) {
                cx.notify();
            }
        })
        .detach();
    }
}

/// The problems of `parts`, kept listed as its stores change, with the ones the person dismissed.
pub fn activity_problems(parts: &ActivityParts, cx: &mut App) -> Entity<ActivityProblems> {
    cx.new(|cx| {
        let mut problems = ActivityProblems::default();
        parts.list_problems(&mut problems, cx);
        parts.relist_with(parts.activity.indicator(), cx);
        parts.relist_with(parts.activity.failures(), cx);
        parts.relist_with(&parts.subsonic, cx);
        parts.relist_with(&parts.library_load, cx);
        problems
    })
}

/// The problems not dismissed first, then the transfer lines with a button to the Storage Manager
/// under them, or that everything is up to date.
pub struct GpuiActivity {
    parts: ActivityParts,
    problems: Entity<ActivityProblems>,
    /// Closes the popover the panel is in, before what opens another face runs.
    close: WindowAction,
    lines: [(TransferLineKind, Entity<GpuiTransferLine>); 5],
    /// Which of `lines` the panel last found showing.
    shown: [bool; 5],
    /// The name of the network last found gone.
    names: Entity<NetworkNamesRead<Option<String>>>,
    /// The keyboard places of each problem's row.
    focuses: HashMap<ActivityProblemId, ProblemFocus>,
    storage_manager_focus: FocusHandle,
    focus: FocusHandle,
}

impl GpuiActivity {
    pub fn new(
        parts: ActivityParts,
        pauses: QueuePauses,
        problems: Entity<ActivityProblems>,
        close: WindowAction,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&problems, |_, _, cx| cx.notify()).detach();
        // Sync's failure and the status read's are worded from the store.
        cx.observe(parts.activity.indicator(), |_, _, cx| cx.notify()).detach();
        cx.observe(parts.activity.failures(), |_, _, cx| cx.notify()).detach();
        cx.observe(parts.activity.syncing(), Self::lines_changed).detach();
        cx.observe(parts.activity.uploads(), Self::lines_changed).detach();
        cx.observe(parts.activity.pins(), Self::lines_changed).detach();
        cx.observe(parts.activity.moving_to_this_device(), Self::lines_changed).detach();
        cx.observe(parts.activity.metadata(), Self::lines_changed).detach();
        cx.observe(&parts.subsonic, |panel, _, cx| {
            panel.read_network_name(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&parts.look.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.look.theme, |_, _, cx| cx.notify()).detach();
        let names = cx.new(|_| NetworkNamesRead::new(parts.read_names.clone()));
        cx.observe(&names, |_, _, cx| cx.notify()).detach();
        let lines = TransferLineKind::ALL.map(|kind| {
            let line = cx.new(|cx| {
                GpuiTransferLine::new(
                    kind,
                    parts.activity.clone(),
                    pauses.clone(),
                    parts.look.clone(),
                    parts.time_zone.clone(),
                    cx,
                )
            });
            (kind, line)
        });
        let shown = shown_lines(&parts.activity, cx);
        let mut panel = Self {
            shown,
            parts,
            problems,
            close,
            lines,
            names,
            focuses: HashMap::new(),
            storage_manager_focus: cx.focus_handle(),
            focus: cx.focus_handle(),
        };
        panel.read_network_name(cx);
        panel
    }

    /// The panel's handle, which takes the keys when its popover opens.
    pub(crate) fn focus(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// Draws the panel again when a line comes or goes; a line that stays renders itself.
    fn lines_changed<T>(&mut self, _: Entity<T>, cx: &mut Context<Self>) {
        let shown = shown_lines(&self.parts.activity, cx);
        if self.shown != shown {
            self.shown = shown;
            cx.notify();
        }
    }

    /// Reads the name of the network the Subsonic server waits for, unless it was already asked
    /// for.
    fn read_network_name(&mut self, cx: &mut Context<Self>) {
        let gone = match &self.parts.subsonic.read(cx).view().status {
            BridgeSubsonicStatus::NotRunning { causes, .. } => {
                causes.iter().find_map(|cause| match cause {
                    BridgeSubsonicNotRunning::NetworkGone { interface } => Some(interface.clone()),
                    _ => None,
                })
            }
            BridgeSubsonicStatus::Off | BridgeSubsonicStatus::Running { .. } => None,
        };
        let interfaces = gone.iter().cloned().collect();
        self.names.update(cx, |names, cx| names.ask(gone, interfaces, cx));
    }

    /// The row of `id`, or nothing when the store it reads no longer has what it says.
    fn problem(&mut self, id: ActivityProblemId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let focus = self
            .focuses
            .entry(id)
            .or_insert_with(|| ProblemFocus {
                dismiss: cx.focus_handle(),
                causes: cx.focus_handle(),
                action: cx.focus_handle(),
            })
            .clone();
        let strings = self.parts.look.strings.read(cx);
        let problems = self.problems.clone();
        let dismiss = NoticeDismiss {
            focus: focus.dismiss,
            press: Rc::new(move |_, cx| {
                problems.update(cx, |problems, cx| {
                    problems.dismiss(id);
                    cx.notify();
                })
            }),
        };
        let row = |buttons| NoticeLook::Quiet(NoticeRow { buttons, dismiss: Some(dismiss) });
        let (heading, tone, buttons, shown, advice, action) = match id {
            ActivityProblemId::SignInSettings | ActivityProblemId::LibraryLoad => {
                let problem =
                    self.parts.app_problems(strings, cx).into_iter().find(|p| p.id == id)?;
                let shown = problem.error.display_error(strings)?;
                let title: SharedString = problem.title.into();
                let advice: Option<SharedString> = problem.advice.map(Into::into);
                let heading =
                    NoticeHeading::Titled { title, advice: advice.clone(), listed: Vec::new() };
                (heading, StatusTone::Danger, NoticeButtons::Inline, shown, advice, None)
            }
            ActivityProblemId::SyncStatusUnread => {
                let shown = self.parts.activity.error(cx)?.display_error(strings)?;
                let title: SharedString =
                    text!(strings, Localizable, "Could not read sync status").into_owned().into();
                let heading = NoticeHeading::Titled { title, advice: None, listed: Vec::new() };
                (heading, StatusTone::Danger, NoticeButtons::Inline, shown, None, None)
            }
            ActivityProblemId::SyncFailure => {
                let indicator = self.parts.activity.indicator().read(cx).as_ref()?;
                let shown = indicator.failure.as_ref()?.display_error(strings)?;
                let label = text!(strings, Core, "core.activity.open_settings").into_owned();
                let action = self.settings_action(
                    "activity-sync-settings",
                    label,
                    SettingsPage::Library,
                    &focus.action,
                );
                let heading = NoticeHeading::Line(shown.line.clone().into());
                (heading, StatusTone::Warning, NoticeButtons::Below, shown, None, Some(action))
            }
            ActivityProblemId::FullDisk => {
                let indicator = self.parts.activity.indicator().read(cx).as_ref()?;
                let shown = indicator.full_disk.as_ref()?.display_error(strings)?;
                let title: SharedString =
                    text!(strings, Core, "core.activity.change_not_saved").into_owned().into();
                let heading = NoticeHeading::Titled { title, advice: None, listed: Vec::new() };
                (heading, StatusTone::Danger, NoticeButtons::Inline, shown, None, None)
            }
            ActivityProblemId::SubsonicNotRunning => {
                let BridgeSubsonicStatus::NotRunning { causes, tone } =
                    &self.parts.subsonic.read(cx).view().status
                else {
                    return None;
                };
                let title =
                    text!(strings, Localizable, "Subsonic server is not running").into_owned();
                let lines = causes
                    .iter()
                    .map(|cause| {
                        cause.line(strings, |interface| {
                            Some(self.names.read(cx).name(interface).to_owned())
                        })
                    })
                    .collect::<Vec<_>>();
                let mut shown = DisplayError::new(title.clone());
                shown.detail = Some(lines.join("\n"));
                let label = text!(strings, Localizable, "Open Subsonic settings").into_owned();
                let action = self.settings_action(
                    "activity-subsonic-settings",
                    label,
                    SettingsPage::Subsonic,
                    &focus.action,
                );
                let heading =
                    NoticeHeading::Titled { title: title.into(), advice: None, listed: Vec::new() };
                (heading, StatusTone::from(*tone), NoticeButtons::Below, shown, None, Some(action))
            }
        };
        let title: SharedString = match &heading {
            NoticeHeading::Line(line) => line.clone(),
            NoticeHeading::Titled { title, .. } => title.clone(),
        };
        let stack = self.parts.stack.downgrade();
        let open = error_details_opener(&shown, title, advice, stack, &self.parts.look.strings);
        let mut notice = GpuiNotice::new(
            SharedString::from(format!("activity-problem-{id:?}")),
            heading,
            tone,
            row(buttons),
        );
        notice.action = action;
        notice.details = open.map(|open| {
            let close = self.close.clone();
            NoticeDetails {
                opening: NoticeOpening::Row,
                focus: focus.causes,
                tab_stop: true,
                open: Rc::new(move |window, cx| {
                    close(window, cx);
                    open(window, cx);
                }),
            }
        });
        let theme = self.parts.look.theme.read(cx).theme();
        Some(notice.element(theme, strings, cx))
    }

    /// The button that closes the panel and opens Settings on `page`.
    fn settings_action(
        &self,
        id: &'static str,
        label: String,
        page: SettingsPage,
        focus: &FocusHandle,
    ) -> NoticeAction {
        let close = self.close.clone();
        let navigation = self.parts.navigation.clone();
        let open = self.parts.open_settings.clone();
        NoticeAction::new(Control::new(id, label, focus), move |window, cx| {
            close(window, cx);
            navigation.update(cx, |navigation, cx| {
                navigation.select(page);
                cx.notify();
            });
            open(window, cx);
        })
    }

    /// A titled box of `rows`, spaced as a settings pane's sections.
    fn section(
        &self,
        title: Option<SharedString>,
        rows: Vec<AnyElement>,
        window: &Window,
        cx: &App,
    ) -> Div {
        let theme = self.parts.look.theme.read(cx).theme();
        let strings = self.parts.look.strings.read(cx);
        let rows = rows
            .into_iter()
            .map(|row| BoxRow::Control(div().px(ThemeSpace::GROUP).child(row).into_any_element()))
            .collect();
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        let section = GpuiSection { eyebrow: None, title, content, footer: None };
        section.element(theme, cx).mt(ThemeSpace::GROUP + ThemeSpace::LINE)
    }

    fn open_storage_manager(&self, cx: &App) -> Div {
        let strings = self.parts.look.strings.read(cx);
        let label = text!(strings, Localizable, "Open storage manager").into_owned();
        let close = self.close.clone();
        let open = self.parts.open_storage_manager.clone();
        let button =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Small, ButtonTone::Inherited)
                .element(
                    Control::new("activity-storage-manager", label, &self.storage_manager_focus),
                    self.parts.look.theme.read(cx).theme(),
                    ButtonAction::Press,
                    move |window, cx| {
                        close(window, cx);
                        open(window, cx);
                    },
                    cx,
                );
        div().flex().mt(ThemeSpace::GROUP).child(button)
    }
}

/// Where the keyboard goes in one problem's row.
#[derive(Clone)]
struct ProblemFocus {
    dismiss: FocusHandle,
    causes: FocusHandle,
    action: FocusHandle,
}

/// Which of the panel's lines show.
fn shown_lines(activity: &SyncActivityStore, cx: &App) -> [bool; 5] {
    TransferLineKind::ALL.map(|kind| kind.shows(activity, cx))
}

impl Render for GpuiActivity {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let ids = self.problems.read(cx).shown().collect::<Vec<_>>();
        let needs_attention = !ids.is_empty();
        let problems = ids.into_iter().filter_map(|id| self.problem(id, cx)).collect::<Vec<_>>();
        let lines = self
            .lines
            .iter()
            .filter(|(kind, _)| kind.shows(&self.parts.activity, cx))
            .map(|(_, line)| line.clone().into_any_element())
            .collect::<Vec<_>>();
        // The Storage Manager lists the queues' releases, so a queue's line has its button.
        let queued = self.lines.iter().any(|(kind, _)| {
            matches!(kind, TransferLineKind::Queue(_)) && kind.shows(&self.parts.activity, cx)
        });
        let strings = self.parts.look.strings.read(cx);
        let attention: SharedString =
            text!(strings, Core, "core.activity.attention").into_owned().into();
        let transfers: SharedString = text!(strings, Localizable, "Transfers").into_owned().into();
        let idle: SharedString = text!(strings, Core, "core.activity.idle").into_owned().into();
        let theme = self.parts.look.theme.read(cx).theme();
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let idle = (!needs_attention && lines.is_empty()).then(|| {
            div()
                .py(ThemeSpace::RELATED + ThemeSpace::LINE)
                .text_color(secondary)
                .child(shown_text(idle, cx))
                .into_any_element()
        });
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("activity")
            .track_focus(&self.focus)
            .w_full()
            .text_color(primary)
            .max_h(GpuiPopover::BODY_HEIGHT)
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(needs_attention.then(|| self.section(Some(attention), problems, window, cx)))
            .children((!lines.is_empty()).then(|| self.section(Some(transfers), lines, window, cx)))
            .children(queued.then(|| self.open_storage_manager(cx)))
            .children(idle.map(|idle| self.section(None, vec![idle], window, cx)))
    }
}
