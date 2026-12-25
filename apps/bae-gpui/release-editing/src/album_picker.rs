//! The library album a release files under, and the search for another.

use std::{rc::Rc, time::Duration};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, FactList},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeAlbumLine, BridgeAlbumPick, BridgeAlbumSearchResult, BridgeDraftAlbum, BridgeError,
};
use bae_gpui_bae_kit_services::{AlbumSearchOpener, AsyncSubscriptionReader};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    search_failure,
    shot_elements::{self, shot_button, shown_text, Semantics},
    view_work_counter::ViewWorkCounter,
    AnchorBounds, GpuiMenuItem, GpuiPopUpButton, MenuEntry, PopoverPlacement, PopoverRequest,
    PresentationId, Presentations,
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Task, Window,
};

/// How long typing pauses before the albums are read.
const SEARCH_PAUSE: Duration = Duration::from_millis(200);
const SEARCH_WIDTH: Pixels = px(320.);
/// The tallest the found albums draw before they scroll.
const FOUND_HEIGHT: Pixels = px(360.);

/// Records what the person picked: a library album, a new album or the release's own.
pub type AlbumPickAction = Rc<dyn Fn(BridgeAlbumPick, &mut Window, &mut App)>;

/// What an album picker reads and draws with.
#[derive(Clone)]
pub struct AlbumSearchServices {
    /// Opens the live read of the library's albums that a text finds.
    open: AlbumSearchOpener,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// Counts the reads that have not answered.
    unanswered: UnansweredCount,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
}

impl AlbumSearchServices {
    /// `open` opens the live read of the albums that a text finds, `unanswered` counts the
    /// reads that have not answered, and `cancel_failed` takes the failure to cancel one.
    pub fn new(
        open: AlbumSearchOpener,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        unanswered: UnansweredCount,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
    ) -> Self {
        Self { open, theme, strings, unanswered, cancel_failed }
    }
}

/// *Album* and a pop-up of the album the release files under, which chooses a new album or the
/// release's own, or searches the library's albums for another.
pub struct GpuiAlbumPicker {
    album: BridgeDraftAlbum,
    enabled: bool,
    services: AlbumSearchServices,
    stack: Entity<Presentations>,
    on_pick: AlbumPickAction,
    focus: FocusHandle,
    anchor: AnchorBounds,
    _observe: [Subscription; 2],
}

impl GpuiAlbumPicker {
    /// `stack` holds the window's menus and popovers.
    pub fn new(
        album: BridgeDraftAlbum,
        services: AlbumSearchServices,
        stack: Entity<Presentations>,
        on_pick: AlbumPickAction,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(&services.theme, |_, _, cx| cx.notify()),
            cx.observe(&services.strings, |_, _, cx| cx.notify()),
        ];
        Self {
            album,
            enabled: true,
            services,
            stack,
            on_pick,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            _observe: observe,
        }
    }

    pub fn set_album(&mut self, album: BridgeDraftAlbum, cx: &mut Context<Self>) {
        if self.album != album {
            self.album = album;
            cx.notify();
        }
    }

    /// Off while a save reads a file, which a pick would cancel.
    pub fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.enabled != enabled {
            self.enabled = enabled;
            cx.notify();
        }
    }

    /// Open the search of the library's albums under the pop-up.
    fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let services = self.services.clone();
        let on_pick = self.on_pick.clone();
        let entry = Rc::new(std::cell::Cell::new(None::<PresentationId>));
        let (closes, stack) = (entry.clone(), self.stack.clone());
        let on_choose: ChooseAlbum = Rc::new(move |album_id, window, cx| {
            on_pick(BridgeAlbumPick::Album { album_id }, window, cx);
            let id = closes.get().expect("an open search has its entry");
            stack.update(cx, |stack, cx| stack.withdraw(id, window, cx));
        });
        let alerts = self.stack.clone();
        let search = cx.new(|cx| GpuiAlbumSearch::new(services, alerts, on_choose, window, cx));
        let request = PopoverRequest {
            anchor: self.anchor.get(),
            placement: PopoverPlacement::Centred,
            width: SEARCH_WIDTH,
            flush: false,
            content: search.clone().into(),
            focus: search.read(cx).query.focus_handle(cx),
        };
        entry.set(self.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx)));
    }

    /// The album as it stands, then what the person can change it to.
    fn entries(&self, strings: &Strings, owner: Entity<Self>) -> Vec<MenuEntry> {
        let pick = |title: String, pick: BridgeAlbumPick| {
            let on_pick = self.on_pick.clone();
            MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                on_pick(pick.clone(), window, cx)
            }))
        };
        // Choosing the album as it stands changes nothing.
        let standing = GpuiMenuItem::new(standing_title(&self.album, strings), |_, _| {});
        let mut entries = vec![MenuEntry::Item(standing.checked(true))];
        if in_library(&self.album) {
            let title = text!(strings, Localizable, "New album").into_owned();
            entries.push(pick(title, BridgeAlbumPick::New));
        }
        if picked(&self.album) {
            let title = text!(strings, Localizable, "Use the release’s album").into_owned();
            entries.push(pick(title, BridgeAlbumPick::Records));
        }
        entries.push(MenuEntry::Divider);
        let choose = text!(strings, Localizable, "Choose another album…").into_owned();
        entries.push(MenuEntry::Item(GpuiMenuItem::new(choose, move |window, cx| {
            owner.update(cx, |picker, cx| picker.open_search(window, cx));
        })));
        entries
    }
}

