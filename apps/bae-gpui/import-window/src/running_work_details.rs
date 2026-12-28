//! The popover of a running work: what runs, how much of it, and Cancel all for the work that can
//! be stopped.

use std::collections::BTreeMap;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    unless_released::UpdateUnlessReleased,
    BridgeFolderScanCount, BridgeImportCounts, BridgeScanningFolder,
};
use bae_gpui_bae_kit_store::{LatestSource, LatestStream, ValueFollowing};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shown_painted_text, shown_text},
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, TickingLabel, WindowAction,
};
use bae_gpui_components::{
    GpuiProgress, GpuiProgressLine, LineCut, ProgressFill, ProgressLineForm,
};
use gpui::{
    div, AnyElement, App, AppContext, Context, Empty, Entity, FocusHandle, Font, Hsla,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, Window,
};

use crate::import_list_controls::{ImportListControls, ReportBug, Work, DETAILS_WIDTH};

/// What the popovers' counts are made from.
pub(crate) struct PopoverCounts {
    /// The identifications and imports in flight; `None` before the first delivery.
    pub(crate) batch: Option<BridgeImportCounts>,
    pub(crate) folders: Vec<BridgeScanningFolder>,
    /// How many of its listed folders each scan has read, by folder path.
    pub(crate) folder_counts: LatestStream<BridgeFolderScanCount>,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    pub(crate) strings: Entity<Strings>,
    pub(crate) report_bug: ReportBug,
}

pub(crate) struct RunningWorkDetails {
    work: Work,
    controls: Entity<ImportListControls>,
    focus: FocusHandle,
    line: FocusHandle,
    cancel: FocusHandle,
    /// The count beside each folder being scanned, under the folder's path.
    scanned: BTreeMap<Vec<u8>, Entity<ScanCountLabel>>,
    /// How many of the batch's candidates are identified, in the identification's popover.
    identified: Option<Entity<TickingLabel>>,
}

/// A scanning folder's count, which its stream hands this view alone.
struct ScanCountLabel {
    label: Entity<TickingLabel>,
    look: CountLook,
    strings: Entity<Strings>,
    count: Option<BridgeFolderScanCount>,
    /// The label's words; empty while the scan has not listed the folder, or the folder has no
    /// folder in it.
    words: SharedString,
    _following: ValueFollowing<BridgeFolderScanCount>,
}

impl ScanCountLabel {
    fn new(
        source: &LatestSource<BridgeFolderScanCount>,
        look: CountLook,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) -> Self {
        let view = cx.weak_entity();
        let (count, following) = source.follow(move |count, cx| {
            // A released count is no longer on screen.
            view.update_unless_released(cx, |view, cx| view.show(count.copied(), cx));
        });
        let label = look.label(SharedString::default(), cx);
        let mut view = Self {
            label,
            look,
            strings,
            count,
            words: SharedString::default(),
            _following: following,
        };
        view.word(cx);
        view
    }

    fn show(&mut self, count: Option<BridgeFolderScanCount>, cx: &mut Context<Self>) {
        self.count = count;
        self.word(cx);
    }

    /// Puts the count's words in the label, sized for the widest words of the folders its scan
    /// listed.
    fn word(&mut self, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let folders = |read: u32, listed: u32| {
            SharedString::from(
                text!(strings, Core, "ui.import.scan.folders", read, listed).into_owned(),
            )
        };
        let (words, widest) = match self.count {
            Some(count) => (folders(count.read, count.listed), folders(count.listed, count.listed)),
            None => Default::default(),
        };
        if self.words != words {
            self.words = words.clone();
            cx.notify();
        }
        self.look.show(&self.label, words, widest, cx);
    }
}

impl Render for ScanCountLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if self.words.is_empty() {
            return Empty.into_any_element();
        }
        div()
            .flex_none()
            .child(shown_painted_text(self.label.clone(), self.words.clone(), cx))
            .into_any_element()
    }
}

/// What a popover's count is drawn with.
#[derive(Clone)]
struct CountLook {
    font: Font,
    color: Hsla,
    align: TextAlign,
    report_bug: ReportBug,
}

impl CountLook {
    fn new(
        theme: &Entity<GpuiWindowTheme>,
        words: &Strings,
        report_bug: ReportBug,
        cx: &App,
    ) -> Self {
        Self {
            font: GpuiThemeTextStyle::BODY.tabular_font_for(words.locales().translation()),
            color: theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY).into(),
            align: TextDirection::translated(words).text_end(),
            report_bug,
        }
    }

    /// A count's label as wide as `widest`, the widest words the count can show.
    fn label(&self, widest: SharedString, cx: &mut App) -> Entity<TickingLabel> {
        let style = GpuiThemeTextStyle::BODY;
        let report_bug = self.report_bug.clone();
        cx.new(|_| {
            TickingLabel::new(
                widest,
                self.font.clone(),
                style.size,
                style.line_height.expect("body text has a line height"),
                self.color,
                self.align,
                move |bug| report_bug(bug),
            )
        })
    }

    /// Puts `words` in `label`, which `widest` sizes.
    fn show(
        &self,
        label: &Entity<TickingLabel>,
        words: SharedString,
        widest: SharedString,
        cx: &mut App,
    ) {
        label.update(cx, |label, cx| {
            label.measure(widest, self.font.clone(), cx);
            label.show(words, cx);
        });
    }
}

