//! The artist field's dropdown: a pick list of people.

use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_credit_line,
    bridge_words::{BridgeText, CatalogSaysLine, SourceNames},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeRadius, ThemeSize, ThemeSpace},
    BridgeArtistCredit, BridgeArtistField, BridgeArtistSearchResult, BridgeCatalogPeopleState,
    BridgeCatalogPerson, BridgeCatalogSays, BridgeCreditPlace, BridgeCredited, BridgeCreditsEdit,
    BridgeError, BridgeExistingPerson, BridgePersonAssignment, BridgePersonStanding,
    BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{
    ArtistSearchResults, AsyncSubscriptionReader, BridgeListQueries, ImageCore, ImageStore,
    PersonSources,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus::kept_focus, keep_anchor, resize_run, search_failure, splice_changed, top_anchor,
    view_work_counter::ViewWorkCounter, Presentations, WindowAction,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiDiscogsDataNotice, GpuiPickList, GpuiProgressContainer,
    GpuiSearchSection, OpenWebPage, PickListContent,
};
use bae_gpui_form_fields::TextEditor;
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use bae_gpui_picture_gallery::{PictureServices, RemotePicture};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, Focusable, IntoElement,
    ParentElement, Render, SharedString, StyleRefinement, Styled, Subscription, Task, WeakEntity,
    Window,
};

/// How long typing pauses before the catalogs are asked: each ask is a request to a service that
/// limits how often bae may ask.
const CATALOG_PAUSE: Duration = Duration::from_millis(500);

/// What runs the person's edit of a credit field's credits.
pub type CreditsEditAction = Rc<dyn Fn(BridgeCreditsEdit, &mut Window, &mut App)>;

/// What a people picker reads with.
pub struct PeoplePickerServices<S, H> {
    /// The people the catalogs find, their pictures and the library's.
    pictures: PictureServices<S, H>,
    /// Loads the pictures of the library's people.
    images: ImageStore<H>,
    /// Counts the reads that have not answered.
    unanswered: UnansweredCount,
    /// Opens the live list of the library's people that a text finds.
    artist_search: ArtistSearchOpener,
    /// Opens the page of the catalogs' Discogs data notice.
    open_web_page: OpenWebPage,
}

/// Opens the live list of the library's people that a text finds.
pub type ArtistSearchOpener = Rc<dyn Fn(String) -> BridgeListQueries<BridgeArtistSearchResult>>;

impl<S, H> PeoplePickerServices<S, H> {
    /// `images` loads the library people's pictures, `unanswered` counts the reads that have not
    /// answered, `artist_search` opens the list of the people that a text finds, and
    /// `open_web_page` opens the page of a Discogs data notice.
    pub fn new(
        pictures: PictureServices<S, H>,
        images: ImageStore<H>,
        unanswered: UnansweredCount,
        artist_search: ArtistSearchOpener,
        open_web_page: OpenWebPage,
    ) -> Self {
        Self { pictures, images, unanswered, artist_search, open_web_page }
    }

    pub(crate) fn theme(&self) -> &Entity<GpuiWindowTheme> {
        self.pictures.theme()
    }

    pub(crate) fn strings(&self) -> &Entity<Strings> {
        self.pictures.strings()
    }
}

impl<S, H> Clone for PeoplePickerServices<S, H> {
    fn clone(&self) -> Self {
        Self {
            pictures: self.pictures.clone(),
            images: self.images.clone(),
            unanswered: self.unanswered.clone(),
            artist_search: self.artist_search.clone(),
            open_web_page: self.open_web_page.clone(),
        }
    }
}

