use bae_gpui_bae_kit_services::{LibrarySessionHandle, RestoreCodeCalls};

use crate::fake_core_contract::{command, host, open};

#[test]
fn restore_code() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "generate_restore_code",
        || settings.restore.clone().generate_restore_code(),
        |code| assert_eq!(code.masked_groups.len(), 3),
    );
}
