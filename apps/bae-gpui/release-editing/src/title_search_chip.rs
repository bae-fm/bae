//! The words a run searches by, drawn as one chip that reads Artist, the artist's field,
//! Title and the title's field.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, view_work_counter::ViewWorkCounter};
use bae_gpui_form_fields::{EditorEvent, EditorOptions, FieldChrome, InputKind, TextEditor};
use gpui::{
    div, px, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::identifier_chip::{
    chip_name, keyed_focus, value_inset, ChipTrailing, IdentifierChipStyle,
};

/// The least width of a field with no words in it.
const FIELD_LEAST_WIDTH: Pixels = px(14.);

/// Sends the artist's and the title's words that the person typed.
pub type CommitTitleSearch = Rc<dyn Fn(String, String, &mut Window, &mut App)>;

/// What the title search chip shows.
pub struct TitleSearch {
    pub album: String,
    pub artist: String,
    /// The chip's look: found where the search found releases.
    pub style: IdentifierChipStyle,
    /// The run has not reached the search yet, so the fields take no typing.
    pub waiting: bool,
    pub trailing: ChipTrailing,
}

/// The title search as one chip. Leaving a changed field commits both.
pub struct TitleSearchChip {
    search: TitleSearch,
    /// Off while the pane around the chip is off.
    enabled: bool,
    artist: Entity<TextEditor>,
    album: Entity<TextEditor>,
    commit: CommitTitleSearch,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    _edits: [Subscription; 2],
}

impl TitleSearchChip {
    pub fn new(
        search: TitleSearch,
        commit: CommitTitleSearch,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut editor = |id: &'static str, words: &str| {
            let options = EditorOptions {
                id: id.into(),
                label: SharedString::default(),
                placeholder: SharedString::default(),
                input: InputKind::Text,
            };
            let words = words.to_owned();
            let theme = theme.clone();
            cx.new(|cx| {
                let mut editor = TextEditor::new(options, words, theme, window, cx);
                editor.set_text_style(GpuiThemeTextStyle::DETAIL);
                editor.set_chrome(FieldChrome::Inset);
                editor.set_submit_handler();
                editor
            })
        };
        let artist = editor("identifier-title-artist", &search.artist);
        let album = editor("identifier-title-album", &search.album);
        let edits = [&artist, &album].map(|field| {
            cx.subscribe_in(field, window, |chip, _, event, window, cx| match event {
                // The field is as wide as its words.
                EditorEvent::Edited { .. } => cx.notify(),
                // Enter leaves the field, which commits.
                EditorEvent::Submitted => window.blur(cx),
                EditorEvent::Blurred => chip.commit_changes(window, cx),
                EditorEvent::Escaped => {}
            })
        });
        let mut chip =
            Self { search, enabled: true, artist, album, commit, theme, strings, _edits: edits };
        chip.follow_typing(window, cx);
        chip
    }

    /// Show a new run's search. Its words replace what was typed.
    pub fn show(&mut self, search: TitleSearch, window: &mut Window, cx: &mut Context<Self>) {
        if search.artist != self.search.artist {
            let words = search.artist.clone();
            self.artist.update(cx, |field, cx| field.set_text(words, window, cx));
        }
        if search.album != self.search.album {
            let words = search.album.clone();
            self.album.update(cx, |field, cx| field.set_text(words, window, cx));
        }
        self.search = search;
        self.follow_typing(window, cx);
        cx.notify();
    }

    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.enabled = enabled;
        self.follow_typing(window, cx);
        cx.notify();
    }

    /// The fields take typing once the run has reached the search, while the pane is on.
    fn follow_typing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typing = self.enabled && !self.search.waiting;
        for field in [&self.artist, &self.album] {
            field.update(cx, |field, cx| field.set_enabled(typing, window, cx));
        }
    }

    fn commit_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let artist = self.artist.read(cx).text();
        let album = self.album.read(cx).text();
        if artist == self.search.artist && album == self.search.album {
            return;
        }
        let (album, artist) = (album.to_owned(), artist.to_owned());
        (self.commit)(album, artist, window, cx);
    }
}

impl Render for TitleSearchChip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let retry = keyed_focus("identifier-title-retry".into(), window, cx);
        let artist_name: SharedString =
            text!(self.strings.read(cx), Localizable, "Artist").into_owned().into();
        let title_name: SharedString =
            text!(self.strings.read(cx), Localizable, "Title").into_owned().into();
        let style = self.search.style;
        let ink = style.value_color(theme);
        // The words are secondary while the fields take no typing.
        let off_ink = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        // The fields draw after the chip.
        for (field, name) in [(&self.artist, &artist_name), (&self.album, &title_name)] {
            field.update(cx, |field, _| field.follow_look(name.clone(), ink, off_ink));
        }
        let trailing = self.search.trailing.element(
            &"identifier-title".into(),
            &retry,
            self.enabled,
            theme,
            self.strings.read(cx),
            cx,
        );
        let name = |id: &'static str, words: &SharedString, cx: &App| {
            chip_name(style, theme, self.strings.read(cx))
                .id(id)
                .role(Role::Label)
                .aria_label(words.clone())
                .child(shot_text(words.clone(), cx))
        };
        // Each field is as wide as its words, which a hidden copy of them sets, so the typed
        // text never leaves a gap after it.
        let field = |editor: &Entity<TextEditor>, overlaps_next: bool, cx: &App| {
            let words = SharedString::from(editor.read(cx).text().to_owned());
            let mut field = value_inset(theme)
                .p_0()
                .relative()
                .min_w(FIELD_LEAST_WIDTH + (ThemeSpace::COMPACT - ThemeSpace::HAIRLINE) * 2.)
                .child(
                    div()
                        .invisible()
                        .whitespace_nowrap()
                        .px(ThemeSpace::COMPACT - ThemeSpace::HAIRLINE)
                        .py(ThemeSpace::HAIRLINE)
                        .child(words),
                )
                .child(div().absolute().inset_0().child(editor.clone()));
            if overlaps_next {
                field = field.mr(ThemeSpace::LINE - ThemeSpace::COMPACT);
            }
            field
        };
        let artist = name("identifier-title-artist-name", &artist_name, cx);
        let title = name("identifier-title-album-name", &title_name, cx);
        style
            .frame(theme)
            .id("identifier-title")
            .role(Role::Group)
            .child(artist)
            .child(field(&self.artist, false, cx))
            .child(title)
            .child(field(&self.album, trailing.is_none(), cx))
            .children(trailing)
    }
}
