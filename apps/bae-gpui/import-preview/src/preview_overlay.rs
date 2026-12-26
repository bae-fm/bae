//! The sheet that plays one of a candidate's files before the import.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    line_clock::LineNow,
    strings::Strings,
    theme::{GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSize, ThemeSpace},
    BridgePreviewState,
};
use bae_gpui_bae_kit_services::{PlaybackStore, PreviewAudio};
use bae_gpui_bae_kit_views::{
    focus::keep_tab_inside, modal_overlay, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, PlayPauseControl, PlayPauseLook,
};
use bae_gpui_components::{GpuiCloseButton, GpuiSheet, LineCut, SheetLayout};
use gpui::{
    div, px, AnyElement, App, AppContext, ClickEvent, Context, Empty, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, KeyDownEvent, LayoutDirection, ParentElement,
    Render, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use crate::preview_progress_view::GpuiPreviewProgressView;

/// The file the preview plays: its name, *Close*, *Play* or *Pause* and the seek bar, in a sheet
/// over the window. Closing it, Escape and a click beside it stop the audio. It draws nothing
/// while no preview plays.
pub struct GpuiPreviewOverlay {
    preview: Entity<BridgePreviewState>,
    audio: Arc<dyn PreviewAudio>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    progress: Entity<GpuiPreviewProgressView>,
    /// Takes the keys, which the caller gives it as it shows the overlay.
    focus: FocusHandle,
    close: FocusHandle,
    play: FocusHandle,
}

impl GpuiPreviewOverlay {
    pub fn new(
        store: &Entity<PlaybackStore>,
        audio: Arc<dyn PreviewAudio>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: LineNow,
        report_bug: Rc<dyn Fn(AppBug)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let preview = store.read(cx).preview().clone();
        cx.observe(&preview, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let progress = cx.new(|cx| {
            GpuiPreviewProgressView::new(
                store,
                audio.clone(),
                strings.clone(),
                theme.clone(),
                now,
                report_bug,
                cx,
            )
        });
        Self {
            preview,
            audio,
            strings,
            theme,
            progress,
            focus: cx.focus_handle(),
            close: cx.focus_handle(),
            play: cx.focus_handle(),
        }
    }

    fn sheet(&self, name: SharedString, is_playing: bool, cx: &App) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let audio = self.audio.clone();
        let close = GpuiCloseButton::element(
            "preview-close",
            &self.close,
            theme,
            strings,
            move |_, _| audio.preview_stop(),
            cx,
        );
        let audio = self.audio.clone();
        let play = PlayPauseControl {
            focus: &self.play,
            is_playing,
            icon_size: GpuiThemeIcon::MEDIUM,
            side: ThemeSize::HIT_TARGET,
            look: PlayPauseLook::Bare,
            theme,
        }
        .element(strings, move |play, _, _| audio.preview_set_paused(!play), cx);
        let title = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_overflow(LineCut::FileName.overflow())
            .child(shown_text(name, cx));
        let content = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(div().flex().items_center().child(title).child(close))
            .child(
                div()
                    .flex()
                    // Playback controls keep their order in each language.
                    .layout_direction(LayoutDirection::LeftToRight)
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(play)
                    .child(div().flex_1().h(px(20.)).child(
                        self.progress.clone().cached(StyleRefinement::default().size_full()),
                    )),
            );
        GpuiSheet {
            width: px(400.),
            layout: SheetLayout::Content(None),
            content: content.into_any_element(),
            footer: None,
            theme,
            dimmed: false,
        }
        .into_any_element()
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" && !event.keystroke.modifiers.modified() {
            cx.stop_propagation();
            self.audio.preview_stop();
        }
    }
}

impl Focusable for GpuiPreviewOverlay {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for GpuiPreviewOverlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (name, is_playing) = match self.preview.read(cx) {
            BridgePreviewState::Idle => return Empty.into_any_element(),
            BridgePreviewState::Playing { target, .. } => (target.name.clone(), true),
            BridgePreviewState::Paused { target, .. } => (target.name.clone(), false),
        };
        let theme = self.theme.read(cx).theme();
        // The face keeps the pointer from the scrim under it, so that neither a press on the
        // sheet nor a seek let go beside it is a click beside the sheet.
        let face = div().occlude().child(self.sheet(name.into(), is_playing, cx));
        let audio = self.audio.clone();
        let overlay = modal_overlay(face, theme, true, window)
            .id("preview-scrim")
            .debug_selector(|| "preview-scrim".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_click(move |event: &ClickEvent, _, _| {
                // GPUI makes Space and Enter on the focused overlay a click too.
                if !event.is_keyboard() {
                    audio.preview_stop();
                }
            });
        keep_tab_inside(overlay, &self.focus).into_any_element()
    }
}
