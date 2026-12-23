//! The import list's table, or what stands in its place.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::GpuiContentUnavailable;
use gpui::{div, AnyElement, App, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::gpui_import_list_failed::GpuiImportListFailed;

/// What the list's read has to show.
pub enum ImportListContent {
    /// The list, its count or the summary has not answered yet.
    Reading,
    /// The tab holds no row.
    Empty,
    /// The filter keeps none of the tab's rows.
    NoMatches,
    /// The list could not be read.
    Failed {
        failure: DisplayError,
        on_retry: WindowAction,
        /// Shows the failure's causes.
        on_details: WindowAction,
    },
    Rows(AnyElement),
}

/// The list's table, or a plain surface until the list is counted, the empty tab, a narrowed list
/// with no matches, or the failed read.
#[derive(IntoElement)]
pub struct ImportCandidateListSwitch {
    pub content: ImportListContent,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for ImportCandidateListSwitch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { content, theme, strings } = self;
        let surface = div().size_full().flex().flex_col().bg(theme.surfaces().surface);
        let unavailable = |title: String, cx: &App| {
            GpuiContentUnavailable { title: title.into(), description: None, actions: Vec::new() }
                .element(theme, cx)
        };
        match content {
            ImportListContent::Reading => surface,
            ImportListContent::Empty => {
                let title = text!(strings.read(cx), Localizable, "Nothing here yet").into_owned();
                surface.child(unavailable(title, cx))
            }
            ImportListContent::NoMatches => {
                let title = text!(strings.read(cx), Localizable, "No matches").into_owned();
                surface.child(unavailable(title, cx))
            }
            ImportListContent::Failed { failure, on_retry, on_details } => surface
                .child(GpuiImportListFailed { failure, theme, strings, on_retry, on_details }),
            ImportListContent::Rows(table) => surface.child(table),
        }
    }
}
