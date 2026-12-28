//! Above the pane of a release read from several folders: the folders it is made of, and the
//! action that reads them as releases of their own.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCandidateAction, BridgeImportCandidateHead, BridgeReleasePart,
};
use bae_gpui_bae_kit_views::{
    control::symbol, control::Control, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, AnchorBounds, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton, GpuiMenuItem, MeasuredHeight, MenuEntry, MenuKind, MenuPlacement,
    MenuRequest, PresentationId, Presentations,
};
use bae_gpui_services::{
    desktop_subscriptions::{HeadWatch, ImportSelectionObservation},
    importer::Importer,
};
use gpui::{
    div, App, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window,
};

use crate::ImportCandidateCommands;

/// What the view draws of the head of a release read from several folders.
#[derive(PartialEq)]
struct Combined {
    key: Vec<u8>,
    parts: Vec<BridgeReleasePart>,
    can_separate: bool,
}

/// What to draw of `head`, whose folder is the one selected where `selected`. A folder that stays
/// shown while another is selected takes no change.
fn combined(head: Option<&BridgeImportCandidateHead>, selected: bool) -> Option<Combined> {
    let head = head.filter(|head| head.part_count > 0)?;
    let separate = BridgeCandidateAction::Separate;
    Some(Combined {
        key: head.candidate.candidate_key.clone(),
        parts: head.candidate.parts.clone(),
        can_separate: selected && head.live.offers.iter().any(|offer| offer.action == separate),
    })
}

/// The shown candidate's folders, where it is read from several. It is empty, with no height,
/// for a release read from one folder.
pub struct ImportCombinedSourceView<I: Importer> {
    observation: Entity<ImportSelectionObservation>,
    commands: Entity<ImportCandidateCommands<I>>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    shown: Option<Combined>,
    head: HeadWatch,
    height: MeasuredHeight,
    folders_focus: FocusHandle,
    folders_anchor: AnchorBounds,
    separate_focus: FocusHandle,
    menu: Option<PresentationId>,
    _subscriptions: [Subscription; 3],
}

impl<I: Importer> ImportCombinedSourceView<I> {
    pub fn new(
        observation: Entity<ImportSelectionObservation>,
        commands: Entity<ImportCandidateCommands<I>>,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&observation, |view, _, cx| view.follow(cx)),
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        let mut view = Self {
            observation,
            commands,
            stack,
            strings,
            theme,
            shown: None,
            head: HeadWatch::default(),
            height: MeasuredHeight::default(),
            folders_focus: cx.focus_handle(),
            folders_anchor: AnchorBounds::default(),
            separate_focus: cx.focus_handle(),
            menu: None,
            _subscriptions: subscriptions,
        };
        view.follow(cx);
        view
    }

    /// What the view's cached view takes as its height.
    pub(crate) fn height(&self) -> &MeasuredHeight {
        &self.height
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let observation = self.observation.read(cx);
        let shown = observation.shown(cx);
        let selected = shown.is_some_and(|reads| observation.is_selected(&reads.key));
        let head = shown.map(|reads| reads.head.clone());
        self.head.follow(head.as_ref(), |head| cx.observe(head, |view, _, cx| view.follow(cx)));
        self.show(head.and_then(|head| combined(head.read(cx).as_ref(), selected)), cx);
    }

    fn show(&mut self, next: Option<Combined>, cx: &mut Context<Self>) {
        if self.shown != next {
            self.shown = next;
            cx.notify();
        }
    }

    /// The folders' button's press: sets whether the menu of the folders is open, each line of
    /// which shows its folder.
    fn set_folders_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shown_menu = self.menu;
        if !self.stack.update(cx, |stack, cx| stack.set_open(shown_menu, open, window, cx)) {
            return;
        }
        let shown = self.shown.as_ref().expect("the folders' button is a combined release's");
        let entries = shown
            .parts
            .iter()
            .map(|part| {
                let (commands, path) = (self.commands.clone(), part.folder_path.clone());
                MenuEntry::Item(GpuiMenuItem::new(
                    SharedString::from(part.name.clone()),
                    move |window, cx: &mut App| {
                        commands.update(cx, |commands, cx| commands.show_folder(&path, window, cx))
                    },
                ))
            })
            .collect();
        let request = MenuRequest {
            entries,
            kind: MenuKind::Menu,
            placement: MenuPlacement::Below(self.folders_anchor.get()),
            highlighted: None,
        };
        self.menu = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        cx.notify();
    }
}

impl<I: Importer> Render for ImportCombinedSourceView<I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else {
            // Measured while empty too, so that the pane gives it no room.
            return div()
                .w_full()
                .relative()
                .child(self.height.measure(cx).absolute().inset_0())
                .into_any_element();
        };
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Combined folders").into_owned();
        let folders = text!(strings, Localizable, "Source folders").into_owned();
        let keep = text!(strings, Localizable, "Keep as separate releases").into_owned();
        let expanded = self.menu.is_some_and(|id| self.stack.read(cx).is_open(id));
        let view = cx.weak_entity();
        let folders =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("import-combined-folders", folders, &self.folders_focus),
                    theme,
                    ButtonAction::Menu { expanded },
                    move |window, cx| {
                        view.update(cx, |view, cx| view.set_folders_open(!expanded, window, cx))
                            .expect("a drawn button's view lives");
                    },
                    cx,
                );
        let (commands, key) = (self.commands.clone(), shown.key.clone());
        let keep =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("import-combined-separate", keep, &self.separate_focus)
                        .enabled(shown.can_separate),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        let key = key.clone();
                        commands.update(cx, |commands, cx| {
                            commands.separate_shown_candidate(key, window, cx)
                        })
                    },
                    cx,
                );
        let glyph = symbol(
            "folder.svg",
            GpuiThemeIcon::MEDIUM.symbol_size(),
            theme.color(GpuiThemeColor::TEXT_PRIMARY),
        );
        let heading = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .child(glyph)
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(shown_text(title, cx)));
        div()
            .w_full()
            .flex()
            .items_start()
            .gap(ThemeSpace::EDGE)
            .p(ThemeSpace::EDGE)
            .bg(theme.surfaces().elevated)
            .child(heading)
            .child(div().relative().flex().child(folders).child(self.folders_anchor.record()))
            .child(keep)
            .relative()
            .child(self.height.measure(cx).absolute().inset_0())
            .into_any_element()
    }
}
