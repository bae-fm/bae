//! The person editor, which *Edit…* opens as a sheet over the window.

use std::{borrow::Cow, cell::Cell, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{comma_line, SourceNamed},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeBioEdit, BridgeLinkedRecord, BridgeLinksEdit, BridgeLookupCatalog, BridgeNameEdit,
    BridgePersonEditText, BridgePersonEditTextRequest,
};
use bae_gpui_bae_kit_services::{ImageCore, KeyedDetailReader, PersonEditDraft};
use bae_gpui_bae_kit_store::Delivery;
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, EntitySheet, GpuiButton, SheetFace,
    SheetRequest, WindowAction,
};
use bae_gpui_components::{
    GpuiDiscogsDataNotice, GpuiModalHeader, GpuiSegmentedControl, GpuiSheet, GpuiSheetFooter,
    Segment, SheetLayout,
};
use bae_gpui_picture_gallery::{
    GpuiPictureSections, KeptPictures, PICTURE_SECTIONS_HEIGHT, PICTURE_SECTIONS_WIDTH,
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, SharedString, StatefulInteractiveElement, Styled,
    Window,
};

use crate::{
    edit_form::GpuiEditForm,
    edit_section::{EditSectionOpening, GpuiEditSection},
    linked_records::GpuiLinkedRecords,
    other_names::OtherNameChange,
    person_link::GpuiLibraryPersonLink,
    sheet_write::run_sheet_write,
    source_field::GpuiSourceField,
    source_field_menu::{GpuiSourceFieldMenu, SourcePicked, SourceValue},
    GpuiKeptPictures, GpuiOtherNames, LibraryPageServices, PersonField, PersonHeadReader,
    PersonPageCore,
};

const WIDTH: Pixels = px(900.);
const HEIGHT: Pixels = px(720.);

/// The editor of one person: their pictures, name, other names, and the bio and links of each
/// library language. Save writes what the person changed in one write, which runs on after the
/// editor closes. A picture writes as the person changes it.
pub(crate) struct GpuiLibraryPersonEdit<S: PersonPageCore, H: ImageCore> {
    services: LibraryPageServices<S, H>,
    person_id: String,
    head: Entity<PersonHeadReader>,
    /// The text the fields show, with the request it answers.
    text: Option<(BridgePersonEditTextRequest, BridgePersonEditText)>,
    read: KeyedDetailReader<BridgePersonEditTextRequest, BridgePersonEditText>,
    draft: PersonEditDraft,
    other_names: Entity<GpuiOtherNames>,
    /// The kept pictures, which the editor and its sheet of the sources' pictures both show.
    kept: Entity<KeptPictures>,
    pictures: Entity<GpuiKeptPictures<S, H>>,
    name: Entity<GpuiSourceFieldMenu<S, H>>,
    bio: Entity<GpuiSourceFieldMenu<S, H>>,
    links: Entity<GpuiSourceFieldMenu<S, H>>,
    saving: bool,
    presented: Option<EntitySheet>,
    focus: FocusHandle,
    cancel: FocusHandle,
    save: FocusHandle,
}

impl<S: PersonPageCore, H: ImageCore> GpuiLibraryPersonEdit<S, H> {
    /// Open the editor of the person `head` reads over the window.
    pub(crate) fn present(
        services: LibraryPageServices<S, H>,
        person_id: String,
        head: Entity<PersonHeadReader>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let stack = services.stack.clone();
        let editor = cx.new(|cx| Self::new(services, person_id, head, window, cx));
        let focus = editor.read(cx).focus.clone();
        let presented =
            EntitySheet::open(&stack, &editor, focus, Self::face, Self::close, window, cx);
        editor.update(cx, |editor, _| editor.presented = Some(presented));
    }

