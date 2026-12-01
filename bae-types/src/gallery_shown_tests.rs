use super::*;

fn shown(
    pictures: &[&'static str],
    focus: Option<&str>,
    initial: Option<&str>,
) -> Option<GalleryShown<&'static str, String>> {
    let pictures: Vec<&&str> = pictures.iter().collect();
    GalleryShown::of(
        &pictures,
        |picture| picture.to_string(),
        focus.map(String::from).as_ref(),
        initial.map(String::from).as_ref(),
    )
}

/// The focused picture is shown while the gallery has it, with its place and
/// the pictures around it wrapping at the ends.
#[test]
fn the_focused_picture_is_shown_with_its_neighbours_wrapping() {
    let shown = shown(&["a", "b", "c"], Some("c"), Some("a")).unwrap();
    assert_eq!((shown.picture, shown.position, shown.total), ("c", 2, 3));
    let around = shown.neighbours.unwrap();
    assert_eq!((around.previous.as_str(), around.next.as_str()), ("b", "a"));
}

/// A focus the gallery lacks falls back to the initial picture, then to the
/// first.
#[test]
fn a_missing_focus_shows_the_initial_picture_then_the_first() {
    assert_eq!(shown(&["a", "b"], Some("z"), Some("b")).unwrap().picture, "b");
    assert_eq!(shown(&["a", "b"], None, Some("z")).unwrap().picture, "a");
}

/// A lone picture has no neighbours, and an empty gallery shows nothing.
#[test]
fn a_lone_picture_has_no_neighbours_and_no_pictures_show_none() {
    assert_eq!(shown(&["a"], None, None).unwrap().neighbours, None);
    assert_eq!(shown(&[], None, None), None);
}

/// A group is drawn when it holds pictures or waits, and counts them.
#[test]
fn a_group_is_drawn_when_it_holds_pictures_or_waits() {
    let kind = || GalleryGroupKind::ReleaseFiles;
    assert_eq!(GalleryGroup::<u8>::drawn(kind(), false, vec![]), None);
    assert_eq!(GalleryGroup::drawn(kind(), true, Vec::<u8>::new()).unwrap().count, 0);
    assert_eq!(GalleryGroup::drawn(kind(), false, vec![1, 2]).unwrap().count, 2);
}
