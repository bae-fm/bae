use super::*;

/// The focused picture is shown while the gallery has it, with its place and
/// the pictures around it wrapping at the ends.
#[test]
fn the_focused_picture_is_shown_with_its_neighbours_wrapping() {
    let keys = ["a", "b", "c"];
    let shown = GalleryShown::of(&keys, Some(&"c"), Some(&"a")).unwrap();
    assert_eq!((shown.key, shown.position, shown.total), ("c", 2, 3));
    let around = shown.neighbours.unwrap();
    assert_eq!((around.previous, around.next), ("b", "a"));
}

/// A focus the gallery lacks falls back to the initial picture, then to the
/// first.
#[test]
fn a_missing_focus_shows_the_initial_picture_then_the_first() {
    let keys = ["a", "b"];
    assert_eq!(GalleryShown::of(&keys, Some(&"z"), Some(&"b")).unwrap().key, "b");
    assert_eq!(GalleryShown::of(&keys, None, Some(&"z")).unwrap().key, "a");
}

/// A lone picture has no neighbours, and an empty gallery shows nothing.
#[test]
fn a_lone_picture_has_no_neighbours_and_no_pictures_show_none() {
    assert_eq!(GalleryShown::of(&["a"], None, None).unwrap().neighbours, None);
    assert_eq!(GalleryShown::<&str>::of(&[], None, None), None);
}
