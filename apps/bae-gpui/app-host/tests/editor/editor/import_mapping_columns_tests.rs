//! The track table's column widths, against the width the table has to lay them out in.

use bae_gpui_release_editing::TrackColumns;
use gpui::{px, Pixels};

/// Every column and the gaps between them, as a row lays them out.
fn row_width(columns: TrackColumns) -> Pixels {
    columns.title
        + columns.artist
        + columns.source
        + TrackColumns::TRACK
        + TrackColumns::LENGTH
        + TrackColumns::SPACING * 4.
}

/// One test of `$check` for each table width, in a module of the check's name.
macro_rules! at_widths {
    ($check:ident: $($case:ident => $width:expr),+ $(,)?) => {
        mod $check {
            use super::*;

            $(
                #[test]
                fn $case() {
                    super::$check($width);
                }
            )+
        }
    };
}

at_widths!(the_row_is_exactly_the_table_wide:
    at_the_minimum => TrackColumns::minimum_table_width(),
    at_700 => px(700.),
    at_a_fraction_of_a_point => px(733.5),
    at_800 => px(800.),
    at_900 => px(900.),
    at_1200 => px(1200.),
    at_1600 => px(1600.),
    at_2400 => px(2400.),
);

fn the_row_is_exactly_the_table_wide(width: Pixels) {
    assert_eq!(row_width(TrackColumns::resolved(width)), width);
}

at_widths!(a_table_too_narrow_for_its_columns_is_laid_out_at_its_minimum:
    at_no_width => px(0.),
    at_a_quarter => TrackColumns::minimum_table_width() / 4.,
    at_a_half => TrackColumns::minimum_table_width() / 2.,
    a_point_short => TrackColumns::minimum_table_width() - px(1.),
);

fn a_table_too_narrow_for_its_columns_is_laid_out_at_its_minimum(width: Pixels) {
    let minimum = TrackColumns::minimum_table_width();
    let columns = TrackColumns::resolved(width);
    assert_eq!(row_width(columns), minimum);
    assert_eq!(columns, TrackColumns::resolved(minimum));
}

at_widths!(the_columns_share_the_rest_in_the_boards_ratio:
    at_900 => px(900.),
    at_1200 => px(1200.),
    at_2400 => px(2400.),
);

fn the_columns_share_the_rest_in_the_boards_ratio(width: Pixels) {
    let columns = TrackColumns::resolved(width);
    assert!((columns.source - columns.title * 1.2).abs() < px(0.001));
    assert!((columns.artist - columns.title).abs() < px(0.001));
}

#[test]
fn the_boards_eight_hundred_twenty_point_table() {
    let columns = TrackColumns::resolved(px(820.));
    assert!((columns.source - px(243.)).abs() < px(0.001));
    assert!((columns.title - px(202.5)).abs() < px(0.001));
    assert!((columns.artist - px(202.5)).abs() < px(0.001));
}

#[test]
fn a_column_under_its_floor_keeps_the_floor() {
    let columns = TrackColumns::resolved(px(600.));
    assert!(columns.artist >= px(100.));
    assert!(columns.title >= px(120.));
    assert!(columns.source >= px(160.));
    assert_eq!(row_width(columns), px(600.));
}

#[test]
fn every_column_follows_the_table_width_one_way() {
    let mut previous = TrackColumns::resolved(px(300.));
    for width in 301..=2000 {
        let columns = TrackColumns::resolved(px(width as f32));
        assert!(columns.source >= previous.source, "at {width}");
        assert!(columns.title >= previous.title, "at {width}");
        assert!(columns.artist >= previous.artist, "at {width}");
        previous = columns;
    }
}
