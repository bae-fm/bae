use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibrarySessionHandle, LibrarySettings};
use bae_gpui_services::{desktop_services::DesktopServices, importer::Importer};

use crate::fake_core_contract::{answer, change, command, host, open};

macro_rules! config_test {
    ($name:ident, $input:expr, $($field:ident).+) => {
        #[test]
        fn $name() {
            let host = host();
            let handle = open(&host, "library-1");
            let settings = handle.settings();
            change(handle.answers(), stringify!($name), settings.subscribe_config(),
                || settings.config.$name($input),
                |config, ()| assert_eq!(config.$($field).+, $input),
            );
        }
    };
}

config_test!(set_pause_between_sides, true, pause_between_sides);
config_test!(set_side_pause_countdown, BridgeSidePauseCountdown::Seconds5, side_pause_countdown);
config_test!(set_loudness, BridgeLoudness::Off, loudness);
config_test!(set_max_concurrent_uploads, 4, max_concurrent_uploads);
config_test!(set_max_concurrent_downloads, 5, max_concurrent_downloads);
config_test!(set_save_embed_cover, false, save_extras.embed_cover);
config_test!(set_save_cover_file, false, save_extras.cover_file);
config_test!(set_save_loudness_tags, false, save_extras.loudness_tags);
config_test!(set_ask_before_unpinning, false, ask_before_unpinning);
config_test!(set_subsonic_enabled, true, subsonic.enabled);
config_test!(set_subsonic_port, 4534, subsonic.port);
config_test!(set_subsonic_username, String::from("listener"), subsonic.username);
config_test!(set_subsonic_network, BridgeSubsonicNetwork::Every, subsonic.network);

#[test]
fn import_settings() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let importer = handle.importer();
    change(
        handle.answers(),
        "set_identify_automatically",
        settings.subscribe_config(),
        || importer.clone().set_identify_automatically(false),
        |row, ()| assert!(!row.identify_automatically),
    );
}

#[test]
fn mcp_config() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_mcp_server_config",
        settings.subscribe_config(),
        || settings.config.set_mcp_server_config(true, 47778),
        |row, ()| {
            assert!(row.mcp.enabled);
            assert_eq!(row.mcp.port, 47778);
        },
    );
}

#[test]
fn subsonic_password() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.config.answer_subsonic_password(BridgeSubsonicView {
        status: BridgeSubsonicStatus::Off,
        networks: Vec::new(),
        password_saved: true,
    });
    change(
        handle.answers(),
        "set_subsonic_password",
        settings.subscribe_subsonic(),
        || settings.config.set_subsonic_password("fixture-pass".into()),
        |row, ()| assert!(row.password_saved),
    );
}

#[test]
fn discogs_save() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "save_discogs_token",
        settings.subscribe_config(),
        || settings.config.save_discogs_token("fixture-key".into()),
        |row, result| {
            assert_eq!(result, BridgeDiscogsSaveOutcome::Valid);
            assert!(!row.discogs_key_needed);
        },
    );
}

#[test]
fn discogs_revalidation() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.config.answer_discogs(
        BridgeDiscogsSaveOutcome::Unvalidated,
        Some(BridgeDiscogsTokenStatus::Valid),
    );
    assert_eq!(
        answer(handle.answers(), settings.config.save_discogs_token("fixture-key".into())).unwrap(),
        BridgeDiscogsSaveOutcome::Unvalidated
    );
    change(
        handle.answers(),
        "revalidate_discogs_token",
        settings.subscribe_config(),
        || settings.config.revalidate_discogs_token(),
        |row, ()| assert_eq!(row.discogs_token_status, BridgeDiscogsTokenStatus::Valid),
    );
}

#[test]
fn mcp_token() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let token = settings.config.generate_mcp_token();
    command(
        handle.answers(),
        "set_mcp_token",
        || settings.config.set_mcp_token(token.clone()),
        |()| assert_eq!(answer(handle.answers(), settings.config.get_mcp_token()).unwrap(), token),
    );
}