    fn new(
        services: LibraryPageServices<S, H>,
        person_id: String,
        head: Entity<PersonHeadReader>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&head, window, |editor, _, window, cx| editor.follow_names(window, cx))
            .detach();
        cx.observe(services.pictures.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        let (theme, strings) =
            (services.pictures.theme().clone(), services.pictures.strings().clone());
        let other_names =
            cx.new(|cx| GpuiOtherNames::new(String::new(), theme, strings, window, cx));
        cx.subscribe(&other_names, |editor, _, change: &OtherNameChange, cx| {
            editor.change_name(change, cx)
        })
        .detach();
        let kept = cx.new(|cx| KeptPictures::new(&services.pictures, &person_id, window, cx));
        let pictures = {
            let (id, kept) = (person_id.clone(), kept.clone());
            let editor = cx.weak_entity();
            let browse: WindowAction = Rc::new(move |window, cx| {
                // A released editor has closed.
                editor.update_unless_released(cx, |editor, cx| editor.browse_pictures(window, cx));
            });
            let (pictures, stack, dialog) = (
                services.pictures.clone(),
                services.stack.clone(),
                services.picture_dialog.clone(),
            );
            cx.new(|cx| GpuiKeptPictures::new(pictures, id, kept, stack, dialog, browse, cx))
        };
        let mut field = |field| {
            let (pictures, stack) = (services.pictures.clone(), services.stack.clone());
            let (id, open) = (person_id.clone(), services.web_page_opener());
            let menu = cx.new(|cx| GpuiSourceFieldMenu::new(field, id, pictures, stack, open, cx));
            cx.subscribe(&menu, |editor, _, picked: &SourcePicked, cx| editor.pick(picked, cx))
                .detach();
            menu
        };
        let (name, bio, links) =
            (field(PersonField::Name), field(PersonField::Bio), field(PersonField::Links));
        let mut editor = Self {
            services,
            person_id,
            head,
            text: None,
            read: KeyedDetailReader::default(),
            draft: PersonEditDraft::default(),
            other_names,
            kept,
            pictures,
            name,
            bio,
            links,
            saving: false,
            presented: None,
            focus: cx.focus_handle(),
            cancel: cx.focus_handle(),
            save: cx.focus_handle(),
        };
        editor.show_language(None, window, cx);
        editor.follow_names(window, cx);
        editor
    }

