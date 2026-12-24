//! A skipped folder's card.

use bae_gpui_bae_kit::{
    bridge_words::{InvalidReasonNotice, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeInvalidCandidate,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{GpuiNotice, NoticeHeading, NoticeLook, NoticeRow};
use bae_gpui_components::SelectableText;
use gpui::{div, AnyElement, App, ElementId, IntoElement, ParentElement, Styled, Window};

use crate::{
    GpuiImportReleaseSummary, ImportReleaseSummary, ImportReleaseSummaryStyle, ReleaseCoverWell,
    ReleaseMetadataLayout,
};

/// Why a skipped folder can't be imported and how to repair it, over its cover and what its tags
/// call the release, or the folder's name when they call it nothing.
pub struct GpuiInvalidCandidateCard {
    pub id: ElementId,
    pub candidate: BridgeInvalidCandidate,
    pub theme: GpuiTheme,
}

impl GpuiInvalidCandidateCard {
    pub fn element<H: ImageCore>(
        self,
        images: &ImageStore<H>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, candidate, theme } = self;
        let notice = GpuiNotice::new(
            (id.clone(), "notice"),
            NoticeHeading::Titled {
                title: text!(strings, Localizable, "Folder skipped").into_owned().into(),
                advice: Some(candidate.reason.notice(strings).into()),
                listed: Vec::new(),
            },
            StatusTone::Warning,
            NoticeLook::Filled(NoticeRow::default()),
        )
        .element(theme, strings, cx);
        let cover = ReleaseCoverWell {
            id: (id.clone(), "cover").into(),
            cover: candidate.cover.map(ImageContent::from),
            actions: None,
            theme,
        }
        .element(images, strings, window, cx);
        let release = match &candidate.tags {
            Some(tags) => GpuiImportReleaseSummary {
                id: (id.clone(), "audio").into(),
                summary: ImportReleaseSummary::from_tags(tags, strings),
                style: ImportReleaseSummaryStyle::Card,
                title_accessory: None,
                theme,
            }
            .element(strings, cx),
            None => GpuiThemeTextStyle::MONO
                .styled_div(true)
                .child(SelectableText {
                    id: (id, "folder").into(),
                    text: candidate.source_folder_name.into(),
                    cut: None,
                    single_line: false,
                    theme,
                })
                .into_any_element(),
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ReleaseMetadataLayout::BLOCK_SPACING)
            .py(ThemeSpace::EDGE)
            .px(ThemeSpace::SECTION)
            .rounded(ThemeRadius::CARD)
            .bg(theme.surfaces().surface)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(notice)
            .child(
                TextDirection::translated(strings)
                    .row(div().items_start().gap(ThemeSpace::GROUP))
                    .child(cover)
                    .child(div().flex_1().min_w_0().child(release)),
            )
            .into_any_element()
    }
}
