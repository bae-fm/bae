//! The pane for several folders: one card of the actions the selection offers.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace},
    BridgeCandidateAction, BridgeCandidateActionGroup, BridgeImportDestination,
    BridgeSelectionActionProgress,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_store::LatestStream;
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shot_text,
    view_work_counter::ViewWorkCounter, ButtonAction, GpuiButton, GpuiDivider, GpuiEyebrow,
    PopUpChoose, Presentations,
};
use bae_gpui_components::{
    GpuiProgressContainer, ProgressFill, ProgressLook, ProgressStep, StepLabel,
};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::{
    import_candidate_action_offer::ImportCandidateActionOffer, import_selection::ImportSelection,
};
use gpui::{
    canvas, div, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, Empty, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use crate::{bulk_action_row::GpuiBulkActionRow, PerformOffer};

/// The width the pane centers the card at.
const WIDTH: Pixels = px(440.);

/// The label above a group's rows. Placement and folder have none, since their rows say what they
/// do.
fn group_title(group: BridgeCandidateActionGroup, strings: &Strings) -> Option<SharedString> {
    match group {
        BridgeCandidateActionGroup::Importing => {
            Some(text!(strings, Localizable, "Import").into_owned().into())
        }
        BridgeCandidateActionGroup::Metadata => {
            Some(text!(strings, Localizable, "Metadata").into_owned().into())
        }
        BridgeCandidateActionGroup::Placement | BridgeCandidateActionGroup::Folder => None,
    }
}

/// How far the running action has got, on the stream it reports to.
struct ProgressLine {
    stream: LatestStream<BridgeSelectionActionProgress>,
    view: Entity<GpuiProgressContainer>,
}

/// What a selection of several folders can be told to do: one card in the middle of the pane,
/// which scrolls when the pane is shorter than the card.
pub struct GpuiImportBulk {
    selection: Entity<ImportSelection>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    card: Entity<GpuiImportBulkCard>,
    progress: Option<ProgressLine>,
}

impl GpuiImportBulk {
    /// `select_destination` sends the destination the person picks, and `perform` runs one of the
    /// selection's actions, asking first where the action replaces the person's choices.
    pub fn new(
        selection: Entity<ImportSelection>,
        config: ConfigStore,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        select_destination: PopUpChoose<BridgeImportDestination>,
        perform: PerformOffer,
        cx: &mut Context<Self>,
    ) -> Self {
        let card = cx.new(|cx| {
            GpuiImportBulkCard::new(
                selection.clone(),
                config,
                stack,
                strings.clone(),
                theme.clone(),
                select_destination,
                perform,
                cx,
            )
        });
        cx.observe(&selection, |pane, _, cx| {
            pane.follow_progress(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let mut pane = Self { selection, strings, theme, card, progress: None };
        pane.follow_progress(cx);
        pane
    }

    /// Keep a line for the running action's progress: a new one for each action, none while none
    /// runs or while the running one reports no progress.
    fn follow_progress(&mut self, cx: &mut Context<Self>) {
        let running = self.selection.read(cx).running();
        let Some(running) = running else {
            self.progress = None;
            return;
        };
        if self.progress.as_ref().is_some_and(|line| line.stream.is(&running.progress)) {
            return;
        }
        let (action, stream) = (running.action, running.progress.clone());
        let (strings, theme) = (self.strings.clone(), self.theme.clone());
        let view = cx.new(|cx| {
            GpuiProgressContainer::new(
                strings,
                theme,
                ProgressLook::Line,
                |_, _| Empty.into_any_element(),
                cx,
            )
        });
        GpuiProgressContainer::follow_values(
            &view,
            &stream.only(),
            move |progress| Some(selection_step(action, progress)),
            cx,
        );
        self.progress = Some(ProgressLine { stream, view });
    }

    /// The progress and *Cancel*, under the card while an action runs.
    fn running_row(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.selection.read(cx).is_running() {
            return None;
        }
        let theme = self.theme.read(cx).theme();
        let focus = kept_focus("bulk-cancel", window, cx);
        let label = text!(self.strings.read(cx), Localizable, "Cancel").into_owned();
        let selection = self.selection.clone();
        let cancel = GpuiButton::default().element(
            Control::new("bulk-cancel", label, &focus),
            theme,
            ButtonAction::Press,
            move |_, cx: &mut App| selection.update(cx, ImportSelection::cancel_action),
            cx,
        );
        let line = match &self.progress {
            Some(line) => {
                let room =
                    StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height());
                div().flex_1().min_w_0().child(line.view.clone().cached(room))
            }
            None => div().flex_1(),
        };
        Some(
            div()
                .flex()
                .items_end()
                .gap(ThemeSpace::GROUP)
                .child(line)
                .child(cancel)
                .into_any_element(),
        )
    }
}

/// The card of the selection's offers. It is a view of its own, so that a frame of the running
/// action's progress builds none of it.
struct GpuiImportBulkCard {
    selection: Entity<ImportSelection>,
    config: ConfigStore,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    select_destination: PopUpChoose<BridgeImportDestination>,
    perform: PerformOffer,
    /// Where an import goes, as the preferences say.
    destination: BridgeImportDestination,
    /// The height the card laid out at since what it shows last changed, which the pane gives
    /// the reused view.
    height: Rc<Cell<Option<Pixels>>>,
}

impl GpuiImportBulkCard {
    fn new(
        selection: Entity<ImportSelection>,
        config: ConfigStore,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        select_destination: PopUpChoose<BridgeImportDestination>,
        perform: PerformOffer,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&selection, |card, _, cx| card.changed(cx)).detach();
        cx.observe(config.config(), |card, config, cx| {
            let destination = config.read(cx).import_destination;
            if card.destination != destination {
                card.destination = destination;
                card.changed(cx);
            }
        })
        .detach();
        cx.observe(config.recorded(), |card, _, cx| card.changed(cx)).detach();
        cx.observe(&strings, |card, _, cx| card.changed(cx)).detach();
        cx.observe(&theme, |card, _, cx| card.changed(cx)).detach();
        let destination = config.config().read(cx).import_destination;
        Self {
            selection,
            config,
            stack,
            strings,
            theme,
            select_destination,
            perform,
            destination,
            height: Rc::default(),
        }
    }

    /// What the card shows changed, so it lays out at a height of its own again.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.height.set(None);
        cx.notify();
    }

    /// The card, once core has said what the selection is.
    fn card(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = self.theme.read(cx).theme();
        let selection = self.selection.read(cx);
        let running = selection.is_running();
        let summary = selection.summary()?;
        let (count, offers) = (summary.count, ImportCandidateActionOffer::selection(summary));
        let strings = self.strings.read(cx);
        let count = i64::try_from(count).expect("a selection's folders fit in i64");
        let title = text!(strings, Localizable, "%lld selected", count).into_owned();
        let line =
            text!(strings, Localizable, "Each action applies only to eligible selected folders.")
                .into_owned();
        let syncs = self.config.syncs(cx);
        let destination = syncs.then_some(self.destination);
        let mut list = Vec::new();
        for (index, group) in offers.chunk_by(|a, b| a.group == b.group).enumerate() {
            if index > 0 {
                list.push(GpuiDivider::horizontal().element(theme, window).into_any_element());
            }
            if let Some(title) = group_title(group[0].group, self.strings.read(cx)) {
                let eyebrow = GpuiEyebrow(title)
                    .element(theme, cx)
                    .pt(ThemeSpace::RELATED)
                    .px(ThemeSpace::GROUP)
                    .pb(ThemeSpace::LINE);
                list.push(eyebrow.into_any_element());
            }
            for offer in group {
                list.push(self.row(offer.clone(), running, destination, window, cx));
            }
        }
        let height = self.height.clone();
        let card = div()
            .id("bulk-card")
            .debug_selector(|| "bulk-card".into())
            .relative()
            .w(WIDTH)
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::SECTION)
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().surface)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::GROUP)
                    .child(GpuiThemeTextStyle::TITLE.styled_div(true).child(shot_text(title, cx)))
                    .child(
                        GpuiThemeTextStyle::BODY
                            .styled_div(true)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(line, cx)),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .rounded(ThemeRadius::CARD)
                    .overflow_hidden()
                    .bg(theme.color(GpuiThemeColor::HOVER))
                    .children(list)
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(ThemeRadius::CARD)
                            .border_1()
                            .border_color(theme.color(GpuiThemeColor::HAIRLINE)),
                    )
                    .when(running, |list| list.child(div().absolute().inset_0().occlude())),
            )
            .child(
                canvas(move |bounds, _, _| height.set(Some(bounds.size.height)), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            );
        Some(card.into_any_element())
    }

    /// One offer's row. `destination` is where an import goes, while the library syncs.
    fn row(
        &self,
        offer: ImportCandidateActionOffer,
        running: bool,
        destination: Option<BridgeImportDestination>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let destination = match (offer.action, destination) {
            (BridgeCandidateAction::Import, Some(destination)) => {
                let focus = kept_focus("bulk-import-destination", window, cx);
                let control = GpuiImportDestination::control(
                    "bulk-import-destination",
                    &focus,
                    self.strings.read(cx),
                )
                .enabled(offer.enabled)
                .held(running);
                Some(GpuiImportDestination {
                    control,
                    destination,
                    stack: self.stack.clone(),
                    select: self.select_destination.clone(),
                })
            }
            _ => None,
        };
        let focus = kept_focus(("bulk-action", offer.action as usize), window, cx);
        let strings = self.strings.read(cx);
        GpuiBulkActionRow { offer, destination, focus, running, perform: self.perform.clone() }
            .element(theme, strings, cx)
    }
}

