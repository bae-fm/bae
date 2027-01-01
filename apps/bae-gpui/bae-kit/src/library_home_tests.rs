use crate::{bridge_words::strings, strings::Strings, LibraryHome};

/// Each word for `home`: its name, a release's line there, the move there and its failure.
fn words(home: &LibraryHome, strings: &Strings) -> [String; 4] {
    [
        home.name(strings),
        home.resting_line(strings),
        home.move_label(strings),
        home.move_failed_label(strings),
    ]
    .map(|words| words.into_owned())
}

#[test]
fn a_home_names_where_the_library_is_kept() {
    let strings = strings("en-US");
    assert_eq!(
        words(&LibraryHome::Cloud, &strings),
        ["Cloud", "In cloud", "Move to cloud", "Could not move to the cloud"]
    );
    assert_eq!(
        words(&LibraryHome::Computer("Ana’s Mac".into()), &strings),
        ["Ana’s Mac", "On Ana’s Mac", "Move to Ana’s Mac", "Could not move to Ana’s Mac"]
    );
    let here = words(&LibraryHome::ThisComputer, &strings);
    assert_eq!(here[..2], ["This computer", "On this computer"]);
}