/// The dropdown of an artist field: its credits, each of which the person can remove, the library
/// people who go by a new credit's name, and a search of the library's people and the catalogs'.
/// A person found, a suggested one or the typed name is credited, and the dropdown closes.
pub struct GpuiPeoplePicker<S, H> {
    services: PeoplePickerServices<S, H>,
    /// Where a failed search's Details opens.
    stack: Entity<Presentations>,
    list: GpuiPickList,
    field: Option<BridgeArtistField>,
    search: Entity<ArtistSearchResults>,
    /// The text the searches last followed.
    followed: String,
    catalogs: AsyncSubscriptionReader<BridgeCatalogPeopleState>,
    catalog_pause: Task<()>,
    /// The line that says MusicBrainz is busy, in the catalogs' people's place while it keeps
    /// their search waiting.
    busy: Entity<GpuiProgressContainer>,
    /// The found rows that `list.found` has: the library's part, then the catalogs'.
    library_rows: LibraryPart,
    catalog_rows: Vec<CatalogRow>,
    on_edit: CreditsEditAction,
    on_close: WindowAction,
    _observe: [Subscription; 4],
}

/// The library's part of the found rows: how many it has, and whether the first says why its
/// read failed.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct LibraryPart {
    rows: usize,
    failed: bool,
}

/// A row of the catalogs' part of the found rows.
#[derive(PartialEq, Eq)]
enum CatalogRow {
    Loading,
    /// The line that says MusicBrainz is busy, in the loading row's place.
    Busy,
    Failure,
    Person {
        record_id: String,
    },
    /// Discogs' data notice, after the people while Discogs found one of them.
    DiscogsDataNotice,
}

impl<S: PersonSources, H: ImageCore> GpuiPeoplePicker<S, H> {
    /// The dropdown open on `field`. `on_edit` changes the field's credits, `on_close` closes
    /// the dropdown, and `stack` holds the window's alerts.
    pub fn new(
        field: Option<BridgeArtistField>,
        services: PeoplePickerServices<S, H>,
        stack: Entity<Presentations>,
        on_edit: CreditsEditAction,
        on_close: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pictures = &services.pictures;
        let strings = pictures.strings().read(cx);
        let placeholder =
            text!(strings, Localizable, "Find a person, or type a new name").into_owned();
        let label = text!(strings, Localizable, "Person").into_owned();
        let picker = cx.weak_entity();
        let list = GpuiPickList::new(
            placeholder.into(),
            label.into(),
            move |window, cx| Self::add_typed(&picker, window, cx),
            pictures.strings().clone(),
            pictures.theme().clone(),
            window,
            cx,
        );
        let open = services.artist_search.clone();
        let count = services.unanswered.clone();
        let cancel_failed = pictures.cancel_failed();
        let search = cx.new(|_| {
            ArtistSearchResults::new(move |text| open(text), count, cancel_failed)
                // The rows the dropdown lists at its tallest.
                .opening_at(0..GpuiLibraryRow::covering(GpuiPickList::FOUND_HEIGHT))
        });
        let observe = [
            cx.observe(&search, |picker, _, cx| picker.follow_search(cx)),
            cx.observe(&list.query, |picker, _, cx| picker.follow_text(cx)),
            cx.observe(pictures.theme(), |_, _, cx| cx.notify()),
            cx.observe(pictures.strings(), |_, _, cx| cx.notify()),
        ];
        let busy = GpuiProgressContainer::musicbrainz_busy(
            services.pictures.strings().clone(),
            services.pictures.theme().clone(),
            cx,
        );
        Self {
            busy,
            services,
            stack,
            list,
            field,
            search,
            followed: String::new(),
            catalogs: AsyncSubscriptionReader::default(),
            catalog_pause: Task::ready(()),
            library_rows: LibraryPart::default(),
            catalog_rows: Vec::new(),
            on_edit,
            on_close,
            _observe: observe,
        }
    }

    /// The search field, which takes the dropdown's keys.
    pub fn search_field(&self) -> &Entity<TextEditor> {
        &self.list.query
    }

    /// Takes the field as a read found it after a change.
    pub fn set_field(&mut self, field: Option<BridgeArtistField>, cx: &mut Context<Self>) {
        if self.field != field {
            self.field = field;
            cx.notify();
        }
    }

