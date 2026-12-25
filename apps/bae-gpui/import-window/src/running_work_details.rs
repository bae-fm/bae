//! The popover of a running work: what runs, how much of it, and Cancel all for the work that can
//! be stopped.

use std::collections::BTreeMap;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeImportCounts, BridgeScanningFolder,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shot_painted_text, shot_text},
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonSize, GpuiButton, TickingLabel, WindowAction,
};
use bae_gpui_components::{
    GpuiProgress, GpuiProgressLine, LineCut, ProgressFill, ProgressLineForm,
};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled,
    TextAlign, Window,
};

use crate::import_list_controls::{ImportListControls, ReportBug, Work, DETAILS_WIDTH};

/// What the counts beside the folders being scanned are made from.
pub(crate) struct ScanCounts {
    pub(crate) folders: Vec<BridgeScanningFolder>,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    pub(crate) strings: Entity<Strings>,
    pub(crate) report_bug: ReportBug,
}

/// The digits of the 100,000 folders the import list handles.
const FOUND_DIGITS: u32 = 6;

pub(crate) struct RunningWorkDetails {
    work: Work,
    controls: Entity<ImportListControls>,
    focus: FocusHandle,
    line: FocusHandle,
    cancel: FocusHandle,
    /// The count beside each folder being scanned, under the folder's path.
    found: BTreeMap<Vec<u8>, Entity<TickingLabel>>,
}

