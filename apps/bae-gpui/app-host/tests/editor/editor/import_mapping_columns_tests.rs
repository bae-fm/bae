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

#[test]
fn the_row_is_exactly_the_table_wide() {
    let minimum = TrackColumns::minimum_table_width();
    for width in [minimum, px(700.), px(733.5), px(800.), px(900.), px(1200.), px(1600.), px(2400.)]
    {
        assert_eq!(row_width(TrackColumns::resolved(width)), width);
    }
}

#[test]
fn a_table_too_narrow_for_its_columns_is_laid_out_at_its_minimum() {
    let minimum = TrackColumns::minimum_table_width();
    let at_minimum = TrackColumns::resolved(minimum);
    for width in [px(0.), minimum / 4., minimum / 2., minimum - px(1.)] {
        let columns = TrackColumns::resolved(width);
        assert_eq!(row_width(columns), minimum);
        assert_eq!(columns, at_minimum);
    }
}

#[test]
fn the_columns_share_the_rest_in_the_boards_ratio() {
    for width in [px(900.), px(1200.), px(2400.)] {
        let columns = TrackColumns::resolved(width);
        assert!((columns.source - columns.title * 1.2).abs() < px(0.001));
        assert!((columns.artist - columns.title).abs() < px(0.001));
    }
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
