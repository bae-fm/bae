//! The buttons at the end of the filter row: one for each kind of work that runs, then the menu of
//! sorting, filtering and watched folders.

use std::{collections::BTreeMap, rc::Rc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiWindowTheme, ThemeRadius, ThemeSize,
        ThemeSpace,
    },
    BridgeFolderScanCount, BridgeFolderScanStatus, BridgeFolderScans, BridgeImportCounts,
    BridgePendingFilter, BridgeScanningFolder,
};
use bae_gpui_bae_kit_store::{LatestStream, RingShare};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control, OnReturn},
    leaf,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, ButtonAction, MenuKind, MenuPlacement, MenuProgressMark, MenuRequest,
    PopoverPlacement, PopoverRequest, PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, GpuiProgressRing, IconButtonLook, PROGRESS_RING_SIDE};
use gpui::{
    div, prelude::FluentBuilder, px, size, AnyElement, AnyView, App, AppContext, Context, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    candidate_list_menu::{entries, CandidateListMenuActions, CandidateListMenuState},
    running_work_details::{PopoverCounts, RunningWorkDetails},
};

/// The width of the popovers over the identifying and importing buttons, and over the scan's.
pub(crate) const DETAILS_WIDTH: gpui::Pixels = px(220.);
const SCAN_DETAILS_WIDTH: gpui::Pixels = px(240.);
/// The side of the dot that marks a filter that is on, and its place in the button's corner.
const DOT: gpui::Pixels = px(6.);
const DOT_INSET: gpui::Pixels = px(5.);

/// Takes the words of a bug, which the app reports.
pub type ReportBug = Rc<dyn Fn(AppBug)>;

/// What the buttons show.
#[derive(Clone, Default, PartialEq)]
pub struct ImportListControlsState {
    /// The identifications and imports in flight; `None` before the first delivery.
    pub counts: Option<BridgeImportCounts>,
    /// Where the watched folders' scans stand; `None` before the first delivery, and until then
    /// the menu says it is reading the folders.
    pub folder_scans: Option<BridgeFolderScans>,
    /// Each folder bae is scanning.
    pub scanning_folders: Vec<BridgeScanningFolder>,
    /// `None` until bae knows whether it watches any folder, and no menu button shows till then.
    pub menu: Option<CandidateListMenuState>,
}

/// What the buttons' popovers and the menu do, and where they report a bug.
pub struct ImportListControlsActions {
    /// Go to the first candidate still being identified.
    pub on_go_to_unidentified: WindowAction,
    /// Take every candidate off the identification queue.
    pub on_cancel_identification: WindowAction,
    /// Cancel every import that has not begun writing its release.
    pub on_cancel_imports: WindowAction,
    pub menu: Rc<CandidateListMenuActions>,
    pub report_bug: ReportBug,
}

/// A kind of work that bae runs, each with its own button.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Work {
    Identification,
    Imports,
    Scans,
}

/// The streams of how far each watched folder's scan has got, keyed by the folder's path, and
/// under the empty key over all of the scans.
#[derive(Clone, Default)]
pub struct ScanStreams {
    /// The share of its listed folders each scan has read, for the rings.
    pub shares: LatestStream<f64>,
    /// The same counts in folders, for the scan popover's words.
    pub counts: LatestStream<BridgeFolderScanCount>,
}

impl ImportListControlsState {
    pub(crate) fn runs(&self, work: Work) -> bool {
        match work {
            Work::Identification => self.counts.as_ref().is_some_and(|counts| counts.admitted > 0),
            Work::Imports => {
                self.counts.as_ref().is_some_and(|counts| counts.imports_in_flight > 0)
            }
            Work::Scans => self.folder_scans.as_ref().is_some_and(|scans| scans.scanning),
        }
    }
}

struct Trigger {
    focus: FocusHandle,
    anchor: AnchorBounds,
}

impl Trigger {
    fn new(cx: &mut App) -> Self {
        Self { focus: cx.focus_handle(), anchor: AnchorBounds::default() }
    }
}