impl RunningWorkDetails {
    /// The popover of `work`, opened while `controls` is being updated, so what its counts are
    /// made from comes as `counts`.
    pub(crate) fn new(
        work: Work,
        controls: Entity<ImportListControls>,
        counts: ScanCounts,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&controls, |details, controls, cx| {
            let counts = controls.read(cx).scan_counts();
            details.count_found(counts, cx);
            cx.notify();
        })
        .detach();
        // A label keeps the words, font and colour it was made with.
        cx.observe(&counts.theme, |details, _, cx| details.recount_found(cx)).detach();
        cx.observe(&counts.strings, |details, _, cx| details.recount_found(cx)).detach();
        let mut details = Self {
            work,
            controls,
            focus,
            line: cx.focus_handle(),
            cancel: cx.focus_handle(),
            found: BTreeMap::new(),
        };
        details.count_found(counts, cx);
        details
    }

    fn recount_found(&mut self, cx: &mut Context<Self>) {
        self.found.clear();
        let counts = self.controls.read(cx).scan_counts();
        self.count_found(counts, cx);
        cx.notify();
    }

    /// Show how many folders each scan has stored, each in a label sized for the six digits of
    /// the 100,000 folders the list handles, and for more once a count has more.
    fn count_found(&mut self, counts: ScanCounts, cx: &mut Context<Self>) {
        if self.work != Work::Scans {
            return;
        }
        let ScanCounts { folders: scans, theme, strings, report_bug } = counts;
        let words = strings.read(cx);
        let found_words = |found: u64| {
            SharedString::from(text!(words, Core, "ui.import.scan.found", found).into_owned())
        };
        // The font's digits are as wide as each other, so the words for a count's digits all
        // nines are as wide as the words for that count.
        let shown: Vec<_> = scans
            .iter()
            .map(|scan| {
                let digits = (scan.found.max(1).ilog10() + 1).max(FOUND_DIGITS);
                let widest = found_words(10_u64.saturating_pow(digits) - 1);
                (scan.folder.path.clone(), found_words(scan.found), widest)
            })
            .collect();
        let style = GpuiThemeTextStyle::BODY;
        let font = style.tabular_font_for(words.locales().translation());
        let align = if TextDirection::translated(words).is_rtl() {
            TextAlign::Left
        } else {
            TextAlign::Right
        };
        let color = theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
        self.found.retain(|path, _| scans.iter().any(|scan| scan.folder.path == *path));
        for (path, found, widest) in shown {
            let label = self.found.entry(path).or_insert_with(|| {
                let report_bug = report_bug.clone();
                let (widest, font) = (widest.clone(), font.clone());
                cx.new(|_| {
                    TickingLabel::new(
                        widest,
                        font,
                        style.size,
                        style.line_height.expect("body text has a line height"),
                        color.into(),
                        align,
                        move |bug| report_bug(bug),
                    )
                })
            });
            label.update(cx, |label, cx| {
                label.measure(widest, Some(font.clone()), cx);
                label.show(found, cx);
            });
        }
    }

    /// The button that stops the work, which closes the popover as it does.
    fn cancel_all(
        &self,
        help: String,
        cancel: WindowAction,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let controls = self.controls.clone();
        let label = text!(strings, Localizable, "Cancel all").into_owned();
        let look = GpuiButton {
            size: ButtonSize::Small,
            help: Some(help.into()),
            ..GpuiButton::default()
        };
        let button = look.element(
            Control::new("import-cancel-all", label, &self.cancel),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                controls.update(cx, |controls, cx| controls.close_details(window, cx));
                cancel(window, cx);
            },
            cx,
        );
        div().flex().justify_end().child(button).into_any_element()
    }

    fn identification(
        &self,
        counts: &BridgeImportCounts,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let controls = self.controls.read(cx);
        let strings = controls.strings.read(cx);
        let label = SharedString::from(text!(strings, Localizable, "Identifying").into_owned());
        let detail = text!(
            strings,
            Localizable,
            "%@ of %@",
            strings.integer(counts.identified.into()).as_str(),
            strings.integer(counts.admitted.into()).as_str()
        )
        .into_owned();
        let bar = GpuiProgress::bar(
            "import-identification-bar",
            label.clone(),
            ProgressFill::Counted(counts.identified_fraction as f32),
            theme,
            |_, _, _| (),
            cx,
        );
        let count = SharedString::from(detail);
        let form = ProgressLineForm::Sized { width: DETAILS_WIDTH, count: Some(count.clone()) };
        let progress = GpuiProgressLine { phase: label.clone(), form };
        let line = progress.element(bar, theme, window, cx);
        let go = controls.actions.on_go_to_unidentified.clone();
        let help =
            text!(strings, Localizable, "Go to a candidate still being identified").into_owned();
        let control = Control::new("import-go-to-unidentified", label, &self.line);
        let view = control
            .element(div().child(line), Role::Button, theme)
            .aria_value(count)
            .help_tag(help.into(), theme);
        let line =
            control.pressed_button(view, OnReturn::PassOn, move |window, cx| go(window, cx), cx);
        let cancel = self.cancel_all(
            text!(
                strings,
                Localizable,
                "Stop identifying every candidate still waiting or running"
            )
            .into_owned(),
            controls.actions.on_cancel_identification.clone(),
            theme,
            strings,
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .child(line)
            .child(cancel)
            .into_any_element()
    }

    fn imports(&self, count: u32, theme: GpuiTheme, cx: &App) -> AnyElement {
        let controls = self.controls.read(cx);
        let strings = controls.strings.read(cx);
        let row = div()
            .flex()
            .justify_between()
            .gap(ThemeSpace::GROUP)
            .child(shot_text(
                SharedString::from(text!(strings, Localizable, "Importing…").into_owned()),
                cx,
            ))
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(SharedString::from(strings.integer(count.into())), cx)),
            );
        let cancel = self.cancel_all(
            text!(
                strings,
                Localizable,
                "Cancel every import that has not begun writing to the library"
            )
            .into_owned(),
            controls.actions.on_cancel_imports.clone(),
            theme,
            strings,
            cx,
        );
        div().flex().flex_col().gap(ThemeSpace::RELATED).child(row).child(cancel).into_any_element()
    }

    fn scans(&self, cx: &App) -> AnyElement {
        let controls = self.controls.read(cx);
        let folders = controls.state().scanning_folders.iter().enumerate().map(|(row, scan)| {
            let found = self.found.get(&scan.folder.path).expect("a scanning folder has its count");
            div()
                .flex()
                .justify_between()
                .gap(ThemeSpace::GROUP)
                .child(
                    div()
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_overflow(LineCut::FileName.overflow())
                        .child(shot_text(SharedString::from(scan.folder.name.clone()), cx)),
                )
                .child(
                    div()
                        .id(("import-scan-found", row))
                        .role(Role::Label)
                        .aria_value(found.read(cx).text().clone())
                        .flex_none()
                        .child(shot_painted_text(found.clone(), found.read(cx).text().clone(), cx)),
                )
        });
        div().flex().flex_col().gap(ThemeSpace::RELATED).children(folders).into_any_element()
    }
}

impl Render for RunningWorkDetails {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let controls = self.controls.read(cx);
        let theme = controls.theme.read(cx).theme();
        let state = controls.state().clone();
        let content = if !state.runs(self.work) {
            // The controls close this popover as the work ends, so nothing is left to say.
            None
        } else {
            let counts = state.counts.as_ref();
            Some(match self.work {
                Work::Identification => self.identification(
                    counts.expect("a running batch has its counts"),
                    theme,
                    window,
                    cx,
                ),
                Work::Imports => self.imports(
                    counts.expect("running imports have their counts").imports_in_flight,
                    theme,
                    cx,
                ),
                Work::Scans => self.scans(cx),
            })
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("running-work")
            .track_focus(&self.focus)
            .children(content)
    }
}
