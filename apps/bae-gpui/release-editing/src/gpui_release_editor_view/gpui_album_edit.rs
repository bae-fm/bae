//! The editor of a saved release in a sheet over its window.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources, ReleaseEditing};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, GpuiButton, PresentationId,
    Presentations, SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiModalHeader, GpuiSheet, SheetLayout};
use bae_gpui_services::{importer::Importer, ui_store::show_error, ui_store::UiStore};
use gpui::{
    div, px, size, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, SharedString, Size, StatefulInteractiveElement, Styled, Task,
    WeakEntity, Window,
};

use super::{GpuiReleaseEditorView, SavedReleaseEditorEvent, SavedReleaseEditorParts};

/// The sheet's header over the editor, which scrolls under it.
pub struct GpuiAlbumEdit<E: ReleaseEditing, I: Importer, S, H: ImageCore> {
    editor: Entity<GpuiReleaseEditorView<E, I, S, H>>,
    /// What the header names the release by.
    name: SharedString,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    stack: WeakEntity<Presentations>,
    ui: Entity<UiStore>,
    /// The sheet in its window's stack, once it is open.
    presented: Option<PresentationId>,
    focus: FocusHandle,
    close_focus: FocusHandle,
}

impl<E, I, S, H> GpuiAlbumEdit<E, I, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    S: PersonSources,
    H: ImageCore,
{
    /// The sheet's size on a window of size `host`.
    pub fn sheet_size(host: Size<Pixels>) -> Size<Pixels> {
        let margin = px(80.);
        let width = (host.width - margin).max(px(760.)).min(px(1100.)).min(host.width);
        let height = (host.height - margin).max(px(600.)).min(px(1000.)).min(host.height);
        size(width, height)
    }

    /// Reads `release` of `album`, then shows its editor in a sheet; a failed read says why
    /// in the window's alert. Dropping the task cancels the read.
    pub fn open(
        parts: SavedReleaseEditorParts<E, I, S, H>,
        release: String,
        name: String,
        album: String,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<()> {
        let mut command = parts.services.unanswered().command();
        let read = parts.editing.open(release.clone());
        window.spawn(cx, async move |cx| {
            let answer = command.run(read).await;
            let shown = cx.update(|window, cx| match answer {
                Ok(form) => Self::present(parts, release, name, album, form, window, cx),
                Err(error) => {
                    let id = window.window_handle().window_id();
                    let services = &parts.services;
                    show_error(services.ui(), services.strings(), id, &error, None, cx)
                }
            });
            if let Err(error) = shown {
                tracing::debug!(%error, "A closed window shows no editor");
            }
        })
    }

    fn present(
        parts: SavedReleaseEditorParts<E, I, S, H>,
        release: String,
        name: String,
        album: String,
        form: E::Form,
        window: &mut Window,
        cx: &mut App,
    ) {
        let stack = parts.stack.clone();
        let (strings, theme) = (parts.services.strings().clone(), parts.theme.clone());
        let ui = parts.services.ui().clone();
        let sheet = cx.new(|cx| {
            let editor = {
                let release = release.clone();
                cx.new(|cx| GpuiReleaseEditorView::new(parts, release, form, window, cx))
            };
            cx.subscribe_in(&editor, window, move |sheet: &mut Self, _, event, window, cx| {
                sheet.close(window, cx);
                let SavedReleaseEditorEvent::Saved { album_id } = event else { return };
                // A release the save moved is shown where it went.
                if *album_id != album {
                    let (album_id, release) = (album_id.clone(), release.clone());
                    sheet.ui.update(cx, |ui, cx| {
                        ui.navigate_to_album(album_id, None, Some(release), cx)
                    });
                }
            })
            .detach();
            Self {
                editor,
                name: name.into(),
                strings,
                theme,
                stack: stack.downgrade(),
                ui,
                presented: None,
                focus: cx.focus_handle(),
                close_focus: cx.focus_handle(),
            }
        });
        let focus = sheet.read(cx).focus.clone();
        let cancel: WindowAction = {
            let sheet = sheet.downgrade();
            Rc::new(move |window, cx| {
                // A released sheet has closed already.
                drop(sheet.update(cx, |sheet, cx| sheet.close(window, cx)));
            })
        };
        let face: SheetFace = {
            let sheet = sheet.clone();
            Rc::new(move |covered, window, cx| sheet.read(cx).face(&sheet, covered, window, cx))
        };
        let request = SheetRequest { face, focus, cancel: Some(cancel), scrim: true };
        let id = stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx));
        sheet.update(cx, |sheet, _| sheet.presented = Some(id));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let (Some(id), Some(stack)) = (self.presented, self.stack.upgrade()) {
            stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
        }
    }

    fn face(
        &self,
        sheet: &Entity<Self>,
        covered: bool,
        window: &Window,
        cx: &App,
    ) -> gpui::AnyElement {
        let size = Self::sheet_size(window.viewport_size());
        let name = text!(self.strings.read(cx), Localizable, "Edit release").into_owned();
        GpuiSheet {
            width: size.width,
            layout: SheetLayout::Fixed { height: size.height, name: Some(name.into()) },
            content: sheet.clone().into_any_element(),
            footer: None,
            theme: self.theme.read(cx).theme(),
            dimmed: covered,
        }
        .into_any_element()
    }
}

impl<E, I, S, H> Render for GpuiAlbumEdit<E, I, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    S: PersonSources,
    H: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Edit release").into_owned();
        let close_words = text!(strings, Localizable, "Close").into_owned();
        let sheet = cx.weak_entity();
        let close = GpuiButton::default().element(
            Control::new("release-edit-close", close_words, &self.close_focus),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                drop(sheet.update(cx, |sheet, cx| sheet.close(window, cx)));
            },
            cx,
        );
        let header = GpuiModalHeader {
            title: title.into(),
            subtitle: Some(self.name.clone()),
            large: false,
            actions: vec![close],
            theme,
        };
        div().size_full().flex().flex_col().track_focus(&self.focus).child(header).child(
            div()
                .id("release-edit-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(self.editor.clone()),
        )
    }
}
