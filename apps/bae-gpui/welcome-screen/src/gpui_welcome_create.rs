use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_services::{CreateLibraryForm, HostWiring, LibraryBootstrapHost};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_form_fields::{EditorEvent, TextEditor};
use gpui::{
    div, App, AppContext, Context, Entity, EventEmitter, IntoElement, ParentElement, Render,
    Styled, Subscription, Window,
};

use crate::{
    gpui_welcome_name_step::{name_editor, GpuiWelcomeNameStep},
    GpuiWelcomeContext,
};

pub(crate) enum CreateEvent<P> {
    Cancelled,
    Created(Arc<P>),
}

/// The step before a library is made: it asks the creator's name, which becomes their profile,
/// then creates the library and shows the steps the create runs.
pub(crate) struct GpuiWelcomeCreate<H: LibraryBootstrapHost> {
    wiring: HostWiring<H>,
    context: GpuiWelcomeContext,
    form: Entity<CreateLibraryForm<H::Prepared>>,
    name: Entity<TextEditor>,
    progress: Option<Entity<GpuiProgressContainer>>,
    _subscriptions: [Subscription; 5],
}

impl<H: LibraryBootstrapHost> EventEmitter<CreateEvent<H::Prepared>> for GpuiWelcomeCreate<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcomeCreate<H> {
    pub(crate) fn new(
        wiring: HostWiring<H>,
        context: GpuiWelcomeContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let form = cx.new(|_| CreateLibraryForm::default());
        let theme = context.theme.clone();
        let name = name_editor("welcome-name", theme, &context.strings, window, cx);
        let events = cx.subscribe_in(&name, window, |view, name, event, _, cx| match event {
            EditorEvent::Edited { .. } => {
                let text = name.read(cx).text().to_owned();
                view.form.update(cx, |form, cx| form.set_name(text, cx));
            }
            EditorEvent::Escaped => view.leave(cx),
            EditorEvent::Submitted | EditorEvent::Blurred => {}
        });
        let changes = cx.observe_in(&form, window, Self::form_changed);
        let created = cx.subscribe(&form, |_, _, prepared: &Arc<_>, cx| {
            cx.emit(CreateEvent::Created(prepared.clone()));
        });
        let themes = cx.observe(&context.theme, |_, _, cx| cx.notify());
        let languages = cx.observe(&context.strings, |_, _, cx| cx.notify());
        Self {
            wiring,
            context,
            form,
            name,
            progress: None,
            _subscriptions: [events, changes, created, themes, languages],
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let wiring = &self.wiring;
        let host = wiring.host().clone();
        let device_name = self.context.computer.name.clone();
        let reporter = wiring.reporter().clone();
        let unanswered = wiring.unanswered().clone();
        let feed_failed = self.context.feed_failed;
        self.form.update(cx, |form, cx| {
            form.create(host, device_name, reporter, &unanswered, feed_failed, cx)
        });
    }

    /// Whether the library is being created. Core runs a creation to its end, so the step
    /// offers no way out meanwhile.
    pub(crate) fn creating(&self, cx: &App) -> bool {
        self.form.read(cx).progress().is_some()
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        cx.emit(CreateEvent::Cancelled);
    }

    fn form_changed(
        &mut self,
        form: Entity<CreateLibraryForm<H::Prepared>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let running = self.creating(cx);
        if running && self.progress.is_none() {
            let strings = self.context.strings.clone();
            let theme = self.context.theme.clone();
            let view = form.update(cx, |form, cx| {
                form.progress().map(|progress| {
                    GpuiProgressContainer::following_steps(
                        |_, _| div().into_any_element(),
                        progress.steps(),
                        strings,
                        theme,
                        cx,
                    )
                })
            });
            self.progress = view;
        } else if !running {
            self.progress = None;
        }
        self.name.update(cx, |name, cx| name.set_enabled(!running, window, cx));
        cx.notify();
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcomeCreate<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.context.strings.read(cx);
        let title = text!(strings, Localizable, "Start a new library").into_owned();
        let create_label = text!(strings, Localizable, "Create").into_owned();
        let form = self.form.read(cx);
        let view = cx.weak_entity();
        let cancel: WindowAction = Rc::new({
            let view = view.clone();
            move |_, cx| {
                view.update_unless_released(cx, |view, cx| view.leave(cx));
            }
        });
        let confirm: WindowAction = Rc::new(move |_, cx| {
            view.update_unless_released(cx, |view, cx| view.create(cx));
        });
        let step = GpuiWelcomeNameStep {
            title: title.into(),
            title_selector: "welcome-create-title",
            name: self.name.clone(),
            confirm_id: "welcome-create-confirm",
            confirm_label: create_label.into(),
            can_confirm: form.can_create(),
            can_cancel: !self.creating(cx),
            progress: self.progress.clone(),
            error: form.error().cloned(),
            cancel,
            confirm,
            stack: self.context.stack.clone(),
            theme: self.context.theme.read(cx).theme(),
            strings: self.context.strings.clone(),
        };
        div().size_full().child(step)
    }
}
