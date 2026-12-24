//! The pop-up of a source field, which reads what each source gives only while its menu is open.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{comma_line, SourceNamed},
    text,
    text_direction::TextDirection,
    BridgePersonEditTextRequest, BridgePersonSource, BridgePersonSourceMenus,
};
use bae_gpui_bae_kit_services::{AsyncSubscriptionReader, ImageCore, PersonSources};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AnchorBounds, MenuEntry, MenuKind,
    MenuPlacement, MenuRequest, PopUpButtonFace, PresentationId, Presentations,
};
use bae_gpui_picture_gallery::PictureServices;
use gpui::{
    div, App, Context, ElementId, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement,
    Render, Styled, Window,
};

use crate::{source_field::source_menu_lines, PersonField};

/// The value the person picked from a source.
pub(crate) struct SourcePicked {
    pub(crate) source: BridgePersonSource,
    pub(crate) value: SourceValue,
}

#[derive(Clone)]
pub(crate) enum SourceValue {
    /// A name or a bio.
    Text(String),
    /// The addresses of the links.
    Links(Vec<String>),
}

pub(crate) struct GpuiSourceFieldMenu<S, H> {
    services: PictureServices<S, H>,
    stack: Entity<Presentations>,
    field: PersonField,
    /// The person and the library language whose sources the menu asks.
    request: BridgePersonEditTextRequest,
    /// The source the field's value came from.
    checked: Option<BridgePersonSource>,
    menus: AsyncSubscriptionReader<BridgePersonSourceMenus>,
    open: Option<PresentationId>,
    anchor: AnchorBounds,
    focus: FocusHandle,
}

impl<S, H> EventEmitter<SourcePicked> for GpuiSourceFieldMenu<S, H>
where
    S: 'static,
    H: 'static,
{
}

impl<S: PersonSources, H: ImageCore> GpuiSourceFieldMenu<S, H> {
    pub(crate) fn new(
        field: PersonField,
        person_id: String,
        services: PictureServices<S, H>,
        stack: Entity<Presentations>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_self(Self::show_lines).detach();
        cx.observe(&stack, Self::follow_stack).detach();
        Self {
            services,
            stack,
            field,
            request: BridgePersonEditTextRequest { person_id, language: None },
            checked: None,
            menus: AsyncSubscriptionReader::default(),
            open: None,
            anchor: AnchorBounds::default(),
            focus: cx.focus_handle(),
        }
    }

    /// The field shows the text of `request`, which came from `checked`.
    pub(crate) fn follow(
        &mut self,
        request: BridgePersonEditTextRequest,
        checked: Option<BridgePersonSource>,
        cx: &mut Context<Self>,
    ) {
        self.request = request;
        self.checked = checked;
        cx.notify();
    }

    fn open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        drop(self.menus.close());
        let failures = self.services.clone();
        let in_window = window.window_handle().window_id();
        let (person_id, language) = (self.request.person_id.clone(), self.request.language.clone());
        self.menus.open(
            self.services.people().clone().source_menus(person_id, language),
            self.services.unanswered(),
            cx,
            |menu: &mut Self| &mut menu.menus,
            move |_, error, cx| failures.show_error(in_window, &error, cx),
            self.services.cancel_failed(),
        );
        let request = MenuRequest {
            entries: self.lines(cx),
            kind: MenuKind::PopUp,
            placement: MenuPlacement::UnderTrailing(self.anchor.get()),
            highlighted: None,
        };
        self.open = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        cx.notify();
    }

    fn lines(&self, cx: &Context<Self>) -> Vec<MenuEntry> {
        let strings = self.services.strings().read(cx);
        let menus = self.menus.value();
        let menu = cx.weak_entity();
        let pick = move |source, value: SourceValue, cx: &mut App| {
            // A released field has no value to fill.
            drop(menu.update(cx, |_, cx| cx.emit(SourcePicked { source, value })));
        };
        match self.field {
            PersonField::Name | PersonField::Bio => {
                let model = menus.map(|menus| match self.field {
                    PersonField::Name => menus.name.clone(),
                    PersonField::Bio | PersonField::Links => menus.bio.clone(),
                });
                source_menu_lines(
                    self.field,
                    model.map(Into::into),
                    self.checked,
                    String::clone,
                    Rc::new(move |source, value: &String, _, cx| {
                        pick(source, SourceValue::Text(value.clone()), cx)
                    }),
                    strings,
                )
            }
            PersonField::Links => source_menu_lines(
                self.field,
                menus.map(|menus| menus.links.clone().into()),
                self.checked,
                |urls: &Vec<String>| {
                    comma_line(urls.iter().map(|url| Cow::Borrowed(url.as_str())), strings).unwrap_or_default()
                },
                Rc::new(move |source, urls: &Vec<String>, _, cx| {
                    pick(source, SourceValue::Links(urls.clone()), cx)
                }),
                strings,
            ),
        }
    }

    /// Give the open menu the answers the sources have given since it was drawn.
    fn show_lines(&mut self, cx: &mut Context<Self>) {
        let Some(menu) = self.open.and_then(|id| self.stack.read(cx).menu(id)) else { return };
        let lines = self.lines(cx);
        menu.update(cx, |menu, cx| menu.show(lines, cx));
    }

    /// A menu that closed reads its sources no longer.
    fn follow_stack(&mut self, stack: Entity<Presentations>, cx: &mut Context<Self>) {
        if self.open.is_some_and(|id| !stack.read(cx).is_open(id)) {
            self.open = None;
            drop(self.menus.close());
            cx.notify();
        }
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiSourceFieldMenu<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.services.strings().read(cx);
        let label = text!(strings, Localizable, "Source").into_owned();
        let value =
            self.checked.map_or_else(|| label.clone(), |source| source.name(strings).into_owned());
        let id = ElementId::from(match self.field {
            PersonField::Name => "person-name-source",
            PersonField::Bio => "person-bio-source",
            PersonField::Links => "person-links-source",
        });
        let menu = cx.weak_entity();
        let button = PopUpButtonFace {
            control: Control::new(id, label, &self.focus),
            value: value.into(),
            native: false,
            width: None,
            expanded: self.open.is_some(),
            direction: TextDirection::translated(strings),
            theme: self.services.theme().read(cx).theme(),
        }
        .element(
            move |window, cx| {
                // A released field has no menu to open.
                drop(menu.update(cx, |menu, cx| menu.open_menu(window, cx)));
            },
            cx,
        );
        div().relative().flex().flex_none().child(button).child(self.anchor.record())
    }
}
