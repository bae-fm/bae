//! The typed-search form of the Find online page.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeArtworkImageNumber, BridgeSearchQuery,
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    shot_elements::shown_text,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::{GpuiSegmentedControl, Segment};
use bae_gpui_form_fields::{
    AutocompleteTextField, BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor,
};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, CandidateSearchState, SearchTab},
    signals::Signals,
};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window,
};

type Search = dyn Fn(BridgeSearchQuery, &mut Window, &mut App);

const TABS: [(SearchTab, &str); 3] = [
    (SearchTab::General, "search-tab-general"),
    (SearchTab::CatalogNumber, "search-tab-catalog-number"),
    (SearchTab::Barcode, "search-tab-barcode"),
];

/// The query kind, its fields with suggestions from the folder's scanned text, and Search.
///
/// What is typed is kept with the candidate's pane, committed when a field is left, the query
/// kind changes, or the person searches.
pub struct ImportSearchFormView {
    pane: Entity<CandidatePaneState>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    on_search: Rc<Search>,
    tab: SearchTab,
    artist: Entity<AutocompleteTextField>,
    album: Entity<AutocompleteTextField>,
    catalog_number: Entity<AutocompleteTextField>,
    barcode: Entity<TextEditor>,
    signals: Option<Signals>,
    /// The image of the artwork bae is reading, once it reads one.
    artwork_image: Option<BridgeArtworkImageNumber>,
    /// Whether the person typed since they last left a field, while which the fields do not
    /// follow the kept form.
    editing: bool,
    search_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl ImportSearchFormView {
    pub fn new(
        pane: Entity<CandidatePaneState>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        on_search: impl Fn(BridgeSearchQuery, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kept = pane.read(cx).search().clone();
        let words = strings.read(cx);
        let artist = text!(words, Localizable, "Artist").into_owned();
        let album = text!(words, Localizable, "Album").into_owned();
        let catalog_label = text!(words, Localizable, "Catalog #").into_owned();
        let catalog_example = text!(words, Localizable, "e.g. WPCR-80001").into_owned();
        let barcode_label = text!(words, Localizable, "Barcode").into_owned();
        let barcode_example = text!(words, Localizable, "e.g. 4943674251780").into_owned();

        let mut field = |id: &'static str, label: String, placeholder: String, value: String| {
            let options = EditorOptions {
                id: id.into(),
                label: label.into(),
                placeholder: placeholder.into(),
                input: InputKind::Text,
            };
            let strings = strings.clone();
            let theme = theme.clone();
            cx.new(|cx| AutocompleteTextField::new(options, value, strings, theme, window, cx))
        };
        let artist = field("search-artist", artist.clone(), artist, kept.artist);
        let album = field("search-album", album.clone(), album, kept.album);
        let catalog_number =
            field("search-catalog-number", catalog_label, catalog_example, kept.catalog_number);
        let barcode = BoxedField::editor(
            EditorOptions {
                id: "search-barcode".into(),
                label: barcode_label.into(),
                placeholder: barcode_example.into(),
                input: InputKind::Text,
            },
            kept.barcode,
            strings.clone(),
            theme.clone(),
            window,
            cx,
        );
        barcode.update(cx, |editor, _| editor.set_submit_handler());

        let mut subscriptions = vec![
            cx.observe_in(&pane, window, |form, _, window, cx| form.follow_kept(window, cx)),
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.subscribe_in(&barcode, window, |form, _, event, window, cx| {
                form.field_event(*event, window, cx)
            }),
            // Showing another section or candidate drops the form before a field is left.
            cx.on_release(|form, cx| {
                if form.editing {
                    form.commit(cx);
                }
            }),
        ];
        for field in [&artist, &album, &catalog_number] {
            subscriptions.push(cx.subscribe_in(field, window, |form, _, event, window, cx| {
                form.field_event(*event, window, cx)
            }));
        }
        Self {
            pane,
            strings,
            theme,
            on_search: Rc::new(on_search),
            tab: kept.tab,
            artist,
            album,
            catalog_number,
            barcode,
            signals: None,
            artwork_image: None,
            editing: false,
            search_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// Take the folder's text, which the fields complete from. What the fields hold stays.
    pub fn set_signals(&mut self, signals: Option<Signals>, cx: &mut Context<Self>) {
        if self.signals == signals {
            return;
        }
        let (free_text, catalog_values) = signals
            .as_ref()
            .map(|signals| (signals.free_text().to_vec(), signals.catalog_values().to_vec()))
            .unwrap_or_default();
        for field in [&self.artist, &self.album] {
            field.update(cx, |field, _| field.set_suggestions(free_text.clone()));
        }
        self.catalog_number.update(cx, |field, _| field.set_suggestions(catalog_values));
        self.signals = signals;
        cx.notify();
    }

    /// Take the image of the artwork bae is reading, which the line under the fields names.
    pub fn set_artwork_image(
        &mut self,
        image: Option<BridgeArtworkImageNumber>,
        cx: &mut Context<Self>,
    ) {
        if self.artwork_image != image {
            self.artwork_image = image;
            cx.notify();
        }
    }

    /// Give the first field of the open query kind the keyboard. When Artist and Album are both
    /// empty, Artist starts with the folder's first free text.
    pub fn search_manually(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.form(cx);
        let seed = self.signals.as_ref().and_then(|signals| signals.free_text().first());
        if let Some(seed) = seed.filter(|_| form.artist.is_empty() && form.album.is_empty()) {
            let seed = seed.clone();
            self.artist.update(cx, |field, cx| field.set_text(seed, window, cx));
            self.commit(cx);
        }
        let first = match self.tab {
            SearchTab::General => self.artist.read(cx).editor().clone(),
            SearchTab::CatalogNumber => self.catalog_number.read(cx).editor().clone(),
            SearchTab::Barcode => self.barcode.clone(),
        };
        first.update(cx, |editor, cx| editor.focus_and_select(window, cx));
        cx.notify();
    }

    /// The form as the fields show it.
    fn form(&self, cx: &App) -> CandidateSearchState {
        let text = |field: &Entity<AutocompleteTextField>| {
            field.read(cx).editor().read(cx).text().to_owned()
        };
        CandidateSearchState {
            artist: text(&self.artist),
            album: text(&self.album),
            catalog_number: text(&self.catalog_number),
            barcode: self.barcode.read(cx).text().to_owned(),
            tab: self.tab,
        }
    }

    /// What the open query kind asks, none while what it searches by is empty.
    fn query(form: CandidateSearchState) -> Option<BridgeSearchQuery> {
        let CandidateSearchState { artist, album, catalog_number, barcode, tab } = form;
        match tab {
            SearchTab::General => (!artist.is_empty() || !album.is_empty())
                .then_some(BridgeSearchQuery::General { artist, album }),
            SearchTab::CatalogNumber => (!catalog_number.is_empty())
                .then_some(BridgeSearchQuery::CatalogNumber { catalog_number }),
            SearchTab::Barcode => {
                (!barcode.is_empty()).then_some(BridgeSearchQuery::Barcode { barcode })
            }
        }
    }

    fn field_event(&mut self, event: EditorEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            EditorEvent::Edited { .. } => {
                self.editing = true;
                cx.notify();
            }
            EditorEvent::Submitted => self.search(window, cx),
            EditorEvent::Blurred => {
                self.editing = false;
                self.commit(cx);
            }
            EditorEvent::Escaped => {}
        }
    }

    fn search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(query) = Self::query(self.form(cx)) else { return };
        self.commit(cx);
        (self.on_search)(query, window, cx);
    }

    fn commit(&self, cx: &mut App) {
        let form = self.form(cx);
        self.pane.update(cx, |pane, cx| pane.commit_search(form, cx));
    }

    fn follow_kept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing {
            return;
        }
        let kept = self.pane.read(cx).search().clone();
        self.tab = kept.tab;
        for (field, text) in [
            (&self.artist, kept.artist),
            (&self.album, kept.album),
            (&self.catalog_number, kept.catalog_number),
        ] {
            field.update(cx, |field, cx| field.set_text(text, window, cx));
        }
        self.barcode.update(cx, |editor, cx| editor.set_text(kept.barcode, window, cx));
        cx.notify();
    }

