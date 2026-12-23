use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, TextEditor};
use futures_util::future::Shared;
use gpui::{App, Context, Entity, Focusable, IntoElement, Render, Subscription, Task, Window};

use crate::WriteQueue;

type Save = dyn Fn(String, &mut Window, &mut App) -> Shared<Task<()>>;

/// The editable draft and the writes that have been sent for it.
pub struct CommittedTextField {
    editor: Entity<TextEditor>,
    stored: String,
    sent: String,
    edited: bool,
    suppress_blur: bool,
    stored_changed_in_focus: bool,
    timer: Option<Task<()>>,
    write: Option<Shared<Task<()>>>,
    save: Rc<Save>,
    _edits: Subscription,
}

impl CommittedTextField {
    pub const DELAY: Duration = Duration::from_millis(400);

    /// A field whose writes leave one at a time, each once `save` has answered the one before.
    pub fn new(
        options: EditorOptions,
        stored: String,
        theme: GpuiTheme,
        save: impl Fn(String, &mut Window, &mut App) -> Task<()> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let writes = WriteQueue::default();
        let save = Rc::new(save);
        Self::queued(
            options,
            stored,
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
        theme: GpuiTheme,
        save: impl Fn(String, &mut Window, &mut App) -> Shared<Task<()>> + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = BoxedField::editor(options, stored.clone(), theme, window, cx);
        editor.update(cx, |editor, _| editor.set_submit_handler());
        let edits = cx.subscribe_in(&editor, window, |field, _, event, window, cx| match event {
            EditorEvent::Edited => field.schedule(window, cx),
            EditorEvent::Submitted => {
                field.commit(window, cx);
            }
            EditorEvent::Blurred => field.on_blur(window, cx),
            EditorEvent::Escaped => {}
        });
        let sent = editor.read(cx).text().to_owned();
        Self {
            editor,
            stored,
            sent,
            edited: false,
            suppress_blur: false,
            stored_changed_in_focus: false,
            timer: None,
            write: None,
            save: Rc::new(save),
            _edits: edits,
        }
    }

    pub fn editor(&self) -> &Entity<TextEditor> {
        &self.editor
    }

    pub fn update_stored(&mut self, text: String, window: &Window, cx: &mut Context<Self>) {
        if self.stored == text {
            return;
        }
        self.stored = text;
        if self.editor.read(cx).focus_handle(cx).is_focused(window) {
            self.stored_changed_in_focus = true;
        } else {
            self.restore_stored(window, cx);
        }
    }

    pub fn drain(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        self.commit(window, cx);
        if self.editor.read(cx).focus_handle(cx).is_focused(window) {
            self.suppress_blur = true;
            self.editor.update(cx, |editor, cx| editor.cancel_preedit(window, cx));
            window.blur(cx);
        }
        match self.write.clone() {
            Some(write) => cx.spawn(async move |_, _| write.await),
            None => Task::ready(()),
        }
    }

    fn on_blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let stored_changed = std::mem::take(&mut self.stored_changed_in_focus);
        if std::mem::take(&mut self.suppress_blur) {
            return;
        }
        let submitted = self.commit(window, cx);
        if stored_changed
            && !submitted
            && self.write.as_ref().is_none_or(|write| write.peek().is_some())
        {
            self.restore_stored(window, cx);
        }
    }

    fn restore_stored(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.edited = false;
        self.editor.update(cx, |editor, cx| editor.set_text(self.stored.clone(), window, cx));
        self.sent = self.editor.read(cx).text().to_owned();
    }

    fn schedule(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.edited = true;
        let timer = cx.background_executor().timer(Self::DELAY);
        self.timer = Some(cx.spawn_in(window, async move |field, cx| {
            timer.await;
            cx.update(|window, cx| {
                field
                    .update(cx, |field, cx| {
                        // The timer is executing this callback and can detach itself.
                        if let Some(timer) = field.timer.take() {
                            timer.detach();
                        }
                        field.commit(window, cx);
                    })
                    .ok();
            })
            .ok();
        }));
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.timer = None;
        let draft = self.editor.read(cx).text();
        if !std::mem::take(&mut self.edited) || draft == self.sent {
            return false;
        }
        let next = draft.to_owned();
        self.sent.clone_from(&next);
        let save = self.save.clone();
        self.write = Some(save(next, window, cx));
        true
    }
}

impl Render for CommittedTextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        self.editor.clone()
    }
}