    /// Open the sheet of the sources' pictures over the editor.
    fn browse_pictures(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(head) = self.head.read(cx).value() else {
            return self.services.person_disappeared(window.window_handle().window_id(), cx);
        };
        let person_name = head.name.clone();
        let presented = Rc::new(Cell::new(None));
        let close = {
            let (presented, stack) = (presented.clone(), self.services.stack.downgrade());
            move |window: &mut Window, cx: &mut App| {
                if let (Some(id), Some(stack)) = (presented.take(), stack.upgrade()) {
                    stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
                }
            }
        };
        let cancel: WindowAction = Rc::new(close.clone());
        let (pictures, kept, dialog, person_id) = (
            self.services.pictures.clone(),
            self.kept.clone(),
            self.services.picture_dialog.clone(),
            self.person_id.clone(),
        );
        let theme = pictures.theme().clone();
        let strings = pictures.strings().clone();
        let open_web_page = self.services.web_page_opener();
        let sections = cx.new(|cx| {
            GpuiPictureSections::new(
                pictures,
                kept,
                person_id,
                person_name,
                dialog,
                open_web_page,
                close,
                window,
                cx,
            )
        });
        let focus = sections.read(cx).first_focus();
        let face: SheetFace = Rc::new(move |covered, _, cx| {
            let name = text!(strings.read(cx), Localizable, "Pictures").into_owned();
            GpuiSheet {
                width: PICTURE_SECTIONS_WIDTH,
                layout: SheetLayout::Fixed {
                    height: PICTURE_SECTIONS_HEIGHT,
                    name: Some(name.into()),
                },
                content: sections.clone().into_any_element(),
                footer: None,
                theme: theme.read(cx).theme(),
                dimmed: covered,
            }
            .into_any_element()
        });
        let request =
            SheetRequest { face, focus, cancel: Some(cancel), scrim: true, independent: false };
        let id = self.services.stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx));
        presented.set(Some(id));
    }

    /// Show the person's name and other names as the head has them.
    fn follow_names(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let Some(head) = self.head.read(cx).value() else { return };
        let names = head.also_known_as.clone().unwrap_or_default();
        let changes = self.draft.name_changes();
        self.other_names.update(cx, |list, cx| list.follow(&names, changes, window, cx));
    }

    fn change_name(&mut self, change: &OtherNameChange, cx: &mut Context<Self>) {
        let was_savable = self.draft.is_savable();
        match change {
            OtherNameChange::Renamed { key, name } => self.draft.rename(key.clone(), name.clone()),
            OtherNameChange::Removed { key } => self.draft.remove(key.clone()),
            OtherNameChange::Added(names) => self.draft.added_names = names.clone(),
        }
        // *Save* is all the editor draws from the names.
        if self.draft.is_savable() != was_savable {
            cx.notify();
        }
    }

    /// Show the fields of the library language `language`, the library's first for none.
    fn show_language(
        &mut self,
        language: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let request = BridgePersonEditTextRequest { person_id: self.person_id.clone(), language };
        let people = self.services.pictures.people().clone();
        let failures = self.services.pictures.clone();
        let in_window = window.window_handle().window_id();
        let shown = self.read.show_with_context(
            request,
            |request| people.person_edit_text(request.clone()),
            self.services.pictures.unanswered(),
            cx,
            move |editor: &mut Self, request, answer, cx| match answer {
                Ok(text) => {
                    editor.text = text.map(|text| (request, text));
                    editor.follow_fields(cx);
                    Delivery::Changed
                }
                Err(error) => {
                    failures.show_error(in_window, &error, cx);
                    Delivery::Unchanged
                }
            },
            self.services.pictures.cancel_failed(),
        );
        if let Err(error) = shown {
            self.services.pictures.show_error(in_window, &error, cx);
        }
    }

    /// Give each field's menu the request of the text shown and the source of its value.
    fn follow_fields(&mut self, cx: &mut Context<Self>) {
        let Some((request, text)) = &self.text else { return };
        let name = self.draft.name_source(text);
        let bio = self.draft.bio_source(text);
        let links = self.draft.links_source(text);
        for (menu, checked) in [(&self.name, name), (&self.bio, bio), (&self.links, links)] {
            menu.update(cx, |menu, cx| menu.follow(request.clone(), checked, cx));
        }
    }

    /// Fill a field with the value the person picked from a source.
    fn pick(&mut self, picked: &SourcePicked, cx: &mut Context<Self>) {
        let Some((_, text)) = &self.text else { return };
        let (language, source) = (text.language.clone(), picked.source);
        match picked.value.clone() {
            SourceValue::Name(name) => {
                self.draft.name = Some(BridgeNameEdit { name, source: Some(source) });
            }
            SourceValue::Bio(text) => {
                self.draft.text(language).bio = Some(BridgeBioEdit { text, picked: Some(source) });
            }
            SourceValue::Links(urls) => {
                self.draft.text(language).links =
                    Some(BridgeLinksEdit { urls, source: Some(source) });
            }
        }
        self.follow_fields(cx);
        cx.notify();
    }

    /// Whether *Save* is on: the editor has the person and their text, which Save writes from,
    /// no save is running, and core takes what the person changed.
    fn can_save(&self, cx: &App) -> bool {
        self.head.read(cx).value().is_some()
            && self.text.is_some()
            && !self.saving
            && self.draft.is_savable()
    }

    /// Write what the person changed and close. A write that fails keeps the editor and what
    /// they changed, and shows why, also after the editor closed.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_save(cx) {
            return;
        }
        if self.draft.edit().is_none() {
            return self.close(window, cx);
        }
        self.saving = true;
        cx.notify();
        let write =
            self.services.pictures.people().clone().save(self.person_id.clone(), &self.draft);
        run_sheet_write(
            &self.services.pictures,
            "Save the person edit",
            write,
            Self::close,
            |editor: &mut Self, cx| {
                editor.saving = false;
                cx.notify();
            },
            window,
            cx,
        );
    }

    /// Open a linked record's catalog page. One that does not open says so in the window's
    /// alert.
    fn open_record(
        &mut self,
        record: &BridgeLinkedRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let opened =
            self.services.open_address("Open a person's linked record", &record.url, window, cx);
        let window = window.window_handle().window_id();
        let alert = self.services.link_failure_alert();
        // Detached: the task is the launch, which closing the editor must not stop.
        cx.spawn(async move |_, cx| {
            let Err(failure) = opened.await else { return };
            cx.update(|cx| alert(window, failure, cx));
        })
        .detach();
    }

    /// Open the sheet that links the person to a record of `catalog`.
    fn link_record(
        &mut self,
        catalog: BridgeLookupCatalog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(head) = self.head.read(cx).value() else {
            return self.services.person_disappeared(window.window_handle().window_id(), cx);
        };
        let person_name = head.name.clone();
        GpuiLibraryPersonLink::present(
            self.services.pictures.clone(),
            self.services.stack.clone(),
            self.person_id.clone(),
            person_name,
            catalog,
            self.services.web_page_opener(),
            window,
            cx,
        );
    }

    /// The catalogs' records the person is linked to.
    fn linked_records(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let head = self.head.read(cx).value()?;
        let (linked, unlinked) = (head.linked.clone(), head.unlinked.clone());
        let editor = cx.weak_entity();
        let open =
            Rc::new(move |record: &BridgeLinkedRecord, window: &mut Window, cx: &mut App| {
                // A released editor has no record to open.
                editor.update_unless_released(cx, |editor, cx| {
                    editor.open_record(record, window, cx)
                });
            });
        let editor = cx.weak_entity();
        let link = Rc::new(move |catalog, window: &mut Window, cx: &mut App| {
            // A released editor has no person to link.
            editor.update_unless_released(cx, |editor, cx| editor.link_record(catalog, window, cx));
        });
        let strings = self.services.pictures.strings().clone();
        Some(GpuiLinkedRecords { linked, unlinked, open, link, strings, theme }.into_any_element())
    }

    /// *Cancel*, Escape and a finished save, which leave a write that is running.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = self.presented.take() {
            presented.withdraw(window, cx);
        }
    }

    /// The name, the language control, the bio and the links, which the text read fills, and
    /// Discogs' data notice after them while one shows a value from Discogs.
    fn fields(
        &self,
        name: &str,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some((_, text)) = &self.text else { return Vec::new() };
        let strings = self.services.pictures.strings().read(cx);
        let edit = self.draft.text_edit(&text.language);
        let field = |field: PersonField, value: String, menu: &Entity<_>| {
            GpuiSourceField {
                id: match field {
                    PersonField::Name => "person-name".into(),
                    PersonField::Bio => "person-bio".into(),
                    PersonField::Links => "person-links".into(),
                },
                label: field.label(strings),
                value: value.into(),
                pop_up: menu.clone().into_any_element(),
                theme,
            }
            .into_any_element()
        };
        let name = self.draft.name.as_ref().map_or(name, |edit| &edit.name).to_owned();
        let bio = match edit.and_then(|edit| edit.bio.as_ref()) {
            Some(picked) => picked.text.clone(),
            None => text.bio.as_ref().map(|bio| bio.text.clone()).unwrap_or_default(),
        };
        let links = match edit.and_then(|edit| edit.links.as_ref()) {
            Some(picked) => {
                comma_line(picked.urls.iter().map(|url| Cow::Borrowed(url.as_str())), strings)
            }
            None => {
                let sites: Vec<_> = text.links.iter().map(|link| link.site.name(strings)).collect();
                comma_line(sites.iter().map(|site| Cow::Borrowed(site.as_ref())), strings)
            }
        };
        let name = field(PersonField::Name, name, &self.name);
        let bio = field(PersonField::Bio, bio, &self.bio);
        let links = field(PersonField::Links, links.unwrap_or_default(), &self.links);
        let notice = self.draft.discogs_page(text).map(|page| {
            GpuiDiscogsDataNotice {
                id: "person-edit-discogs-data-notice".into(),
                page: page.clone(),
                on_stage: false,
                theme,
                open: self.services.web_page_opener(),
            }
            .into_any_element()
        });
        let mut rows = vec![name];
        rows.extend(self.language_control(theme, window, cx));
        rows.extend([bio, links]);
        rows.extend(notice);
        rows
    }

    /// The control that lists the library's languages, each by its own name, while the library
    /// has several.
    fn language_control(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (_, text) = self.text.as_ref()?;
        let languages = text.languages.as_ref()?;
        let strings = self.services.pictures.strings().read(cx);
        let group = ChoiceGroup {
            id: "person-language".into(),
            label: text!(strings, Localizable, "Language").into_owned().into(),
            selected: Some(SharedString::from(text.language.clone())),
            enabled: true,
            direction: bae_gpui_bae_kit::text_direction::TextDirection::translated(strings),
            theme,
        };
        let segments = languages
            .iter()
            .map(|language| Segment {
                choice: Choice::new(language.tag.clone(), language.name.clone()),
                icon: None,
            })
            .collect();
        let editor = cx.weak_entity();
        let control = GpuiSegmentedControl { group, segments, fills_width: false }.element(
            move |tag, window, cx| {
                let language = Some(tag.to_string());
                // A released editor has no fields to switch.
                editor.update_unless_released(cx, |editor, cx| {
                    editor.show_language(language, window, cx)
                });
            },
            window,
            cx,
        );
        Some(
            GpuiEditSection { opening: EditSectionOpening::Language(control), theme }
                .into_any_element(),
        )
    }

    fn strings<'a>(&self, cx: &'a App) -> &'a Strings {
        self.services.pictures.strings().read(cx)
    }

    fn footer(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.services.pictures.strings().read(cx);
        let editor = cx.weak_entity();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "person-edit-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released editor has closed.
                        editor.update_unless_released(cx, |editor, cx| editor.close(window, cx));
                    },
                    cx,
                );
        let editor = cx.weak_entity();
        let save = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new(
                    "person-edit-save",
                    text!(strings, Localizable, "Save").into_owned(),
                    &self.save,
                )
                .enabled(self.can_save(cx)),
                theme,
                ButtonAction::Default,
                move |window, cx| {
                    // A released editor has closed.
                    editor.update_unless_released(cx, |editor, cx| editor.save(window, cx));
                },
                cx,
            );
        GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, save] }.into_any_element()
    }

    fn face(&self, editor: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.services.pictures.strings().read(cx);
        let name = text!(strings, Localizable, "Edit").into_owned();
        GpuiSheet {
            width: WIDTH,
            layout: SheetLayout::Fixed { height: HEIGHT, name: Some(name.into()) },
            content: div().flex_1().min_h_0().child(editor.clone()).into_any_element(),
            footer: None,
            theme: self.services.pictures.theme().read(cx).theme(),
            dimmed: covered,
        }
        .into_any_element()
    }
}

