//! A name pattern as one field to type in, with its values as chips among the typed text. Every
//! change is sent as it is made. The writes leave one at a time, and the newest pattern that waits
//! replaces an older one. The field shows what the person types while it has the focus, and the
//! stored pattern once it has lost the focus and its writes have answered.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_form_fields::{
    BoxedField, ChipValue, EditorEvent, EditorOptions, FieldPiece, InputKind, TextEditor,
};
use gpui::{
    AnyWindowHandle, App, Context, Entity, Focusable, IntoElement, Render, SharedString,
    Subscription, Task, Window,
};

type Save = dyn Fn(Vec<FieldPiece>, &mut App) -> Task<()>;

/// The patterns a field has handed on, while their writes run.
struct Writes {
    /// The pattern of the write that is running.
    handed: Vec<FieldPiece>,
    /// The newest pattern that waits for it.
    waiting: Option<Vec<FieldPiece>>,
}

pub struct SaveNameField {
    editor: Entity<TextEditor>,
    /// The pattern as it was last stored.
    stored: Vec<FieldPiece>,
    /// None while no write runs. The task that runs them shares it, so that they go on after the
    /// field has gone.
    writes: Rc<RefCell<Option<Writes>>>,
    save: Rc<Save>,
    window: AnyWindowHandle,
    _edits: Subscription,
}

impl SaveNameField {
    /// The field named `label`, which draws the `values` it knows as chips and shows `stored`.
    /// `save` stores a pattern and reports its own failure.
    #[expect(clippy::too_many_arguments, reason = "each is one part of the field")]
    pub fn new(
        id: &'static str,
        label: SharedString,
        values: Vec<ChipValue>,
        stored: Vec<FieldPiece>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        save: impl Fn(Vec<FieldPiece>, &mut App) -> Task<()> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let options = EditorOptions {
            id: id.into(),
            label,
            placeholder: SharedString::default(),
            input: InputKind::Text,
        };
        let editor = BoxedField::chips(options, values, strings, theme, window, cx);
        editor.update(cx, |editor, cx| editor.set_pieces(&stored, window, cx));
        let edits = cx.subscribe_in(&editor, window, |field, _, event, window, cx| match event {
            EditorEvent::Edited { .. } => field.submit(cx),
            // Return ends the typing, as in a field of a name.
            EditorEvent::Submitted => window.blur(cx),
            EditorEvent::Blurred => {
                field.submit(cx);
                field.settle(window, cx);
            }
            EditorEvent::Escaped => {}
        });
        Self {
            editor,
            stored,
            writes: Rc::default(),
            save: Rc::new(save),
            window: window.window_handle(),
            _edits: edits,
        }
    }

    pub fn editor(&self) -> &Entity<TextEditor> {
        &self.editor
    }

    /// Takes the stored pattern, which the field shows once it is left and its writes have
    /// answered.
    pub fn update_stored(
        &mut self,
        stored: Vec<FieldPiece>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stored = stored;
        self.settle(window, cx);
    }

    /// Takes the words of a language: the field's name and its chips'.
    pub fn set_words(
        &mut self,
        label: SharedString,
        values: Vec<ChipValue>,
        cx: &mut Context<Self>,
    ) {
        self.editor.update(cx, |editor, cx| {
            editor.set_words(label, SharedString::default(), cx);
            editor.set_chips(values, cx);
        });
    }

    /// Puts the chip of the value at `index` at the end of the pattern, after what is typed.
    pub fn add(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor.focus_handle(cx).is_focused(window) {
            window.blur(cx);
        }
        self.editor.update(cx, |editor, cx| editor.append_chip(index, window, cx));
    }

    /// Sends the field's pattern, after the writes before it.
    fn submit(&mut self, cx: &mut Context<Self>) {
        let pieces = self.editor.read(cx).pieces();
        {
            let mut writes = self.writes.borrow_mut();
            if let Some(writes) = writes.as_mut() {
                if writes.waiting.as_ref().unwrap_or(&writes.handed) != &pieces {
                    writes.waiting = Some(pieces);
                }
                return;
            }
            if pieces == self.stored {
                return;
            }
            *writes = Some(Writes { handed: pieces, waiting: None });
        }
        let (writes, save, window) = (self.writes.clone(), self.save.clone(), self.window);
        cx.spawn(async move |field, cx| {
            loop {
                let Some(handed) = writes.borrow().as_ref().map(|writes| writes.handed.clone())
                else {
                    break;
                };
                cx.update(|cx| save(handed, cx)).await;
                let mut running = writes.borrow_mut();
                let waiting = running.as_mut().and_then(|writes| writes.waiting.take());
                *running = waiting.map(|handed| Writes { handed, waiting: None });
            }
            // A field that has gone, or whose window has closed, shows nothing.
            window.update_unless_closed(cx, |window, cx| {
                field.update_unless_released(cx, |field, cx| field.settle(window, cx));
            });
        })
        .detach();
    }

    /// A field that is not being typed in and runs no write shows the stored pattern.
    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.read(cx);
        if editor.focus_handle(cx).is_focused(window)
            || self.writes.borrow().is_some()
            || editor.pieces() == self.stored
        {
            return;
        }
        let stored = self.stored.clone();
        self.editor.update(cx, |editor, cx| editor.set_pieces(&stored, window, cx));
    }
}

impl Render for SaveNameField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        self.editor.clone()
    }
}
