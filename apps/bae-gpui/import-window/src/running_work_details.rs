//! The popover of a running work: what runs, how much of it, and Cancel all for the work that can
//! be stopped.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeImportCounts,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonSize, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiProgress, GpuiProgressLine, ProgressFill};
use gpui::{
    div, AnyElement, App, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::import_list_controls::{
    ImportListControls, ImportListControlsState, Work, DETAILS_WIDTH,
};

pub(crate) struct RunningWorkDetails {
    work: Work,
    controls: Entity<ImportListControls>,
    focus: FocusHandle,
    line: FocusHandle,
    cancel: FocusHandle,
}

impl RunningWorkDetails {
    pub(crate) fn new(
        work: Work,
        controls: Entity<ImportListControls>,
        focus: FocusHandle,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&controls, |_, _, cx| cx.notify()).detach();
        Self { work, controls, focus, line: cx.focus_handle(), cancel: cx.focus_handle() }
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
            ProgressFill::Counted(ImportListControlsState::identified_fraction(counts)),
            theme,
            |_, _, _| (),
            cx,
        );
        let line = GpuiProgressLine { phase: label.clone(), count: Some(detail.into()) }.element(
            DETAILS_WIDTH,
            bar,
            theme,
            window,
            cx,
        );
        let go = controls.actions.on_go_to_unidentified.clone();
        let help =
            text!(strings, Localizable, "Go to a candidate still being identified").into_owned();
        let control = Control::new("import-go-to-unidentified", label, &self.line);
        let view = control
            .element(div().child(line), Role::Button, theme)
            .aria_description(help.clone())
            .tooltip(help_tip(help.into(), theme));
        let line = control.pressed_button(view, false, move |window, cx| go(window, cx), cx);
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

    fn scans(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let controls = self.controls.read(cx);
        let strings = controls.strings.read(cx);
        let folders = controls.state().scanning_folders.iter().map(|scan| {
            let found = text!(strings, Core, "ui.import.scan.found", scan.found).into_owned();
            div()
                .flex()
                .justify_between()
                .gap(ThemeSpace::GROUP)
                .child(
                    div()
                        .min_w_0()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(shot_text(SharedString::from(scan.folder.name.clone()), cx)),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shot_text(SharedString::from(found), cx)),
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
                Work::Scans => self.scans(theme, cx),
            })
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("running-work")
            .track_focus(&self.focus)
            .children(content)
    }
}