/// What the album row names the draft's album.
fn standing_title(album: &BridgeDraftAlbum, strings: &Strings) -> String {
    match album {
        BridgeDraftAlbum::New | BridgeDraftAlbum::PickedNew => {
            text!(strings, Localizable, "New album").into_owned()
        }
        BridgeDraftAlbum::Named { line, .. } | BridgeDraftAlbum::Picked { line, .. } => {
            match line {
                BridgeAlbumLine::Untitled { artist_line } => {
                    let untitled = text!(strings, Localizable, "Untitled album").into_owned();
                    let artist = artist_line.as_ref().map(|line| line.text(strings));
                    FactList::joined([Some(untitled), artist], strings)
                }
                BridgeAlbumLine::TitleAlone { title } => title.clone(),
                BridgeAlbumLine::TitleAndPeople { title, artist_line } => FactList::joined(
                    [Some(title.clone()), Some(artist_line.text(strings))],
                    strings,
                ),
            }
        }
    }
}

/// Whether the draft files under a library album.
fn in_library(album: &BridgeDraftAlbum) -> bool {
    match album {
        BridgeDraftAlbum::New | BridgeDraftAlbum::PickedNew => false,
        BridgeDraftAlbum::Named { .. } | BridgeDraftAlbum::Picked { .. } => true,
    }
}

/// Whether the person picked the album, not the release's records.
fn picked(album: &BridgeDraftAlbum) -> bool {
    match album {
        BridgeDraftAlbum::Picked { .. } | BridgeDraftAlbum::PickedNew => true,
        BridgeDraftAlbum::New | BridgeDraftAlbum::Named { .. } => false,
    }
}

impl Render for GpuiAlbumPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.read(cx);
        let label: SharedString = text!(strings, Localizable, "Album").into_owned().into();
        let value = standing_title(&self.album, strings).into();
        let owner = cx.entity();
        let strings_entity = self.services.strings.clone();
        let pop_up = GpuiPopUpButton {
            control: Control::new("album-picker", label.clone(), &self.focus).enabled(self.enabled),
            value,
            entries: Rc::new(move |cx: &mut App| {
                owner.read(cx).entries(strings_entity.read(cx), owner.clone())
            }),
            native: false,
            width: None,
            stack: self.stack.clone(),
            theme,
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(
                div()
                    .flex_none()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(label, cx)),
            )
            .child(div().relative().flex().min_w_0().child(pop_up).child(self.anchor.record()))
    }
}

type ChooseAlbum = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The search of the library's albums, which its popover keeps while it is open.
struct GpuiAlbumSearch {
    services: AlbumSearchServices,
    /// Where a failed read's Details opens.
    stack: Entity<Presentations>,
    query: Entity<TextEditor>,
    /// The text the read last followed, trimmed.
    followed: String,
    results: AsyncSubscriptionReader<Vec<BridgeAlbumSearchResult>>,
    pause: Task<()>,
    on_choose: ChooseAlbum,
    _observe: [Subscription; 3],
}