/// What the progress line shows: what the action does to how many folders, over a bar of the ones
/// it has finished.
fn selection_step(
    action: BridgeCandidateAction,
    progress: Option<&BridgeSelectionActionProgress>,
) -> ProgressStep {
    let fill = match progress {
        None => ProgressFill::Empty,
        Some(progress) => progress
            .fraction
            .map_or(ProgressFill::Indeterminate, |fraction| ProgressFill::Counted(fraction as f32)),
    };
    let total = progress.map(|progress| progress.total);
    ProgressStep { label: StepLabel::SelectionAction { action, total }, fill }
}

impl Render for GpuiImportBulkCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.card(window, cx).unwrap_or_else(|| Empty.into_any_element())
    }
}

impl Render for GpuiImportBulk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let card = match self.card.read(cx).height.get() {
            Some(height) => {
                let room = StyleRefinement::default().flex_none().w(WIDTH).h(height);
                self.card.clone().cached(room).into_any_element()
            }
            None => self.card.clone().into_any_element(),
        };
        let running = self.running_row(window, cx);
        // The auto margins center the column in a pane taller than it, and give way to the
        // scroll in a shorter one.
        let column = div()
            .flex()
            .flex_col()
            .flex_none()
            .m_auto()
            .w(WIDTH)
            .gap(ThemeSpace::GROUP)
            .child(card)
            .children(running);
        div().size_full().flex().flex_col().pt(ThemeSpace::SECTION).child(
            div()
                .id("import-bulk")
                .debug_selector(|| "import-bulk".into())
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .child(column),
        )
    }
}