    /// Search for what the field reads now. The library search waits for its own pause, and the
    /// catalogs are asked once typing pauses for longer. An earlier name's catalog answer ends at
    /// once, so a loading row stands in its place through the pause.
    fn follow_text(&mut self, cx: &mut Context<Self>) {
        let text = self.list.query.read(cx).text().to_owned();
        if text == self.followed {
            return;
        }
        let name = text.trim().to_owned();
        let new_name = name != self.followed.trim();
        self.followed.clone_from(&text);
        self.search.update(cx, |search, cx| search.search(text, cx));
        // A new search shows from its first row.
        self.list.found.reset(self.library_rows.rows + self.catalog_rows.len());
        if new_name {
            drop(self.catalogs.close());
            self.catalog_pause = if name.is_empty() {
                Task::ready(())
            } else {
                let pause = cx.background_executor().timer(CATALOG_PAUSE);
                cx.spawn(async move |picker, cx| {
                    pause.await;
                    // A closed dropdown asks nothing.
                    picker.update_unless_released(cx, |picker, cx| picker.ask_catalogs(name, cx));
                })
            };
        }
        cx.notify();
    }

    fn ask_catalogs(&mut self, name: String, cx: &mut Context<Self>) {
        let pictures = &self.services.pictures;
        let people = pictures.people().clone();
        self.catalogs.open(
            people.catalog_people(name),
            &self.services.unanswered,
            cx,
            |picker| &mut picker.catalogs,
            // The found rows draw the failure that the reader keeps, until the next search.
            |_, error, _| tracing::warn!("The catalogs' search for people failed: {error}"),
            pictures.cancel_failed(),
        );
    }

    fn typed_name(&self, cx: &App) -> Option<String> {
        let name = self.list.query.read(cx).text().trim();
        (!name.is_empty()).then(|| name.to_owned())
    }

    /// Credit the typed name as a new person, and close. There is nothing to add before a name
    /// is typed.
    fn add_typed(picker: &WeakEntity<Self>, window: &mut Window, cx: &mut App) {
        let picker = picker.upgrade().expect("the pick list belongs to an open picker");
        let picker = picker.read(cx);
        let Some(name) = picker.typed_name(cx) else { return };
        let (on_edit, on_close) = (picker.on_edit.clone(), picker.on_close.clone());
        let credit = BridgeArtistCredit {
            name,
            sort_name: None,
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
            credited_as: None,
        };
        let artist = BridgePersonAssignment::Credit { credit };
        let credit = BridgeCredited { artist, join: None };
        on_edit(BridgeCreditsEdit::Add { credit }, window, cx);
        on_close(window, cx);
    }

    /// A press that makes `edit` and closes the dropdown.
    fn picks(&self, edit: BridgeCreditsEdit) -> WindowAction {
        let (on_edit, on_close) = (self.on_edit.clone(), self.on_close.clone());
        Rc::new(move |window, cx| {
            on_edit(edit.clone(), window, cx);
            on_close(window, cx);
        })
    }

    fn row(
        &self,
        id: SharedString,
        face: LibraryRowFace,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let row = GpuiLibraryRow { id: id.into(), face, place: LibraryRowPlace::List };
        let theme = self.theme(cx);
        let images = self.services.images.clone();
        self.services.pictures.strings().clone().update(cx, |strings, cx| {
            row.load(BridgePictureTurn::Visible, &images, theme, strings, window, cx)
        })
    }

    fn theme(&self, cx: &App) -> GpuiTheme {
        self.services.pictures.theme().read(cx).theme()
    }