    fn choose_tab(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        let (tab, _) = TABS.into_iter().find(|(_, tab)| *tab == id.as_ref()).expect("a tab's id");
        self.tab = tab;
        self.commit(cx);
        cx.notify();
    }

    fn tabs(&self, theme: GpuiTheme, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let segments = TABS
            .map(|(tab, id)| {
                let label = match tab {
                    SearchTab::General => text!(strings, Localizable, "General"),
                    SearchTab::CatalogNumber => text!(strings, Localizable, "Catalog #"),
                    SearchTab::Barcode => text!(strings, Localizable, "Barcode"),
                };
                Segment { choice: Choice::new(id, label.into_owned()), icon: None }
            })
            .into();
        let selected = TABS.iter().find(|(tab, _)| *tab == self.tab).map(|(_, id)| (*id).into());
        let form = cx.weak_entity();
        GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "search-tabs".into(),
                label: SharedString::default(),
                selected,
                enabled: true,
                direction,
                theme,
            },
            segments,
            fills_width: true,
        }
        .element(
            move |id, _, cx| {
                // A choice made after the form is gone changes nothing.
                form.update_unless_released(cx, |form, cx| form.choose_tab(id, cx));
            },
            window,
            cx,
        )
    }
}

impl Render for ImportSearchFormView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let tabs = self.tabs(theme, window, cx);
        let strings = self.strings.read(cx);
        let fields = match self.tab {
            SearchTab::General => {
                vec![self.artist.read(cx).editor().clone(), self.album.read(cx).editor().clone()]
            }
            SearchTab::CatalogNumber => vec![self.catalog_number.read(cx).editor().clone()],
            SearchTab::Barcode => vec![self.barcode.clone()],
        };
        let off = Self::query(self.form(cx)).is_none();
        let label = text!(strings, Localizable, "Search");
        let search = {
            let form = cx.weak_entity();
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Small, ButtonTone::Inherited)
                .element(
                    Control::new("search", label, &self.search_focus).enabled(!off),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A press made after the form is gone searches nothing.
                        form.update_unless_released(cx, |form, cx| form.search(window, cx));
                    },
                    cx,
                )
        };
        let signals = self.signals.as_ref();
        // Reading the artwork can add suggestions, which the barcode's field takes none of.
        let reading = signals
            .filter(|signals| signals.is_scanning() && self.tab != SearchTab::Barcode)
            .map(|_| {
                let words = match self.artwork_image {
                    Some(image) => text!(
                        strings,
                        Localizable,
                        "Reading the artwork for suggestions, %lld of %lld…",
                        image.position,
                        image.total
                    ),
                    None => {
                        text!(strings, Localizable, "Reading the artwork for suggestions…")
                    }
                };
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shown_text(words.into_owned(), cx))
            });
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::GROUP)
            .pt(ThemeSpace::INLINE)
            .child(tabs)
            .children(fields)
            .child(div().flex().child(search))
            .children(reading)
    }
}
