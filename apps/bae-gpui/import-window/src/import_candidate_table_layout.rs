//! The heights of the import list's rows, which its table gives each row's place.

use bae_gpui_bae_kit::{
    theme::{GpuiThemeTextStyle, ThemeSize, ThemeSpace},
    BridgeAlbumLine, BridgeInvalidCandidate, BridgeTriageRow, BridgeTriageRowStatus,
};
use gpui::Pixels;

use crate::import_row_reading::reading_album;

/// The heights of the import list's rows.
pub struct ImportCandidateTableLayout;

impl ImportCandidateTableLayout {
    /// The height of a row without a full text stack.
    pub fn row_height() -> Pixels {
        ThemeSize::ROW_ARTWORK + ThemeSpace::COMPACT * 2.
    }

    /// The height of a candidate's row, which selection, hover and a status that comes and goes
    /// leave alone unless the row also has an artist's line.
    pub fn height_for_row(row: &BridgeTriageRow) -> Pixels {
        Self::height(
            matches!(
                reading_album(&row.reading),
                Some(
                    BridgeAlbumLine::TitleAndPeople { .. }
                        | BridgeAlbumLine::Untitled { artist_line: Some(_) }
                )
            ),
            matches!(row.live.status, Some(BridgeTriageRowStatus::Line { .. })),
        )
    }

    /// The height of a broken folder's row, whose last line is its reason.
    pub fn height_for_invalid(invalid: &BridgeInvalidCandidate) -> Pixels {
        Self::height(invalid.tags.as_ref().is_some_and(|tags| tags.artist.is_some()), true)
    }

    /// The height of a folder group's header: the gap above the group, the name's line and the
    /// gap under it.
    pub fn header_row_height() -> Pixels {
        ThemeSpace::RELATED + line_height(GpuiThemeTextStyle::STRONG) + ThemeSpace::INLINE
    }

    fn height(has_artist_line: bool, has_state_line: bool) -> Pixels {
        if has_artist_line && has_state_line {
            // The title, the artist and the state, a line space apart.
            line_height(GpuiThemeTextStyle::ROW_TITLE)
                + (ThemeSpace::LINE + line_height(GpuiThemeTextStyle::DETAIL)) * 2.
                + ThemeSpace::COMPACT * 2.
        } else {
            Self::row_height()
        }
    }
}

pub(crate) fn line_height(style: GpuiThemeTextStyle) -> Pixels {
    style.line_height.expect("a list row's text styles have a line height")
}
