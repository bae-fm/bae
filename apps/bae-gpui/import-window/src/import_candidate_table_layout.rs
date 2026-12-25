//! The heights of the import list's rows, which its table gives each row's place.

use bae_gpui_bae_kit::{
    theme::{GpuiThemeIcon, GpuiThemeTextStyle, ThemeSize, ThemeSpace},
    BridgeAlbumLine, BridgeInvalidCandidate, BridgeTriageRow, BridgeTriageRowStatus,
};
use gpui::Pixels;

use crate::import_row_reading::{read_from_record, reading_album};

/// The heights of the import list's rows, each in whole points: a fraction of a point would add up
/// down the list and move the rows off the places the table scrolls to.
pub struct ImportCandidateTableLayout;

impl ImportCandidateTableLayout {
    /// The height of a row without a full text stack.
    pub fn row_height() -> Pixels {
        ThemeSize::ROW_ARTWORK + ThemeSpace::COMPACT * 2.
    }

    /// The height of a candidate's row, which selection, hover and a status that comes and goes
    /// leave alone unless the row also has an artist's line.
    pub fn height_for_row(row: &BridgeTriageRow) -> Pixels {
        let words = line_height(GpuiThemeTextStyle::ROW_TITLE);
        // The arrow of a catalog's record stands beside the title and is taller than its words.
        let title = if read_from_record(&row.reading) {
            words.max(GpuiThemeIcon::MEDIUM.symbol_size())
        } else {
            words
        };
        Self::height(
            title,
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
        let title = line_height(GpuiThemeTextStyle::ROW_TITLE);
        Self::height(title, invalid.tags.as_ref().is_some_and(|tags| tags.artist.is_some()), true)
    }

    /// The height of a folder group's header: the gap above the group, the name's line and the
    /// gap under it.
    pub fn header_row_height() -> Pixels {
        // The group's chevron stands beside the name and is taller than its words.
        let line = line_height(GpuiThemeTextStyle::STRONG).max(GpuiThemeIcon::SMALL.symbol_size());
        (ThemeSpace::RELATED + line + ThemeSpace::INLINE).round()
    }

    /// The height of a row whose title's line is `title` tall.
    fn height(title: Pixels, has_artist_line: bool, has_state_line: bool) -> Pixels {
        if has_artist_line && has_state_line {
            // The title, the artist and the state, a line space apart.
            let below = (ThemeSpace::LINE + line_height(GpuiThemeTextStyle::DETAIL)) * 2.;
            (title + below + ThemeSpace::COMPACT * 2.).round()
        } else {
            Self::row_height()
        }
    }
}

pub(crate) fn line_height(style: GpuiThemeTextStyle) -> Pixels {
    style.line_height.expect("a list row's text styles have a line height")
}