    fn strings<'a>(&self, cx: &'a App) -> &'a Strings {
        self.services.pictures.strings().read(cx)
    }

    /// A person's row, which `press` ends: with ✕ for a credit, else with ›.
    fn person_row(
        &self,
        id: SharedString,
        picture: LibraryRowPicture,
        title: SharedString,
        subtitle: Option<SharedString>,
        chip: Option<SharedString>,
        press: (fn(LibraryRowPress) -> LibraryRowAction, WindowAction),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let focus = kept_focus(id.clone(), window, cx);
        let (action, perform) = press;
        let face = LibraryRowFace::Shown(LibraryRowShown {
            picture,
            title,
            subtitle,
            chip,
            action: action(LibraryRowPress { perform, focus }),
            selected: false,
            dropping: false,
            not_in_library: false,
        });
        self.row(id, face, window, cx)
    }

    fn credit_rows(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let credits = self.field.iter().flat_map(|field| &field.credits).enumerate();
        credits
            .map(|(index, credit)| {
                let (image, chip) = match &credit.standing {
                    BridgePersonStanding::Library { image } => (image.clone(), None),
                    BridgePersonStanding::New { .. } => {
                        let chip = text!(self.strings(cx), Localizable, "New").into_owned();
                        (None, Some(SharedString::from(chip)))
                    }
                };
                let remove = self.on_edit.clone();
                let edit = BridgeCreditsEdit::Remove { credit: place(index, &credit.credited) };
                let search = self.list.query.read(cx).focus_handle(cx);
                self.person_row(
                    format!("people-credit-{index}").into(),
                    LibraryRowPicture::Cover(image),
                    bridge_credit_line(vec![credit.credited.clone()]).text(self.strings(cx)).into(),
                    None,
                    chip,
                    (
                        LibraryRowAction::Removes,
                        Rc::new(move |window: &mut Window, cx: &mut App| {
                            // The row goes with its ✕, so the keys go back to the search field.
                            window.focus(&search, cx);
                            remove(edit.clone(), window, cx)
                        }),
                    ),
                    window,
                    cx,
                )
            })
            .collect()
    }

    /// Under *Suggested*, the library people who go by each new credit's name.
    fn suggested_rows(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        for (index, credit) in self.field.iter().flat_map(|field| &field.credits).enumerate() {
            let BridgePersonStanding::New { suggested: Some(people) } = &credit.standing else {
                continue;
            };
            let heading = text!(self.strings(cx), Localizable, "Suggested").into_owned();
            let heading = GpuiSearchSection(heading.into()).element(self.theme(cx), cx);
            rows.push(heading.into_any_element());
            for person in people {
                let edit = BridgeCreditsEdit::Replace {
                    credit: place(index, &credit.credited),
                    artist: person.artist.clone(),
                };
                rows.push(self.person_row(
                    format!("people-suggested-{index}-{}", person.artist.person_id).into(),
                    LibraryRowPicture::Cover(person.image.clone()),
                    person.artist.name.clone().into(),
                    None,
                    None,
                    (LibraryRowAction::Picks, self.picks(edit)),
                    window,
                    cx,
                ));
            }
        }
        rows
    }

    /// Keep the top person in place as people come and go above them, and draw what the search
    /// found.
    fn follow_search(&mut self, cx: &mut Context<Self>) {
        // The last report names the top person only while a library row is on top. The splices
        // alone keep a catalog row's place.
        let library_on_top = self.list.found.logical_scroll_top().item_ix < self.library_rows.rows;
        self.lay_out_found(cx);
        let anchor = self.search.read(cx).anchor_position(cx).filter(|_| library_on_top);
        if let Some(anchor) = anchor {
            keep_anchor(&self.list.found, usize::from(self.library_rows.failed), anchor);
        }
        cx.notify();
    }

    /// Bring `list.found` up to the rows the two searches have now.
    fn lay_out_found(&mut self, cx: &App) {
        let search = self.search.read(cx);
        let failed = search.error(cx).is_some();
        // A search with no list yet, or one whose first read failed, has no rows.
        let found = search.stack_position_count(cx).unwrap_or(0);
        let library = LibraryPart { rows: found + usize::from(failed), failed };
        if library != self.library_rows {
            let old_failure = usize::from(self.library_rows.failed);
            let failure = usize::from(library.failed);
            // The failure row comes and goes at the start, and the people at the end of their
            // run, so that the list keeps the row on top.
            if library.failed != self.library_rows.failed {
                self.list.found.splice(0..old_failure, failure);
            }
            let people = failure..failure + self.library_rows.rows - old_failure;
            resize_run(&self.list.found, people, library.rows - failure);
            self.library_rows = library;
        }
        let catalog = if self.followed.trim().is_empty() {
            Vec::new()
        } else {
            match self.catalogs.answer() {
                Some(Err(_)) => vec![CatalogRow::Failure],
                Some(Ok(BridgeCatalogPeopleState::Answered { people, discogs_page, .. })) => {
                    let people = people.iter().map(|person| CatalogRow::Person {
                        record_id: person.found.record_id.clone(),
                    });
                    people
                        .chain(discogs_page.as_ref().map(|_| CatalogRow::DiscogsDataNotice))
                        .collect()
                }
                Some(Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: true })) => {
                    vec![CatalogRow::Busy]
                }
                Some(Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: false }))
                | None => vec![CatalogRow::Loading],
            }
        };
        splice_changed(&self.list.found, library.rows, &self.catalog_rows, &catalog);
        self.catalog_rows = catalog;
    }

    fn found_row(&self, index: usize, window: &mut Window, cx: &mut App) -> AnyElement {
        let library = self.library_rows;
        if index < library.rows {
            if library.failed && index == 0 {
                let error = self.search.read(cx).error(cx).cloned();
                let error = error.expect("the failure row stands while the search has a failure");
                return self.failure("people-library-failure", &error, window, cx);
            }
            let position = index - usize::from(library.failed);
            let person = self.search.read(cx).row(position, cx).cloned();
            return self.library_person(position, person, window, cx);
        }
        match self.catalogs.answer() {
            Some(Err(error)) => self.failure("people-catalogs-failure", error, window, cx),
            Some(Ok(BridgeCatalogPeopleState::Answered { people, discogs_page, .. })) => {
                if let Some(person) = people.get(index - library.rows) {
                    return self.catalog_person(person.clone(), window, cx);
                }
                let page = discogs_page.clone().expect("only the notice follows the people");
                let notice = GpuiDiscogsDataNotice {
                    id: "people-catalogs-discogs-data-notice".into(),
                    page,
                    on_stage: false,
                    theme: self.theme(cx),
                    open: self.services.open_web_page.clone(),
                };
                div().p(ThemeSpace::RELATED).child(notice).into_any_element()
            }
            Some(Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: true })) => {
                // The list lays a row out to size itself and again to draw it: a cached view
                // renders for the second alone.
                let room =
                    StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height());
                let line = AnyView::from(self.busy.clone()).cached(room);
                div().p(ThemeSpace::RELATED).child(line).into_any_element()
            }
            Some(Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: false })) | None => {
                self.row("people-catalogs-loading".into(), LibraryRowFace::Loading, window, cx)
            }
        }
    }

    fn failure(
        &self,
        id: &'static str,
        error: &BridgeError,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.theme(cx);
        let strings = self.services.pictures.strings();
        search_failure(id, error, &self.stack, strings, theme, window, cx)
            .unwrap_or_else(|| gpui::Empty.into_any_element())
    }

    /// A library person's row, or the loading row before its page arrives.
    fn library_person(
        &self,
        position: usize,
        person: Option<BridgeArtistSearchResult>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Some(person) = person else {
            let id = format!("people-found-{position}").into();
            return self.row(id, LibraryRowFace::Loading, window, cx);
        };
        let strings = self.strings(cx);
        let subtitle = match &person.matched_other_name {
            Some(name) => Some(text!(strings, Localizable, "Also known as %@", name).into_owned()),
            None => person.says.as_ref().and_then(|says| says.line(strings)),
        };
        let id = format!("people-found-{}", person.artist.person_id).into();
        let title = person.artist.name.clone().into();
        let press = self.picks(BridgeCreditsEdit::Add { credit: picked(person.artist) });
        self.person_row(
            id,
            LibraryRowPicture::Cover(person.image),
            title,
            subtitle.map(Into::into),
            None,
            (LibraryRowAction::Picks, press),
            window,
            cx,
        )
    }

    fn catalog_person(
        &self,
        person: BridgeCatalogPerson,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let id: SharedString = format!("people-catalog-{}", person.found.record_id).into();
        let subtitle = person.found.says.line(self.strings(cx)).map(Into::into);
        // MusicBrainz's people have no picture.
        let thumbnail = match &person.found.says {
            BridgeCatalogSays::Discogs { thumbnail } => thumbnail.as_deref(),
            BridgeCatalogSays::MusicBrainz { .. } => None,
        };
        let picture = match thumbnail {
            Some(address) => {
                let style = Artwork {
                    mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
                    ..Artwork::square(ThemeSize::ROW_ARTWORK, self.theme(cx))
                };
                LibraryRowPicture::Drawn(RemotePicture::element(
                    &self.services.pictures,
                    (ElementId::from(id.clone()), "picture"),
                    address,
                    style,
                    window,
                    cx,
                ))
            }
            None => LibraryRowPicture::Cover(None),
        };
        let artist = BridgePersonAssignment::Credit { credit: person.credit };
        let press =
            self.picks(BridgeCreditsEdit::Add { credit: BridgeCredited { artist, join: None } });
        self.person_row(
            id,
            picture,
            person.found.name.into(),
            subtitle,
            None,
            (LibraryRowAction::Picks, press),
            window,
            cx,
        )
    }

    /// The line naming the catalogs bae could not reach.
    fn unreachable_line(&self, cx: &App) -> Option<SharedString> {
        let Some(Ok(BridgeCatalogPeopleState::Answered { unreachable: Some(unreachable), .. })) =
            self.catalogs.answer()
        else {
            return None;
        };
        let strings = self.strings(cx);
        let names = unreachable.named(strings);
        Some(text!(strings, Localizable, "bae cannot reach %@.", names).into_owned().into())
    }
}

