//! The words a run searches by, drawn as one chip that reads Artist, the artist's field,
//! Title and the title's field.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeLookupChoiceEdit, BridgeSearchWords,
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, view_work_counter::ViewWorkCounter};
use bae_gpui_form_fields::{EditorEvent, EditorOptions, FieldChrome, InputKind, TextEditor};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Role, SharedString, Size,
    StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::{
    identifier_band::IdentifierBandActions,
    identifier_chip::{chip_name, laid_out_size, value_inset, ChipTrailing, IdentifierChipStyle},
};

/// The least width of a field with no words in it.
const FIELD_LEAST_WIDTH: Pixels = px(14.);

/// What the title search chip shows.
#[derive(Clone, Debug, PartialEq, Eq)]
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
    actions: IdentifierBandActions,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    retry: FocusHandle,
    /// The room the chip takes, until what it shows changes.
    size: Option<Size<Pixels>>,
    _edits: [Subscription; 2],
    _words: Subscription,
}

impl TitleSearchChip {
    pub fn new(
        search: TitleSearch,
        actions: IdentifierBandActions,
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
                EditorEvent::Edited { .. } => {
                    chip.size = None;
                    cx.notify();
                }
                // Enter leaves the field, which commits.
                EditorEvent::Submitted => window.blur(cx),
                EditorEvent::Blurred => chip.commit_changes(window, cx),
                EditorEvent::Escaped => {}
            })
        });
        // The words set the chip's width.
        let words = cx.observe(&strings, |chip, _, cx| {
            chip.size = None;
            cx.notify();
        });
        let mut chip = Self {
            search,
            enabled: true,
            artist,
            album,
            actions,
            theme,
            strings,
            retry: cx.focus_handle(),
            size: None,
            _edits: edits,
            _words: words,
        };
        chip.follow_typing(window, cx);
        chip
    }

    /// Show a new run's search. Its words replace what was typed.
    pub fn show(&mut self, search: TitleSearch, window: &mut Window, cx: &mut Context<Self>) {
        if search == self.search {
            return;
        }
        if search.artist != self.search.artist {
            let words = search.artist.clone();
            self.artist.update(cx, |field, cx| field.set_text(words, window, cx));
        }
        if search.album != self.search.album {
            let words = search.album.clone();
            self.album.update(cx, |field, cx| field.set_text(words, window, cx));
        }
        self.search = search;
        self.size = None;
        self.follow_typing(window, cx);
        cx.notify();
    }

    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if enabled == self.enabled {
            return;
        }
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
        let artist = self.artist.read(cx).text().to_owned();
        let album = self.album.read(cx).text().to_owned();
        if artist == self.search.artist && album == self.search.album {
            return;
        }
        // Core reads the typed words as the run's own, as new ones, or as none. Words read
        // as none leave the draft's title to search by, which the run may hold already.
        let read = BridgeSearchWords { album: album.clone(), artist: artist.clone() }.trimmed();
        let unchanged = read.as_ref().is_some_and(|words| {
            words.artist == self.search.artist && words.album == self.search.album
        });
        if unchanged || read.is_none() {
            for (field, words) in
                [(&self.artist, &self.search.artist), (&self.album, &self.search.album)]
            {
                field.update(cx, |field, cx| field.set_text(words.clone(), window, cx));
            }
            self.size = None;
            cx.notify();
        }
        if unchanged {
            return;
        }
        let edit = BridgeLookupChoiceEdit::SearchBy { album, artist };
        (self.actions.edit)(edit, window, cx);
    }

    /// The room the chip takes with all the width it asks for.
    pub(crate) fn laid_out_size(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Size<Pixels> {
        match self.size {
            Some(size) => size,
            None => {
                // The fields lie over hidden copies of their words, which alone set the size.
                let size = laid_out_size(self.content(false, cx), window, cx);
                self.size = Some(size);
                size
            }
        }
    }

    /// The chip, with its fields where `fields` says so.
    fn content(&self, fields: bool, cx: &App) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let (artist_name, title_name) = self.names(cx);
        let style = self.search.style;
        let trailing = self.search.trailing.element(
            &"identifier-title".into(),
            &self.retry,
            &self.actions.retry_failed,
            self.enabled,
            theme,
            strings,
            cx,
        );
        let name = |id: &'static str, words: &SharedString| {
            chip_name(style, theme, strings)
                .id(id)
                .role(Role::Label)
                .aria_label(words.clone())
                .child(shot_text(words.clone(), cx))
        };
        // Each field is as wide as its words, which a hidden copy of them sets, so the typed
        // text never leaves a gap after it.
        let field = |editor: &Entity<TextEditor>, overlaps_next: bool| {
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
                );
            if fields {
                field = field.child(div().absolute().inset_0().child(editor.clone()));
            }
            if overlaps_next {
                field = field.mr(ThemeSpace::LINE - ThemeSpace::COMPACT);
            }
            field
        };
        style
            .frame(theme)
            .id("identifier-title")
            .role(Role::Group)
            .child(name("identifier-title-artist-name", &artist_name))
            .child(field(&self.artist, false))
            .child(name("identifier-title-album-name", &title_name))
            .child(field(&self.album, trailing.is_none()))
            .children(trailing)
            .into_any_element()
    }

    /// The words that name the artist's field and the title's.
    fn names(&self, cx: &App) -> (SharedString, SharedString) {
        let strings = self.strings.read(cx);
        (
            text!(strings, Localizable, "Artist").into_owned().into(),
            text!(strings, Localizable, "Title").into_owned().into(),
        )
    }
}

impl Render for TitleSearchChip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let (artist_name, title_name) = self.names(cx);
        let ink = self.search.style.value_color(theme);
        // The words are secondary while the fields take no typing.
        let off_ink = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        // The fields draw after the chip.
        for (field, name) in [(&self.artist, artist_name), (&self.album, title_name)] {
            field.update(cx, |field, _| field.follow_look(name, ink, off_ink));
        }
        self.content(true, cx)
    }
}
