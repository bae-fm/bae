//! The release a folder holds, as import shows it in a list row and on a card.

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText, SpokenAudioText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeAlbumLine, BridgeCandidateDraftSummary, BridgeSkippedTags, BridgeSourceAudioSummary,
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use bae_gpui_components::LineCut;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ElementId, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled,
};

/// The release identity import shows: title, artist, the edition and copy lines, and the audio
/// the scan read.
pub struct ImportReleaseSummary {
    /// None while the release has no title.
    pub title: Option<String>,
    pub artist: Option<String>,
    /// What a draft states beside its album line. None where a list row's reading or a folder's
    /// tags name the release.
    pub draft: Option<DraftFacts>,
}

pub struct DraftFacts {
    /// The edition and copy lines, when the release states pressing details.
    pub pressing: Option<PressingLines>,
    pub source_audio: Option<BridgeSourceAudioSummary>,
}

pub struct PressingLines {
    pub edition: String,
    pub copy: String,
}

impl ImportReleaseSummary {
    /// A candidate's draft, from its summary, with the folder's audio.
    pub fn from_summary(summary: &BridgeCandidateDraftSummary, strings: &Strings) -> Self {
        let pressing = summary.release_lines.as_ref().map(|lines| PressingLines {
            edition: PressingText::line(&lines.edition_terms, strings),
            copy: PressingText::copy_line(
                &lines.media_terms,
                &lines.pressing_details,
                lines.total_duration.as_ref(),
                strings,
            ),
        });
        Self {
            draft: Some(DraftFacts { pressing, source_audio: summary.source_audio.clone() }),
            ..Self::from_album(&summary.album_line, strings)
        }
    }

    /// The album a list row's reading names.
    pub fn from_album(album: &BridgeAlbumLine, strings: &Strings) -> Self {
        let (title, artist) = match album {
            BridgeAlbumLine::Untitled { artist_line } => (None, artist_line.as_ref()),
            BridgeAlbumLine::TitleAlone { title } => (Some(title), None),
            BridgeAlbumLine::TitleAndPeople { title, artist_line } => {
                (Some(title), Some(artist_line))
            }
        };
        Self { title: title.cloned(), artist: artist.map(|line| line.text(strings)), draft: None }
    }

    /// A folder that failed validation, as its tags call the release.
    pub fn from_tags(tags: &BridgeSkippedTags, strings: &Strings) -> Self {
        Self {
            title: Some(tags.album_title.clone()),
            artist: tags.artist.as_ref().map(|line| line.text(strings)),
            draft: None,
        }
    }
}

#[derive(Clone, Copy)]
pub enum ImportReleaseSummaryStyle {
    /// A list row's: the title and the artist.
    Sidebar,
    /// A card's, with the release's lines and audio under them.
    Card,
}

/// A release summary in a row's or a card's size. A value the release lacks has no line, and a
/// release with no title says so in the title's place.
pub struct GpuiImportReleaseSummary {
    pub id: ElementId,
    pub summary: ImportReleaseSummary,
    pub style: ImportReleaseSummaryStyle,
    /// What follows the title, which the title's cut leaves whole.
    pub title_accessory: Option<AnyElement>,
    pub theme: GpuiTheme,
}

impl GpuiImportReleaseSummary {
    pub fn element(self, strings: &Strings, cx: &App) -> AnyElement {
        let Self { id, summary, style, title_accessory, theme } = self;
        let (title_style, artist_style) = match style {
            ImportReleaseSummaryStyle::Sidebar => {
                (GpuiThemeTextStyle::ROW_TITLE, GpuiThemeTextStyle::DETAIL)
            }
            ImportReleaseSummaryStyle::Card => {
                (GpuiThemeTextStyle::HEADING, GpuiThemeTextStyle::BODY)
            }
        };
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let title_color = match summary.title {
            Some(_) => theme.color(GpuiThemeColor::TEXT_PRIMARY),
            None => secondary,
        };
        let title = summary
            .title
            .unwrap_or_else(|| text!(strings, Localizable, "Album title").into_owned());
        let fact = |line: String| {
            one_line(GpuiThemeTextStyle::DETAIL, line, cx)
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
        };
        let (pressing, source_audio) =
            summary.draft.map_or((None, None), |draft| (draft.pressing, draft.source_audio));
        let (edition, copy) = match pressing {
            Some(pressing) => (
                Some(pressing.edition).filter(|line| !line.is_empty()),
                Some(pressing.copy).filter(|line| !line.is_empty()),
            ),
            None => (None, None),
        };
        let direction = TextDirection::translated(strings);
        let title = one_line(title_style, title, cx).text_color(title_color);
        let title = match title_accessory {
            Some(accessory) => direction
                .row(div())
                .min_w_0()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .child(title)
                .child(div().flex_none().child(accessory))
                .into_any_element(),
            None => title.into_any_element(),
        };
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .when(direction.is_rtl(), |column| column.text_right())
            .child(title)
            .children(
                summary
                    .artist
                    .map(|artist| one_line(artist_style, artist, cx).text_color(secondary)),
            )
            .children(edition.map(|line| fact(line).pt(ThemeSpace::INLINE)))
            .children(copy.map(fact))
            .children(source_audio.map(|source_audio| {
                SourceAudioLine { id, source_audio, theme }.element(strings, cx)
            }))
            .into_any_element()
    }
}

/// One line of prose in `style`, cut with an ellipsis where it runs out of room.
pub fn one_line(style: GpuiThemeTextStyle, line: impl Into<SharedString>, cx: &App) -> Div {
    style
        .styled_div(true)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_overflow(LineCut::Prose.overflow())
        .child(shown_text(line, cx))
}

/// The audio the scan read, as one line: the format, or the facts the files disagree on.
pub struct SourceAudioLine {
    pub id: ElementId,
    pub source_audio: BridgeSourceAudioSummary,
    pub theme: GpuiTheme,
}

impl SourceAudioLine {
    pub fn element(self, strings: &Strings, cx: &App) -> AnyElement {
        let spoken: SharedString = self.source_audio.spoken_text(strings).into();
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .id(self.id)
            .role(Role::Label)
            .aria_label(text!(strings, Core, "core.audio.label").into_owned())
            .aria_value(spoken)
            .w_full()
            .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
            .child(shown_text(self.source_audio.text(strings), cx))
            .into_any_element()
    }
}
