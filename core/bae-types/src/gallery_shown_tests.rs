use super::*;

fn shown(
    pictures: &[&'static str],
    focus: Option<&str>,
    initial: Option<&str>,
) -> Option<GalleryShown<&'static str, String>> {
    let kind = GalleryGroupKind::ReleaseFiles;
    let pictures: Vec<(&GalleryGroupKind, &&str)> =
        pictures.iter().map(|picture| (&kind, picture)).collect();
    GalleryShown::of(
        &pictures,
        pictures.len() as u32,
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

/// The shown picture names the group it is in.
#[test]
fn the_shown_picture_names_its_group() {
    let files = GalleryGroupKind::ReleaseFiles;
    let embedded = GalleryGroupKind::Embedded;
    let pictures = [(&files, &"a"), (&embedded, &"b")];
    let shown =
        GalleryShown::of(&pictures, 2, |picture| picture.to_string(), Some(&"b".into()), None)
            .unwrap();
    assert_eq!(shown.group, GalleryGroupKind::Embedded);
}