fn section(title: String, theme: GpuiTheme) -> AnyElement {
    GpuiEditSection { opening: EditSectionOpening::Title(title.into()), theme }.into_any_element()
}

impl<S: PersonPageCore, H: ImageCore> Render for GpuiLibraryPersonEdit<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().read(cx);
        let title = text!(strings, Localizable, "Edit").into_owned();
        let name = self.head.read(cx).value().map(|head| head.name.clone());
        let header = GpuiModalHeader {
            title: title.into(),
            subtitle: name.clone().map(Into::into),
            large: false,
            actions: Vec::new(),
            theme,
        };
        let mut rows = Vec::new();
        if let Some(name) = name {
            let title = text!(self.strings(cx), Localizable, "Pictures").into_owned();
            rows.push(section(title, theme));
            rows.push(self.pictures.clone().into_any_element());
            rows.extend(self.fields(&name, theme, window, cx));
            let title = text!(self.strings(cx), Localizable, "Other names").into_owned();
            rows.push(section(title, theme));
            rows.push(self.other_names.clone().into_any_element());
            let title = text!(self.strings(cx), Localizable, "Linked to").into_owned();
            rows.push(section(title, theme));
            rows.extend(self.linked_records(theme, cx));
        }
        rows.push(self.footer(theme, cx));
        div().size_full().flex().flex_col().track_focus(&self.focus).child(header).child(
            div()
                .id("person-edit-form")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(GpuiEditForm { rows, theme }),
        )
    }
}