pub struct ImportListControls {
    state: ImportListControlsState,
    pub(crate) actions: ImportListControlsActions,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    pub(crate) strings: Entity<Strings>,
    stack: Entity<Presentations>,
    identification: Trigger,
    /// The ring of how much of the batch is identified, on the identifying button.
    identification_ring: Entity<GpuiProgressRing>,
    imports: Trigger,
    scans: Trigger,
    /// The ring of how far the scans have got, on the scanning button.
    scan_ring: Entity<GpuiProgressRing>,
    /// The ring of each scanning folder's line in the menu, by the folder's path.
    folder_marks: BTreeMap<Vec<u8>, MenuProgressMark>,
    streams: ScanStreams,
    menu: Trigger,
    /// The popover opened from a work's button, while it may still be open.
    details: Option<(Work, PresentationId)>,
    /// The menu, while it may still be open.
    open_menu: Option<PresentationId>,
}

impl ImportListControls {
    pub fn new(
        state: ImportListControlsState,
        actions: ImportListControlsActions,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        stack: Entity<Presentations>,
        streams: ScanStreams,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&stack, |_, _, cx| cx.notify()).detach();
        let identification_ring = cx.new(|cx| GpuiProgressRing::new(theme.clone(), cx));
        let scan_ring = cx.new(|cx| GpuiProgressRing::new(theme.clone(), cx));
        let share = streams.shares.only();
        scan_ring.update(cx, |ring, cx| {
            ring.show(RingShare::Followed { source: share, turns_without_share: true }, cx)
        });
        let mut controls = Self {
            state,
            actions,
            theme,
            strings,
            stack,
            identification: Trigger::new(cx),
            identification_ring,
            imports: Trigger::new(cx),
            scans: Trigger::new(cx),
            scan_ring,
            folder_marks: BTreeMap::new(),
            streams,
            menu: Trigger::new(cx),
            details: None,
            open_menu: None,
        };
        controls.show_identification_ring(cx);
        controls.mark_scanning_folders(cx);
        controls
    }

    fn show_identification_ring(&mut self, cx: &mut Context<Self>) {
        if let Some(counts) = &self.state.counts {
            let share = RingShare::Fixed(counts.identified_fraction);
            self.identification_ring.update(cx, |ring, cx| ring.show(share, cx));
        }
    }

    /// Makes the ring of each watched folder that scans, for its line in the menu, and drops
    /// those of folders that no longer scan.
    fn mark_scanning_folders(&mut self, cx: &mut Context<Self>) {
        let scanning: Vec<Vec<u8>> = self
            .state
            .folder_scans
            .iter()
            .flat_map(|scans| &scans.statuses)
            .filter(|folder| matches!(folder.status, BridgeFolderScanStatus::Scanning { .. }))
            .map(|folder| folder.folder.path.clone())
            .collect();
        self.folder_marks.retain(|path, _| scanning.contains(path));
        for path in scanning {
            let (theme, shares) = (&self.theme, &self.streams.shares);
            self.folder_marks.entry(path.clone()).or_insert_with(|| {
                let follow = |ring: Entity<GpuiProgressRing>, cx: &mut App| {
                    let source = shares.source(path.clone());
                    ring.update(cx, |ring, cx| {
                        let content = RingShare::Followed { source, turns_without_share: true };
                        ring.show(content, cx)
                    });
                    AnyView::from(ring)
                };
                let resting = cx.new(|cx| GpuiProgressRing::new(theme.clone(), cx));
                let highlighted = cx.new(|cx| GpuiProgressRing::on_highlight(theme.clone(), cx));
                MenuProgressMark {
                    resting: follow(resting, cx),
                    highlighted: follow(highlighted, cx),
                    side: PROGRESS_RING_SIDE,
                }
            });
        }
    }

    pub(crate) fn state(&self) -> &ImportListControlsState {
        &self.state
    }

    pub(crate) fn popover_counts(&self) -> PopoverCounts {
        PopoverCounts {
            batch: self.state.counts.clone(),
            folders: self.state.scanning_folders.clone(),
            folder_counts: self.streams.counts.clone(),
            theme: self.theme.clone(),
            strings: self.strings.clone(),
            report_bug: self.actions.report_bug.clone(),
        }
    }

    /// Show `state`: an open menu takes it at once, and a popover over a button whose work
    /// ended closes.
    pub fn show(
        &mut self,
        state: ImportListControlsState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state == state {
            return;
        }
        let menu_changed =
            self.state.menu != state.menu || self.state.folder_scans != state.folder_scans;
        self.state = state;
        self.show_identification_ring(cx);
        self.mark_scanning_folders(cx);
        if let Some((work, _)) = self.details {
            if !self.state.runs(work) {
                self.close_details(window, cx);
            }
        }
        if menu_changed {
            self.show_in_open_menu(window, cx);
        }
        cx.notify();
    }

    fn show_in_open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.open_menu else {
            return;
        };
        let Some(menu) = self.stack.read(cx).menu(id) else {
            return;
        };
        match &self.state.menu {
            Some(state) => {
                let scans = self.state.folder_scans.as_ref();
                let lines = entries(
                    state,
                    scans,
                    &self.folder_marks,
                    &self.actions.menu,
                    self.strings.read(cx),
                );
                menu.update(cx, |menu, cx| menu.show(lines, cx));
            }
            // The menu goes with its button.
            None => self.stack.update(cx, |stack, cx| stack.withdraw(id, window, cx)),
        }
    }

    pub(crate) fn close_details(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, id)) = self.details.take() {
            self.stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
        }
    }

    /// A work button's press: sets whether its popover is open, in place of another work's.
    fn set_work_open(
        &mut self,
        work: Work,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = self.details;
        let opens =
            self.stack.update(cx, |stack, cx| stack.set_open_among(shown, work, open, window, cx));
        if opens {
            self.open_details(work, window, cx);
        }
    }

    fn open_details(&mut self, work: Work, window: &mut Window, cx: &mut Context<Self>) {
        let trigger = match work {
            Work::Identification => &self.identification,
            Work::Imports => &self.imports,
            Work::Scans => &self.scans,
        };
        let anchor = trigger.anchor.get();
        let controls = cx.entity();
        let focus = cx.focus_handle();
        let counts = self.popover_counts();
        let content =
            cx.new(|cx| RunningWorkDetails::new(work, controls, counts, focus.clone(), cx));
        let request = PopoverRequest {
            anchor,
            placement: PopoverPlacement::Centred,
            width: match work {
                Work::Scans => SCAN_DETAILS_WIDTH,
                Work::Identification | Work::Imports => DETAILS_WIDTH,
            },
            flush: false,
            content: content.into(),
            focus,
        };
        let id = self.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
        self.details = id.map(|id| (work, id));
        cx.notify();
    }

    /// The list menu's button's press: sets whether the menu is open.
    fn set_menu_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.open_menu;
        if !self.stack.update(cx, |stack, cx| stack.set_open(shown, open, window, cx)) {
            return;
        }
        let Some(state) = &self.state.menu else {
            (self.actions.report_bug)(
                "A press on the list menu's button found no menu to show".into(),
            );
            return;
        };
        let scans = self.state.folder_scans.as_ref();
        let strings = self.strings.read(cx);
        let lines = entries(state, scans, &self.folder_marks, &self.actions.menu, strings);
        let request = MenuRequest {
            entries: lines,
            kind: MenuKind::Menu,
            placement: MenuPlacement::Below(self.menu.anchor.get()),
            highlighted: None,
        };
        self.open_menu = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        cx.notify();
    }

    /// The button that opens the popover of a running work.
    fn work_button(&self, work: Work, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.strings.read(cx);
        let (id, label, trigger, glyph): (_, SharedString, _, AnyElement) = match work {
            Work::Identification => (
                "import-identifying",
                text!(strings, Localizable, "Identifying").into_owned().into(),
                &self.identification,
                leaf(
                    self.identification_ring.clone(),
                    size(PROGRESS_RING_SIDE, PROGRESS_RING_SIDE),
                ),
            ),
            Work::Imports => (
                "import-importing",
                text!(strings, Localizable, "Importing…").into_owned().into(),
                &self.imports,
                symbol(
                    "download.svg",
                    GpuiThemeIcon::MEDIUM.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_SECONDARY),
                )
                .into_any_element(),
            ),
            Work::Scans => (
                "import-scanning",
                text!(strings, Core, "ui.import.scan.activity").into_owned().into(),
                &self.scans,
                leaf(self.scan_ring.clone(), size(PROGRESS_RING_SIDE, PROGRESS_RING_SIDE)),
            ),
        };
        let expanded =
            self.details.is_some_and(|(open, id)| open == work && self.stack.read(cx).is_open(id));
        let control = Control::new(id, label.clone(), &trigger.focus);
        let face = div()
            .size(ThemeSize::HIT_TARGET)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(ThemeRadius::CONTROL)
            .child(glyph);
        let view = control
            .element(face, Role::Button, theme)
            .aria_expanded(expanded)
            .hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))
            .tooltip(help_tip(label, theme));
        let weak = cx.weak_entity();
        let button = control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| {
                // The press reaches a button that the window still draws.
                weak.update(cx, |controls, cx| controls.set_work_open(work, !expanded, window, cx))
                    .expect("a drawn button's controls live");
            },
            cx,
        );
        div().relative().flex().child(button).child(trigger.anchor.record()).into_any_element()
    }

    fn menu_button(
        &self,
        state: &CandidateListMenuState,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.strings.read(cx);
        let label: SharedString =
            text!(strings, Localizable, "Sorting, filtering and watched folders")
                .into_owned()
                .into();
        let expanded = self.open_menu.is_some_and(|id| self.stack.read(cx).is_open(id));
        let weak = cx.weak_entity();
        let button = GpuiIconButton {
            control: Control::new("import-list-menu", label, &self.menu.focus),
            icon: "more_horiz.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Hover { active: false, faint: false },
            theme,
        }
        .element(
            ButtonAction::Menu { expanded },
            move |window, cx| {
                weak.update(cx, |controls, cx| controls.set_menu_open(!expanded, window, cx))
                    .expect("a drawn button's controls live");
            },
            cx,
        );
        // A scan problem marks the button, and otherwise a filter that hides Found's rows, so a
        // short list never reads as a short queue.
        let has_problem = self.state.folder_scans.as_ref().is_some_and(|scans| scans.has_problem);
        let direction = TextDirection::translated(self.strings.read(cx));
        let problem = has_problem.then(|| {
            let badge =
                div().debug_selector(|| "import-list-problem".into()).absolute().top_0().child(
                    symbol(
                        "error.svg",
                        GpuiThemeIcon::BADGE.circle_symbol_size(),
                        theme.color(GpuiThemeColor::DANGER),
                    ),
                );
            direction.inset_trailing(badge, Pixels::ZERO)
        });
        let filtered = !has_problem && state.pending_filter != BridgePendingFilter::All;
        div()
            .relative()
            .flex()
            .child(button)
            .children(problem)
            .when(filtered, |view| {
                let dot = div()
                    .debug_selector(|| "import-list-filter-dot".into())
                    .absolute()
                    .top(DOT_INSET)
                    .size(DOT)
                    .rounded_full()
                    .bg(theme.accent());
                view.child(direction.inset_trailing(dot, DOT_INSET))
            })
            .child(self.menu.anchor.record())
            .into_any_element()
    }
}

impl Render for ImportListControls {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let mut buttons = Vec::new();
        for work in [Work::Identification, Work::Imports, Work::Scans] {
            if self.state.runs(work) {
                buttons.push(self.work_button(work, theme, cx));
            }
        }
        if let Some(state) = self.state.menu.clone() {
            buttons.push(self.menu_button(&state, theme, cx));
        }
        div().flex().flex_none().items_center().gap(ThemeSpace::RELATED).children(buttons)
    }
}
