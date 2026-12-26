use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    diagnostics::debug_answered_field_gone, strings::Strings, theme::GpuiWindowTheme,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::{
    commit_fields::{FieldNotStored, Stored},
    serial_commands::SerialCommands,
};
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Context, Entity, Focusable, IntoElement, Render, Subscription, Task, Window};

use crate::EditingCommitCommands;

type Save = dyn Fn(String, &mut Window, &mut App) -> Shared<Task<Stored>>;

/// The latest write a field sent.
struct SentWrite {
    answer: Shared<Task<Stored>>,
    /// Shows the stored value once the write has answered.
    _shows_stored: Task<()>,
}

/// The editable draft and the writes that have been sent for it.
pub struct CommittedTextField {
    editor: Entity<TextEditor>,
    /// Whether the field takes digits alone, so that its text writes a number.
    digits: bool,
    stored: String,
    sent: String,
    edited: bool,
    /// Whether a pause in typing sends what was typed.
    saves_after_pause: bool,
    suppress_blur: bool,
    /// The stored value changed while the field could not show it: it had the focus or unsent
    /// text, or its latest write had not answered.
    stored_unshown: bool,
    timer: Option<Task<()>>,
    write: Option<SentWrite>,
    save: Rc<Save>,
    _edits: Subscription,
}

impl CommittedTextField {
    pub const DELAY: Duration = Duration::from_millis(400);

    /// A field whose writes leave one at a time, each once `save` has answered the one before.
    pub fn new(
        options: EditorOptions,
        stored: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        save: impl Fn(String, &mut Window, &mut App) -> Task<Stored> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let writes = SerialCommands::default();
        let save = Rc::new(save);
        Self::queued(
            options,
            stored,
            strings,
            theme,
            move |text, window, cx| {
                let save = save.clone();
                writes.push(move |window, cx| save(text, window, cx), window, cx)
            },
            window,
            cx,
        )
    }

    /// A field whose `save` puts each write in an order that it shares with other writes, and
    /// returns that write's answer.
    pub fn queued(
        options: EditorOptions,
        stored: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<Stored>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let digits = matches!(options.input, InputKind::Digits(_));
        let editor = BoxedField::editor(options, stored.clone(), strings, theme, window, cx);
        editor.update(cx, |editor, _| editor.set_submit_handler());
        let edits = cx.subscribe_in(&editor, window, |field, _, event, window, cx| match event {
            EditorEvent::Edited { .. } => field.schedule(window, cx),
            EditorEvent::Submitted => field.commit(window, cx),
            EditorEvent::Blurred => field.on_blur(window, cx),
            EditorEvent::Escaped => {}
        });
        let sent = editor.read(cx).text().to_owned();
        Self {
            editor,
            digits,
            stored,
            sent,
            edited: false,
            saves_after_pause: true,
            suppress_blur: false,
            stored_unshown: false,
            timer: None,
            write: None,
            save: Rc::new(save),
            _edits: edits,
        }
    }

    pub fn editor(&self) -> &Entity<TextEditor> {
        &self.editor
    }

    /// Has the field send what was typed only on Return and when it is left, for a value that is
    /// wrong until it is whole.
    pub fn save_only_when_finished(&mut self) {
        self.saves_after_pause = false;
    }

    /// Empties the field if it still has the `saved` text, for a value that is not read back.
    pub fn empty_if_still(&mut self, saved: &str, window: &Window, cx: &mut Context<Self>) {
        if self.editor.read(cx).text() == saved {
            self.edited = false;
            self.sent.clear();
            self.editor.update(cx, |editor, cx| editor.set_text(String::new(), window, cx));
        }
    }

    /// Has the field commit when `commands` asks the fields of its form to.
    pub fn follow(
        &mut self,
        commands: &EditingCommitCommands,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(commands.requests(), window, |field, _, request, window, cx| {
            // A request for the texts alone waits for no write made after it, which may be in
            // line behind the command that asks.
            let answer = if request.is_for_texts() {
                field.send_typed(window, cx)
            } else {
                field.send_unanswered(window, cx).map(FutureExt::shared)
            };
            if let Some(answer) = answer {
                request.add(answer);
            }
        })
        .detach();
    }

    /// Takes the stored value, which the field shows once it is left and core has stored what
    /// it sent.
    pub fn update_stored(&mut self, text: String, window: &Window, cx: &mut Context<Self>) {
        if self.stored == text {
            return;
        }
        self.stored = text;
        self.stored_unshown = true;
        self.show_stored(window, cx);
    }

    /// Sends what was typed, and again a refused text that the field still shows, takes the
    /// focus, and answers the latest write if core has not answered it.
    fn send_typed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Shared<Task<Stored>>> {
        self.commit(window, cx);
        if self.shows_refused_text(cx) {
            self.send(window, cx);
        }
        let answer = self.write.as_ref().map(|write| write.answer.clone());
        let answer = answer.filter(|answer| answer.peek().is_none());
        if self.editor.read(cx).focus_handle(cx).is_focused(window) {
            self.suppress_blur = true;
            self.editor.update(cx, |editor, cx| editor.cancel_preedit(window, cx));
            window.blur(cx);
        }
        answer
    }

