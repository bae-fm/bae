use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_services::{CreateLibraryForm, HostWiring, LibraryBootstrapHost};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonTone, GpuiButton, Presentations,
};
use bae_gpui_components::{
    FieldColumn, GpuiProgressContainer, GpuiStep, GpuiStepActions, GpuiTextField,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    ParentElement, Pixels, Render, Styled, Subscription, Window,
};

use crate::failure_notice::FailureNotice;

/// The width of the name's field column.
const FIELD_WIDTH: Pixels = px(400.);

pub(crate) enum CreateEvent<P> {
    Cancelled,
    Created(Arc<P>),
}

/// The step before a library is made: it asks the creator's name, which becomes their profile,
/// then creates the library and shows the steps the create runs.
pub(crate) struct GpuiWelcomeCreate<H: LibraryBootstrapHost> {
    form: Entity<CreateLibraryForm<H::Prepared>>,
    name: Entity<TextEditor>,
    wiring: HostWiring<H>,
    device_name: String,
    feed_failed: fn(BridgeError),
    progress: Option<Entity<GpuiProgressContainer>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    cancel: FocusHandle,
    create: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<H: LibraryBootstrapHost> EventEmitter<CreateEvent<H::Prepared>> for GpuiWelcomeCreate<H> {}

impl<H: LibraryBootstrapHost> GpuiWelcomeCreate<H> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        wiring: HostWiring<H>,
        device_name: String,
        feed_failed: fn(BridgeError),
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        stack: Entity<Presentations>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let form = cx.new(|_| CreateLibraryForm::default());
        let words = strings.read(cx);
        let options = EditorOptions {
            id: "welcome-name".into(),
            label: text!(words, Localizable, "Your name").into_owned().into(),
            placeholder: text!(
                words,
                Localizable,
                "Appears on your profile, ratings and playlists"
            )
            .into_owned()
            .into(),
            input: InputKind::Text,
        };
        let color_theme = theme.read(cx).theme();
        let name = BoxedField::editor(options, String::new(), color_theme, window, cx);
        name.update(cx, |name, _| {
            name.set_submit_handler();
            name.set_escape_handler();
        });
        window.focus(&name.focus_handle(cx), cx);
        let events = cx.subscribe_in(&name, window, |view, name, event, _, cx| match event {
            EditorEvent::Edited => {
                let text = name.read(cx).text().to_owned();
                view.form.update(cx, |form, cx| form.set_name(text, cx));
            }
            EditorEvent::Submitted => view.create(cx),
            EditorEvent::Escaped => view.leave(cx),
            EditorEvent::Blurred => {}
        });
        let changes = cx.observe_in(&form, window, Self::form_changed);
        let themes = cx.observe(&theme, |_, _, cx| cx.notify());
        let languages = cx.observe(&strings, |_, _, cx| cx.notify());
        Self {
            form,
            name,
            wiring,
            device_name,
            feed_failed,
            progress: None,
            theme,
            strings,
            stack,
            cancel: cx.focus_handle().tab_stop(true),
            create: cx.focus_handle().tab_stop(true),
            _subscriptions: [events, changes, themes, languages],
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let host = self.wiring.host().clone();
        let device_name = self.device_name.clone();
        let reporter = self.wiring.reporter().clone();
        let unanswered = self.wiring.unanswered().clone();
        let feed_failed = self.feed_failed;
        self.form.update(cx, |form, cx| {
            form.create(host, device_name, reporter, &unanswered, feed_failed, cx)
        });
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.form.update(cx, |form, cx| form.cancel(cx));
        cx.emit(CreateEvent::Cancelled);
    }

    fn form_changed(
        &mut self,
        form: Entity<CreateLibraryForm<H::Prepared>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let running = form.read(cx).progress().is_some();
        if running && self.progress.is_none() {
            let strings = self.strings.clone();
            let theme = self.theme.clone();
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
        if let Some(prepared) = form.update(cx, |form, _| form.take_prepared()) {
            cx.emit(CreateEvent::Created(prepared));
        }
        cx.notify();
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcomeCreate<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Start a new library").into_owned();
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let create_label = text!(strings, Localizable, "Create").into_owned();
        let direction = TextDirection::translated(strings);
        let field = GpuiTextField {
            label: Some(text!(strings, Localizable, "Your name").into_owned().into()),
            editor: self.name.clone(),
            note: None,
        };
        let column = div().w(FIELD_WIDTH).child(FieldColumn::element(
            vec![field],
            None,
            ThemeSpace::RELATED,
            false,
            direction,
            theme,
            window,
            cx,
        ));
        let form = self.form.read(cx);
        let can_create = form.can_create();
        let error = form.error().cloned().and_then(|error| {
            FailureNotice {
                id: "welcome-create-failure",
                title: None,
                advice: None,
                error: &error,
                retry: None,
            }
            .element(&self.stack, theme, &self.strings, window, cx)
        });
        let cancel = cx.listener(|view, _: &(), _, cx| view.leave(cx));
        let create = cx.listener(|view, _: &(), _, cx| view.create(cx));
        let actions = GpuiStepActions::element([
            GpuiButton {
                kind: ButtonKind::Borderless,
                tone: ButtonTone::Neutral,
                ..Default::default()
            }
            .element(
                Control::new("welcome-cancel", cancel_label, &self.cancel),
                theme,
                ButtonAction::Press,
                move |window, cx| cancel(&(), window, cx),
                cx,
            ),
            GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
                Control::new("welcome-create-confirm", create_label, &self.create)
                    .enabled(can_create),
                theme,
                ButtonAction::Default,
                move |window, cx| create(&(), window, cx),
                cx,
            ),
        ]);
        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(column)
            .children(self.progress.clone())
            .children(error)
            .child(actions);
        GpuiStep { title: title.into(), text: None, theme }.element(
            "welcome-create-title",
            [content.into_any_element()],
            cx,
        )
    }
}