/// A library person in a new place of a credit list, printed by their own name.
fn picked(artist: BridgeExistingPerson) -> BridgeCredited {
    BridgeCredited {
        artist: BridgePersonAssignment::Picked { artist, credit_name: None },
        join: None,
    }
}

impl<S: PersonSources, H: ImageCore> Render for GpuiPeoplePicker<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.lay_out_found(cx);
        let picked = self.credit_rows(window, cx);
        let suggested = self.suggested_rows(window, cx);
        let note = self.unreachable_line(cx);
        let add = self.typed_name(cx).map(|name| {
            let strings = self.strings(cx);
            text!(strings, Localizable, "Add “%@” as a new person", name).into_owned().into()
        });
        let picker = cx.entity();
        let search = self.search.clone();
        let library = self.library_rows;
        let found = self.list.found.clone();
        let content = PickListContent {
            picked,
            suggested,
            found_row: Box::new(move |index, window, cx| {
                picker.update(cx, |picker, cx| picker.found_row(index, window, cx))
            }),
            found_in_view: Rc::new(move |rows, cx| {
                let failure = usize::from(library.failed);
                let people = library.rows - failure;
                let positions = rows.start.saturating_sub(failure)
                    ..rows.end.saturating_sub(failure).min(people);
                if positions.is_empty() {
                    return;
                }
                search.update(cx, |search, cx| {
                    search.set_visible(positions, top_anchor(&found, failure), cx);
                });
            }),
            note,
            add,
        };
        let theme = self.theme(cx);
        let strings = self.services.pictures.strings().clone();
        strings.update(cx, |strings, cx| {
            self.list.element(content, strings, theme, cx).into_any_element()
        })
    }
}

/// The field's credit at `index`, as an edit of it names it.
fn place(index: usize, credit: &BridgeCredited) -> BridgeCreditPlace {
    let at = u32::try_from(index).expect("a field's credits are fewer than u32::MAX");
    BridgeCreditPlace { at, artist: credit.artist.clone() }
}
