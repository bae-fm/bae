use crate::{
    bridge_words::strings, strings::Strings, BridgeDropboxLocation, BridgeStorageLocation,
    LibraryHome,
};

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
fn a_provider_is_the_cloud() {
    let dropbox = BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::AppFolder,
        account_label: None,
        folder_label: None,
    };
    assert_eq!(LibraryHome::of(Some(&dropbox)), LibraryHome::Cloud);
    assert_eq!(LibraryHome::of(None), LibraryHome::Cloud);
}

#[test]
fn a_computer_is_this_one_or_another() {
    let home = |computer: Option<&str>| {
        let computer = computer.map(Into::into);
        LibraryHome::of(Some(&BridgeStorageLocation::OwnComputer { computer }))
    };
    assert_eq!(home(None), LibraryHome::ThisComputer);
    assert_eq!(home(Some("Ana’s Mac")), LibraryHome::Computer("Ana’s Mac".into()));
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
