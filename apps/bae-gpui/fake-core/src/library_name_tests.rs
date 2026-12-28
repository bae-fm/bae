use bae_gpui_bae_kit_services::LibrarySessionHandle;

use crate::fake_core_contract::{change, host, open};

#[test]
fn library_name() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "rename_library",
        settings.library_name.subscribe_library_name(),
        || settings.library_name.rename_library("Renamed library".into()),
        |value, ()| assert_eq!(value, "Renamed library"),
    );
}
