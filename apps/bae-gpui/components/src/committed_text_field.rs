use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    diagnostics::debug_answered_field_gone, strings::Strings, theme::GpuiWindowTheme,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::{commit_fields::Stored, serial_commands::SerialCommands};
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Context, Entity, Focusable, IntoElement, Render, Subscription, Task, Window};

use crate::committed_text::{CommittedText, TextWrite};
use crate::EditingCommitCommands;

type Save = dyn Fn(String, &mut Window, &mut App) -> Shared<Task<Stored>>;

/// The latest write a field sent.
struct SentWrite {
    answer: Shared<Task<Stored>>,
    /// Tells the field's text core's answer.
    _tells_text: Task<()>,
}

/// A text field for a value stored elsewhere, whose typed text is sent on blur, Return, or,
/// unless it saves only when finished, a pause in typing.
pub struct CommittedTextField {
    editor: Entity<TextEditor>,
    /// Whether the field takes digits alone, so that its text writes a number.
    digits: bool,
    /// The stored value, the person's draft over it and the write that sends the draft.
    text: CommittedText,
    /// Whether a pause in typing sends what was typed.
    saves_after_pause: bool,
    timer: Option<Task<()>>,
    write: Option<SentWrite>,
    save: Rc<Save>,
    _subscriptions: [Subscription; 2],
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
        let events = cx.subscribe_in(&editor, window, |field, _, event, window, cx| match event {
            EditorEvent::Edited { .. } => field.edited(window, cx),
            EditorEvent::Submitted => field.commit(CommittedText::send, window, cx),
            EditorEvent::Blurred => field.commit(CommittedText::leave, window, cx),
            EditorEvent::Escaped => {}
        });
        let focus = editor.read(cx).focus_handle(cx);
        let focused = cx.on_focus(&focus, window, |field, _, _| field.text.edit());
        let mut text = CommittedText::default();
        text.take(stored);
        Self {
            editor,
            digits,
            text,
            saves_after_pause: true,
            timer: None,
            write: None,
            save: Rc::new(save),
            _subscriptions: [events, focused],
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
        self.text.empty_if_still(saved);
        self.show(window, cx);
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
                field.finish(window, cx)
            } else {
                field.finish_unanswered(window, cx).map(FutureExt::shared)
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
        self.text.take(text);
        self.show(window, cx);
    }

    /// Sends what was typed that no write has sent, for a field whose row leaves its list.
    pub fn send_unsent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit(CommittedText::send_unsent, window, cx);
    }

    /// Ends the edit, sends what was typed and again a refused text that the field still shows,
    /// blurs the field if it has the focus, and answers the latest write if core has not
    /// answered it.
    fn finish(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Shared<Task<Stored>>> {
        self.commit(CommittedText::finish, window, cx);
        let waiting = self.write.as_ref().filter(|_| self.text.waits());
        let answer = waiting.map(|write| write.answer.clone());
        if self.editor.read(cx).focus_handle(cx).is_focused(window) {
            self.editor.update(cx, |editor, cx| editor.cancel_preedit(window, cx));
            window.blur(cx);
        }
        answer
    }

    /// Does what [`Self::finish`] does, and answers whether core stored the write that the
    /// field waits on, or the latest write that replaced it during the wait, so that what
    /// follows the answer acts on the text the person reads. It answers `None` when the field
    /// waits on no write.
    fn finish_unanswered(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Task<Stored>> {
        let mut awaited = self.finish(window, cx)?;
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

    /// What a write of `typed` sends: the text, or for digits the number it writes, with no
    /// zeros in front, one zero for a text of zeros, and an empty text as it is.
    fn sent_text(&self, typed: &str) -> String {
        let significant = typed.trim_start_matches('0');
        if !self.digits {
            typed.to_owned()
        } else if significant.is_empty() {
            typed.chars().take(1).collect()
        } else {
            significant.to_owned()
        }
    }

    /// Takes the editor's text as the draft, and waits for the person to stop typing.
    fn edited(&mut self, window: &Window, cx: &mut Context<Self>) {
        let typed = self.editor.read(cx).text().to_owned();
        let writing = self.sent_text(&typed);
        self.text.r#type(typed, writing);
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
                    field.commit(CommittedText::send, window, cx);
                });
            });
        }));
    }

    /// Ends the pause's wait, tells the text an event that can send, and starts the write that
    /// the event makes.
    fn commit(
        &mut self,
        event: impl FnOnce(&mut CommittedText) -> Option<TextWrite>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.timer = None;
        let write = event(&mut self.text);
        self.show(window, cx);
        if let Some(write) = write {
            self.send(write, window, cx);
        }
    }

    /// Has the editor draw the text that the field shows.
    fn show(&mut self, window: &Window, cx: &mut Context<Self>) {
        let shown = self.text.shown().to_owned();
        self.editor.update(cx, |editor, cx| editor.set_text(shown, window, cx));
    }

    fn send(&mut self, write: TextWrite, window: &mut Window, cx: &mut Context<Self>) {
        let TextWrite { id, text, .. } = write;
        let save = self.save.clone();
        let answer = save(text, window, cx);
        let answered = answer.clone();
        let tells_text = cx.spawn_in(window, async move |field, cx| {
            let stored = answered.await;
            if let Err(error) = field.update_in(cx, |field, window, cx| {
                field.text.answered(id, stored);
                field.show(window, cx);
            }) {
                debug_answered_field_gone(&error);
            }
        });
        self.write = Some(SentWrite { answer, _tells_text: tells_text });
    }
}

impl Render for CommittedTextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        self.editor.clone()
    }
}