    /// Does what [`Self::send_typed`] does, and answers whether core stored the write that the
    /// field waits on, or the latest write that replaced it during the wait, so that what
    /// follows the answer acts on the text the person reads. It answers `None` when the field
    /// waits on no write.
    fn send_unanswered(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Task<Stored>> {
        let mut awaited = self.send_typed(window, cx)?;
        let field = cx.entity();
        Some(cx.spawn(async move |_, cx| loop {
            let stored = awaited.clone().await;
            let latest = field
                .read_with(cx, |field, _| field.write.as_ref().map(|write| write.answer.clone()));
            match latest {
                Some(latest) if !latest.ptr_eq(&awaited) => awaited = latest,
                _ => return stored,
            }
        }))
    }

    /// The field's text as it is stored: the text, or for digits the number it writes, with
    /// no zeros in front, one zero for a text of zeros, and an empty text as it is.
    fn text_to_store(&self, cx: &App) -> String {
        let text = self.editor.read(cx).text();
        let significant = text.trim_start_matches('0');
        if !self.digits {
            text.to_owned()
        } else if significant.is_empty() {
            text.chars().take(1).collect()
        } else {
            significant.to_owned()
        }
    }

    fn on_blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A field that was left shows its text as it is stored.
        let text = self.text_to_store(cx);
        self.editor.update(cx, |editor, cx| editor.set_text(text, window, cx));
        // The blur that a commit request makes sends nothing: the request has sent the text.
        if !std::mem::take(&mut self.suppress_blur) {
            self.commit(window, cx);
        }
        self.show_stored(window, cx);
    }

    /// Shows a stored value that the field held back, once nothing is in its way. Text that
    /// differs from what was last sent is still to be sent: the focus moves before the field is
    /// told that it was left, which sends that text. An answer that arrives while a later write
    /// waits is older than what the field shows. A text that core refused stays.
    fn show_stored(&mut self, window: &Window, cx: &mut Context<Self>) {
        let editor = self.editor.read(cx);
        if self.stored_unshown
            && !editor.focus_handle(cx).is_focused(window)
            && self.text_to_store(cx) == self.sent
            && self.write.as_ref().is_none_or(|write| matches!(write.answer.peek(), Some(Ok(()))))
        {
            self.restore_stored(window, cx);
        }
    }

    fn restore_stored(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.stored_unshown = false;
        self.edited = false;
        self.editor.update(cx, |editor, cx| editor.set_text(self.stored.clone(), window, cx));
        self.sent = self.editor.read(cx).text().to_owned();
    }

    fn schedule(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.edited = true;
        if !self.saves_after_pause {
            return;
        }
        let timer = cx.background_executor().timer(Self::DELAY);
        self.timer = Some(cx.spawn_in(window, async move |field, cx| {
            timer.await;
            cx.window_handle().update_unless_closed(cx, |window, cx| {
                field.update_unless_released(cx, |field, cx| {
                    // The timer is executing this callback and can detach itself.
                    if let Some(timer) = field.timer.take() {
                        timer.detach();
                    }
                    field.commit(window, cx);
                });
            });
        }));
    }

    /// Whether the person typed text that no write has sent.
    fn has_unsent_text(&self, cx: &App) -> bool {
        self.edited && self.text_to_store(cx) != self.sent
    }

    /// Sends what was typed, unless a write has sent it.
    pub fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        let unsent = self.has_unsent_text(cx);
        self.edited = false;
        if unsent {
            self.send(window, cx);
        }
    }

    /// Whether core refused the latest write and the field shows another text than the stored
    /// one.
    fn shows_refused_text(&self, cx: &App) -> bool {
        let answer = self.write.as_ref().and_then(|write| write.answer.peek());
        matches!(answer, Some(Err(FieldNotStored))) && self.text_to_store(cx) != self.stored
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.text_to_store(cx);
        self.sent.clone_from(&next);
        // What this write sends replaces a value stored before it.
        self.stored_unshown = false;
        let save = self.save.clone();
        let answer = save(next, window, cx);
        let answered = answer.clone();
        let shows_stored = cx.spawn_in(window, async move |field, cx| {
            // Once the text is stored, a value that the field held back can show.
            if answered.await.is_ok() {
                if let Err(error) =
                    field.update_in(cx, |field, window, cx| field.show_stored(window, cx))
                {
                    debug_answered_field_gone(&error);
                }
            }
        });
        self.write = Some(SentWrite { answer, _shows_stored: shows_stored });
    }
}

impl Render for CommittedTextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        self.editor.clone()
    }
}