impl RunningWorkDetails {
    /// The popover of `work`, opened while `controls` is being updated, so what its counts are
    /// made from comes as `counts`.
    pub(crate) fn new(
        work: Work,
        controls: Entity<ImportListControls>,
        counts: PopoverCounts,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&controls, |details, controls, cx| {
            let counts = controls.read(cx).popover_counts();
            details.count(counts, cx);
            cx.notify();
        })
        .detach();
        // A label keeps the words, font and colour it was made with.
        cx.observe(&counts.theme, |details, _, cx| details.recount(cx)).detach();
        cx.observe(&counts.strings, |details, _, cx| details.recount(cx)).detach();
        let mut details = Self {
            work,
            controls,
            focus,
            line: cx.focus_handle(),
            cancel: cx.focus_handle(),
            scanned: BTreeMap::new(),
            identified: None,
        };
        details.count(counts, cx);
        details
    }

    fn recount(&mut self, cx: &mut Context<Self>) {
        self.scanned.clear();
        self.identified = None;
        let counts = self.controls.read(cx).popover_counts();
        self.count(counts, cx);
        cx.notify();
    }

    /// Show the popover's counts, each in a label as wide as the widest words it can show, so
    /// that the popover keeps its layout as they tick.
    fn count(&mut self, counts: PopoverCounts, cx: &mut Context<Self>) {
        match self.work {
            Work::Identification => self.count_identified(counts, cx),
            Work::Imports => {}
            Work::Scans => self.count_scans(counts, cx),
        }
    }

    /// Show how many of the batch's candidates are identified, in a label sized for the largest
    /// count with as many digits as the batch has candidates.
    fn count_identified(&mut self, counts: PopoverCounts, cx: &mut Context<Self>) {
        let PopoverCounts { batch, theme, strings, report_bug, .. } = counts;
        // No batch runs once its work ends, and the controls close this popover.
        let Some(batch) = batch.filter(|batch| batch.admitted > 0) else {
            return;
        };
        let words = strings.read(cx);
        let of = |identified: u64, admitted: u64| {
            SharedString::from(
                text!(
                    words,
                    Localizable,
                    "%@ of %@",
                    words.integer(identified.into()).as_str(),
                    words.integer(admitted.into()).as_str()
                )
                .into_owned(),
            )
        };
        let shown = of(batch.identified.into(), batch.admitted.into());
        // The font's digits are as wide as each other, so all nines are as wide as any count of
        // as many digits.
        let nines = 10_u64.pow(batch.admitted.ilog10() + 1) - 1;
        let widest = of(nines, nines);
        let look = CountLook::new(&theme, words, report_bug, cx);
        let label = self.identified.get_or_insert_with(|| look.label(widest.clone(), cx));
        look.show(label, shown, widest, cx);
    }

    /// Give each scanning folder a count, which follows the folder's stream.
    fn count_scans(&mut self, counts: PopoverCounts, cx: &mut Context<Self>) {
        let PopoverCounts { folders, folder_counts, theme, strings, report_bug, .. } = counts;
        self.scanned.retain(|path, _| folders.iter().any(|scan| scan.folder.path == *path));
        let look = CountLook::new(&theme, strings.read(cx), report_bug, cx);
        for scan in folders {
            let path = scan.folder.path;
            self.scanned.entry(path.clone()).or_insert_with(|| {
                let source = folder_counts.source(path);
                let (look, strings) = (look.clone(), strings.clone());
                cx.new(|cx| ScanCountLabel::new(&source, look, strings, cx))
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
            help: Some(help.into()),
            ..GpuiButton::new(ButtonKind::Secondary, ButtonSize::Small, ButtonTone::Inherited)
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
        cx: &mut App,
    ) -> AnyElement {
        let count = self.identified.clone().expect("a running batch has its count");
        let value = count.read(cx).text().clone();
        let controls = self.controls.read(cx);
        let strings = controls.strings.read(cx);
        let label = SharedString::from(text!(strings, Localizable, "Identifying").into_owned());
        let help =
            text!(strings, Localizable, "Go to a candidate still being identified").into_owned();
        let cancel_help = text!(
            strings,
            Localizable,
            "Stop identifying every candidate still waiting or running"
        )
        .into_owned();
        let go = controls.actions.on_go_to_unidentified.clone();
        let cancel_identification = controls.actions.on_cancel_identification.clone();
        let bar = GpuiProgress::bar(
            "import-identification-bar",
            label.clone(),
            ProgressFill::Counted(counts.identified_fraction as f32),
            theme,
            |_, _, _| (),
            cx,
        );
        let form = ProgressLineForm::Sized { width: DETAILS_WIDTH, count: Some(count) };
        let progress = GpuiProgressLine { phase: label.clone(), form };
        let line = progress.element(bar, theme, window, cx);
        let control = Control::new("import-go-to-unidentified", label, &self.line);
        let view = control
            .element(div().child(line), Role::Button, theme)
            .aria_value(value)
            .help_tag(help.into(), theme);
        let line =
            control.pressed_button(view, OnReturn::PassOn, move |window, cx| go(window, cx), cx);
        let strings = self.controls.read(cx).strings.read(cx);
        let cancel = self.cancel_all(cancel_help, cancel_identification, theme, strings, cx);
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
            .child(shown_text(
                SharedString::from(text!(strings, Localizable, "Importing…").into_owned()),
                cx,
            ))
            .child(
                div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(SharedString::from(strings.integer(count.into())), cx)),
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
        let folders = controls.state().scanning_folders.iter().map(|scan| {
            let count =
                self.scanned.get(&scan.folder.path).expect("a scanning folder has its count");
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
                        .child(shown_text(SharedString::from(scan.folder.name.clone()), cx)),
                )
                .child(count.clone())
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