impl GpuiAlbumSearch {
    fn new(
        services: AlbumSearchServices,
        stack: Entity<Presentations>,
        on_choose: ChooseAlbum,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = text!(services.strings.read(cx), Localizable, "Search").into_owned();
        let options = EditorOptions {
            id: "album-search".into(),
            label: placeholder.clone().into(),
            placeholder: placeholder.into(),
            input: InputKind::Text,
        };
        let query = BoxedField::editor(
            options,
            String::new(),
            services.strings.clone(),
            services.theme.clone(),
            window,
            cx,
        );
        let observe = [
            cx.observe(&query, |search, _, cx| search.follow_text(cx)),
            cx.observe(&services.theme, |_, _, cx| cx.notify()),
            cx.observe(&services.strings, |_, _, cx| cx.notify()),
        ];
        Self {
            services,
            stack,
            query,
            followed: String::new(),
            results: AsyncSubscriptionReader::default(),
            pause: Task::ready(()),
            on_choose,
            _observe: observe,
        }
    }

    /// Once typing pauses, follow the albums the text finds. The rows the previous text found
    /// stay until the new read answers.
    fn follow_text(&mut self, cx: &mut Context<Self>) {
        let text = self.query.read(cx).text().trim().to_owned();
        if text == self.followed {
            return;
        }
        self.followed.clone_from(&text);
        if text.is_empty() {
            drop(self.results.close());
            self.pause = Task::ready(());
        } else {
            drop(self.results.suspend());
            let pause = cx.background_executor().timer(SEARCH_PAUSE);
            self.pause = cx.spawn(async move |search, cx| {
                pause.await;
                // A closed search reads nothing.
                search.update_unless_released(cx, |search, cx| search.read(text, cx));
            });
        }
        cx.notify();
    }

    fn read(&mut self, text: String, cx: &mut Context<Self>) {
        let open = self.services.open.clone();
        let cancel_failed = self.services.cancel_failed.clone();
        self.results.open(
            async move { Ok(open(text)) },
            &self.services.unanswered,
            cx,
            |search| &mut search.results,
            // The search draws the failure that the reader keeps, until the next search.
            |_, error, _| tracing::warn!("The album search failed: {error}"),
            move |error| cancel_failed(error),
        );
    }

    fn result_row(
        &self,
        result: &BridgeAlbumSearchResult,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let strings = self.services.strings.read(cx);
        let artists = result.artist_line.text(strings);
        let year = result.year.map(|year| strings.ungrouped_integer(year.into()));
        let line = FactList::joined([Some(artists), year], strings);
        let id = SharedString::from(format!("album-result-{}", result.id));
        let focus = kept_focus(id.clone(), window, cx);
        let name = SharedString::from(format!("{}, {line}", result.title));
        let words = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(ThemeSpace::LINE)
            .child(div().truncate().child(shown_text(SharedString::from(result.title.clone()), cx)))
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .truncate()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(SharedString::from(line), cx)),
            );
        let control = Control::new(id, name.clone(), &focus);
        let view = control.element(words, Role::Button, theme);
        let (choose, album_id) = (self.on_choose.clone(), result.id.clone());
        let button = control
            .action(view, OnReturn::PassOn, move |window, cx| choose(album_id.clone(), window, cx));
        let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
        semantics.label = Some(name.to_string());
        shot_button(button, semantics, &focus, cx).into_any_element()
    }
}

impl Render for GpuiAlbumSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        // A failed read shows its failure in place of the rows.
        let (failure, rows) = match self.results.answer() {
            Some(Err(error)) => {
                let (stack, strings) = (&self.stack, &self.services.strings);
                let id = "album-search-failure";
                (search_failure(id, error, stack, strings, theme, window, cx), Vec::new())
            }
            Some(Ok(results)) => {
                let rows: Vec<AnyElement> = results
                    .iter()
                    .map(|result| self.result_row(result, theme, window, cx))
                    .collect();
                (None, rows)
            }
            None => (None, Vec::new()),
        };
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .child(self.query.clone())
            .children(failure)
            .child(
                div()
                    .id("album-results")
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED)
                    .max_h(FOUND_HEIGHT)
                    .overflow_y_scroll()
                    .children(rows),
            )
    }
}
