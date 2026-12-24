use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{comma_line, LocalizedFailure, Title},
    diagnostics,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeKeptName, BridgeMergeCandidate, BridgeMergePreview, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, KeyedRead, ListAnchor, LiveSearchResults, PersonEditorReads, PersonWrites,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::{kept_focus, ConfirmControl},
    ButtonAction, ButtonKind, EntitySheet, FailureNotice, GpuiButton, NoticeLook, Presentations,
    VisiblePositions, WindowAction,
};
use bae_gpui_components::{GpuiRadio, GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use bae_gpui_picture_gallery::PictureServices;
use gpui::{
    div, px, uniform_list, AnyElement, App, AppContext, Context, ElementId, Entity, FocusHandle,
    Focusable, InteractiveElement, IntoElement, ParentElement, Pixels, ScrollStrategy,
    SharedString, Styled, UniformListScrollHandle, Window, WindowId,
};

use crate::{browse_list::keep_row, MergePreview, PersonHeadReader};

const FINDER_WIDTH: Pixels = px(420.);
const QUESTION_WIDTH: Pixels = px(480.);
/// The height past which the list of the people found scrolls.
const RESULTS_HEIGHT: Pixels = px(220.);

/// The sheet **Merge…** opens: a field that finds the other person among everyone bae knows,
/// then, once one is picked, both people and the page they become, and which of the two names
/// the page keeps.
pub struct GpuiLibraryPersonMerge<S: PersonEditorReads + PersonWrites, H: ImageCore> {
    pictures: PictureServices<S, H>,
    stack: Entity<Presentations>,
    /// The person whose page this is.
    person_id: String,
    /// The page's read of their head.
    head: Entity<PersonHeadReader>,
    name: Entity<TextEditor>,
    /// The people the field's text finds.
    search: Entity<LiveSearchResults<BridgeMergeCandidate>>,
    scroll: UniformListScrollHandle,
    /// Why the search last failed, which the log has heard.
    search_failure: Option<BridgeError>,
    picked: Option<String>,
    /// The live preview of the merge with the person the finder went on with, by their id.
    preview: KeyedRead<String, Option<BridgeMergePreview>>,
    /// The preview answered, and the question took the finder's place.
    asking: bool,
    /// The page keeps the other person's name.
    keeps_other: bool,
    merging: bool,
    cancel_focus: FocusHandle,
    go_on_focus: FocusHandle,
    merge_focus: FocusHandle,
    this_name_focus: FocusHandle,
    other_name_focus: FocusHandle,
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
    presented: Option<EntitySheet>,
}

impl<S: PersonEditorReads + PersonWrites, H: ImageCore> GpuiLibraryPersonMerge<S, H> {
    /// Open over `stack`'s window the sheet that merges the person `head` reads, whose id is
    /// `person_id`, with another.
    pub fn open(
        person_id: String,
        head: Entity<PersonHeadReader>,
        pictures: PictureServices<S, H>,
        stack: Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let label: SharedString = Self::name_label(pictures.strings().read(cx));
        let options = EditorOptions {
            id: "person-merge-name".into(),
            label: label.clone(),
            placeholder: label,
            input: InputKind::Text,
        };
        let name = BoxedField::editor(options, String::new(), pictures.theme().clone(), window, cx);
        // Enter in the field answers as Merge… does.
        name.update(cx, |name, _| name.set_submit_handler());
        let focus = name.focus_handle(cx);
        let sheet =
            cx.new(|cx| Self::new(person_id, head, pictures, stack.clone(), name, window, cx));
        let presented =
            EntitySheet::open(&stack, &sheet, focus, Self::face, Self::close, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    fn new(
        person_id: String,
        head: Entity<PersonHeadReader>,
        pictures: PictureServices<S, H>,
        stack: Entity<Presentations>,
        name: Entity<TextEditor>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let reads = pictures.people().clone();
        let reporter = pictures.reporter().clone();
        let found_for = person_id.clone();
        let count = pictures.unanswered().clone();
        let cancel_failed = pictures.cancel_failed();
        let search = cx.new(|cx| {
            let mut search = LiveSearchResults::new(
                move |text| reads.clone().merge_finder(found_for.clone(), text, reporter.clone()),
                |candidate: &BridgeMergeCandidate| candidate.found.artist.person_id.clone(),
                count,
                cancel_failed,
            )
            // The rows the list covers at its tallest.
            .opening_at(0..GpuiLibraryRow::covering(RESULTS_HEIGHT));
            search.show(String::new(), cx);
            search
        });
        cx.observe(&search, |sheet, _, cx| sheet.follow_search(cx)).detach();
        cx.subscribe_in(&name, window, |sheet, _, event: &EditorEvent, window, cx| match event {
            EditorEvent::Edited { .. } => sheet.edited(cx),
            EditorEvent::Submitted => sheet.go_on(window, cx),
            EditorEvent::Escaped | EditorEvent::Blurred => {}
        })
        .detach();
        let preview = KeyedRead::<String, Option<BridgeMergePreview>>::new(cx);
        cx.observe_in(&head, window, |sheet, head, window, cx| {
            if head.read(cx).value().is_none() {
                // The library no longer holds the page's person, so there is nothing to merge.
                sheet.close(window, cx);
            }
        })
        .detach();
        cx.observe_in(preview.shown(), window, |sheet, _, window, cx| {
            sheet.preview_answered(window, cx)
        })
        .detach();
        cx.observe(pictures.strings(), |sheet, strings, cx| {
            let label = Self::name_label(strings.read(cx));
            sheet.name.update(cx, |name, cx| name.set_words(label.clone(), label, cx));
            cx.notify();
        })
        .detach();
        cx.observe(pictures.theme(), |_, _, cx| cx.notify()).detach();
        Self {
            pictures,
            stack,
            person_id,
            head,
            name,
            search,
            scroll: UniformListScrollHandle::new(),
            search_failure: None,
            picked: None,
            preview,
            asking: false,
            keeps_other: false,
            merging: false,
            cancel_focus: cx.focus_handle(),
            go_on_focus: cx.focus_handle(),
            merge_focus: cx.focus_handle(),
            this_name_focus: cx.focus_handle(),
            other_name_focus: cx.focus_handle(),
            retry_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
            presented: None,
        }
    }

    fn name_label(strings: &Strings) -> SharedString {
        text!(strings, Localizable, "Name").into_owned().into()
    }

    /// Cancel, Escape and a merge that is done.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = self.presented.take() {
            presented.withdraw(window, cx);
        }
    }

    /// Keep the top person in place as people come and go above them, log a search that failed,
    /// and draw what the search found.
    fn follow_search(&mut self, cx: &mut Context<Self>) {
        let search = self.search.read(cx);
        if let Some((position, offset)) = search.anchor_position(cx) {
            keep_row(&self.scroll, position, offset);
        }
        let failure = search.error(cx);
        if failure != self.search_failure.as_ref() {
            if let Some(error) = failure {
                diagnostics::error_failed_call("Find the people to merge with", error);
            }
            self.search_failure = failure.cloned();
        }
        cx.notify();
    }

    /// The field's text changed: the person picked from what the old text found is dropped, and
    /// the search follows the new one.
    fn edited(&mut self, cx: &mut Context<Self>) {
        self.picked = None;
        drop(self.preview.stop());
        self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        let text = self.name.read(cx).text().to_owned();
        self.search.update(cx, |search, cx| search.search(text, cx));
        cx.notify();
    }

    fn pick(&mut self, person_id: String, cx: &mut Context<Self>) {
        if self.picked.as_ref() != Some(&person_id) {
            self.picked = Some(person_id);
            drop(self.preview.stop());
            cx.notify();
        }
    }

    /// *Merge…*: read the preview of the merge with the person picked, which the question takes
    /// the finder's place to show.
    fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(other) = self.picked.clone() else { return };
        let reads = self.pictures.people().clone();
        let person_id = self.person_id.clone();
        let window = window.window_handle().window_id();
        let opened = self.preview.show(
            other,
            |other| reads.merge_preview(person_id, other.clone()),
            self.pictures.unanswered(),
            cx,
            |sheet| &mut sheet.preview,
            move |sheet, error, cx| sheet.preview_failed(window, &error, cx),
            self.pictures.cancel_failed(),
        );
        if let Err(error) = opened {
            self.preview_failed(window, &error, cx);
        }
    }

    fn preview_failed(&mut self, window: WindowId, error: &BridgeError, cx: &mut Context<Self>) {
        // A read that has not answered ends, so that Merge… reads again.
        if !self.asking {
            drop(self.preview.stop());
        }
        diagnostics::error_failed_call("Read the merge preview", error);
        self.pictures.show_error(window, error, cx);
    }

    fn preview_answered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.preview.shown().read(cx) else { return };
        if shown.value.is_none() {
            // The library no longer holds one of the two people, so there is nothing to merge.
            return self.close(window, cx);
        }
        if !self.asking {
            self.asking = true;
            window.focus(&self.merge_focus, cx);
        }
        cx.notify();
    }

    fn keep(&mut self, other: bool, cx: &mut Context<Self>) {
        if self.keeps_other != other {
            self.keeps_other = other;
            cx.notify();
        }
    }

    fn merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.merging {
            return;
        }
        let shown = self.preview.shown().read(cx);
        let other = shown.as_ref().expect("the question shows a preview").key.clone();
        let kept = if self.keeps_other { BridgeKeptName::Other } else { BridgeKeptName::This };
        self.merging = true;
        let write =
            self.pictures.people().clone().merge_people(self.person_id.clone(), other, kept);
        let mut sent = self.pictures.unanswered().command();
        let pictures = self.pictures.clone();
        let window = window.window_handle();
        // Detached: core runs a write it has taken to its end, so dropping this task with the
        // sheet would stop no merge and would lose the merge's failure.
        cx.spawn(async move |sheet, cx| {
            match sent.run(write).await {
                // A sheet or a window that has closed has nothing left to close.
                Ok(()) => drop(window.update(cx, |_, window, cx| {
                    sheet.update(cx, |sheet, cx| sheet.close(window, cx))
                })),
                Err(error) => {
                    diagnostics::error_failed_call("Merge two people", &error);
                    // The sheet keeps the choice; one the person closed hears nothing.
                    drop(sheet.update(cx, |sheet, cx| {
                        sheet.merging = false;
                        cx.notify();
                    }));
                    cx.update(|cx| pictures.show_error(window.window_id(), &error, cx));
                }
            }
            drop(sent);
        })
        .detach();
        cx.notify();
    }

    fn face(
        &self,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        match self.preview.shown().read(cx).as_ref().and_then(|shown| shown.value.as_ref()) {
            Some(preview) => self.question(preview, sheet, cancel, covered, cx),
            None => self.finder(sheet, cancel, covered, cx),
        }
    }

    fn finder(
        &self,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let strings = self.pictures.strings().read(cx);
        let head = self.head.read(cx).value();
        let name = &head.expect("the sheet closes when the library loses its person").name;
        let title = text!(strings, Localizable, "Merge %@ with", name).into_owned();
        let label = text!(strings, Localizable, "Merge…").into_owned();
        let parts = std::iter::once(self.name.clone().into_any_element());
        self.sheet(
            sheet,
            FINDER_WIDTH,
            SheetHeading { title: title.into(), message: None },
            parts.chain(self.results(sheet, cx)),
            Control::new("person-merge-go-on", label, &self.go_on_focus)
                .enabled(self.picked.is_some()),
            Self::go_on,
            cancel,
            covered,
            cx,
        )
    }

    /// The people the field's text finds, as tall as they are until the list scrolls, or why
    /// reading them failed. Nothing shows before the first answer.
    fn results(&self, sheet: &Entity<Self>, cx: &App) -> Option<AnyElement> {
        let search = self.search.read(cx);
        if let Some(error) = search.error(cx) {
            return self.find_failure(error, cx);
        }
        let count = search.position_count(cx)?;
        let list = self.search.downgrade();
        let reporter = VisiblePositions::new(count, move |data, cx| {
            // A released search has no list to read.
            drop(list.update(cx, |search, cx| {
                let position = data.top_position;
                let anchor = search.row(position, cx).map(|candidate| ListAnchor {
                    id: candidate.found.artist.person_id.clone(),
                    position,
                    offset: data.top_offset,
                });
                search.set_visible(data.positions, anchor, cx);
            }));
        });
        let sheet = sheet.clone();
        let rows = uniform_list("person-merge-results", count, move |positions, window, cx| {
            positions
                .map(|position| {
                    div()
                        .relative()
                        .w_full()
                        .child(Self::result_row(position, &sheet, window, cx))
                        .child(reporter.marker(position..position + 1))
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .w_full()
        .h((GpuiLibraryRow::height() * count as f32).min(RESULTS_HEIGHT));
        Some(rows.into_any_element())
    }

    fn find_failure(&self, error: &BridgeError, cx: &App) -> Option<AnyElement> {
        let shown = error.display_error(self.pictures.strings().read(cx))?;
        let search = self.search.clone();
        let name = self.name.clone();
        let retry: WindowAction = Rc::new(move |_, cx| {
            let text = name.read(cx).text().to_owned();
            search.update(cx, |search, cx| search.show(text, cx));
        });
        let notice = FailureNotice {
            id: "person-merge-find-failed",
            title: None,
            error: &shown,
            look: NoticeLook::Quiet(Default::default()),
            retry: Some((retry, &self.retry_focus)),
            details_focus: self.details_focus.clone(),
        };
        let theme = self.theme(cx);
        Some(notice.element(self.stack.downgrade(), self.pictures.strings(), theme, cx))
    }

    /// One person the finder found, or the loading row before their row arrives.
    fn result_row(
        position: usize,
        sheet: &Entity<Self>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let this = sheet.read(cx);
        let candidate = this.search.read(cx).row(position, cx).cloned();
        let picked = this.picked.clone();
        let images = this.pictures.images().clone();
        let strings = this.pictures.strings().clone();
        let theme = this.theme(cx);
        let (id, face) = match candidate {
            None => {
                let id = ElementId::from(("person-merge-loading", position));
                (id, LibraryRowFace::Loading)
            }
            Some(BridgeMergeCandidate { found, sections }) => {
                let person_id = found.artist.person_id;
                let id = ElementId::from(SharedString::from(format!("person-merge-{person_id}")));
                let focus = kept_focus(id.clone(), window, cx);
                let words = strings.read(cx);
                let subtitle =
                    comma_line(sections.iter().map(|section| section.title(words)), words);
                let selected = picked.as_ref() == Some(&person_id);
                let sheet = sheet.downgrade();
                let perform: WindowAction = Rc::new(move |_, cx| {
                    // A released sheet has closed.
                    drop(sheet.update(cx, |sheet, cx| sheet.pick(person_id.clone(), cx)));
                });
                let shown = LibraryRowShown {
                    picture: LibraryRowPicture::Cover(found.image),
                    title: found.artist.name.into(),
                    subtitle: subtitle.map(Into::into),
                    chip: None,
                    action: LibraryRowAction::Opens(LibraryRowPress { perform, focus }),
                    selected,
                    dropping: false,
                };
                (id, LibraryRowFace::Shown(shown))
            }
        };
        let row = GpuiLibraryRow { id, face, place: LibraryRowPlace::List };
        strings.update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, &images, theme, strings, window, cx)
        })
    }

    fn question(
        &self,
        preview: &BridgeMergePreview,
        sheet: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme(cx);
        let strings = self.pictures.strings().read(cx);
        let name = &preview.first.head.name;
        let other_name = &preview.second.head.name;
        let heading = SheetHeading {
            title: text!(strings, Localizable, "Merge %@ and %@?", name, other_name)
                .into_owned()
                .into(),
            message: Some(
                text!(strings, Localizable, "Which name does the page keep?").into_owned().into(),
            ),
        };
        let label = text!(strings, Localizable, "Merge").into_owned();
        let kept_name = if self.keeps_other { other_name } else { name };
        let direction = TextDirection::translated(strings);
        let choice = |id: &'static str, name: &str, focus: &FocusHandle, other: bool| {
            let sheet = sheet.downgrade();
            GpuiRadio::element(
                Control::new(id, name.to_owned(), focus),
                None,
                self.keeps_other == other,
                direction,
                theme,
                move |_, cx| {
                    // A released sheet has closed.
                    drop(sheet.update(cx, |sheet, cx| sheet.keep(other, cx)));
                },
                cx,
            )
        };
        let preview = MergePreview::new(
            preview.clone(),
            kept_name.clone().into(),
            self.pictures.images().clone(),
            self.pictures.strings().clone(),
            theme,
        );
        let parts = [
            preview.into_any_element(),
            choice("person-merge-keep-this", name, &self.this_name_focus, false).into_any_element(),
            choice("person-merge-keep-other", other_name, &self.other_name_focus, true)
                .into_any_element(),
        ];
        self.sheet(
            sheet,
            QUESTION_WIDTH,
            heading,
            parts,
            Control::new("person-merge-commit", label, &self.merge_focus).enabled(!self.merging),
            Self::merge,
            cancel,
            covered,
            cx,
        )
    }

    /// Either step's sheet: `parts` in a column, over Cancel and the primary button `confirm`,
    /// which does `perform`, as Enter does.
    fn sheet(
        &self,
        sheet: &Entity<Self>,
        width: Pixels,
        heading: SheetHeading,
        parts: impl IntoIterator<Item = AnyElement>,
        confirm: Control,
        perform: fn(&mut Self, &mut Window, &mut Context<Self>),
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme = self.theme(cx);
        let sheet = sheet.downgrade();
        let perform: WindowAction = Rc::new(move |window, cx| {
            // A released sheet has closed.
            drop(sheet.update(cx, |sheet, cx| perform(sheet, window, cx)));
        });
        let enter = perform.clone();
        let primary = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            confirm,
            theme,
            ButtonAction::Default,
            move |window, cx| perform(window, cx),
            cx,
        );
        let content = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .on_action(move |_: &ConfirmControl, window, cx| enter(window, cx))
            .children(parts);
        let label = text!(self.pictures.strings().read(cx), Localizable, "Cancel").into_owned();
        let cancel = cancel.clone();
        let cancel = GpuiButton::default().element(
            Control::new("person-merge-cancel", label, &self.cancel_focus),
            theme,
            ButtonAction::Press,
            move |window, cx| cancel(window, cx),
            cx,
        );
        GpuiSheet {
            width,
            layout: SheetLayout::Content(Some(heading)),
            content: content.into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: vec![cancel.into_any_element(), primary.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    fn theme(&self, cx: &App) -> GpuiTheme {
        self.pictures.theme().read(cx).theme()
    }
}
