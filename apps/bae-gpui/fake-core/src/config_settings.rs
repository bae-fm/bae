use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_store::PulledValues;

use crate::session_read::SessionRead;
use crate::OwedAnswers;

pub struct FakeConfigSettings {
    line: OwedAnswers,
    config: Mutex<SessionRead<BridgeConfig>>,
    edit_result: Result<(), BridgeError>,
    /// The next writes to return are refused with these, one each.
    refusals: Arc<Mutex<Vec<BridgeError>>>,
    subsonic: Mutex<SessionRead<BridgeSubsonicView>>,
    password_answer: Mutex<Option<BridgeSubsonicView>>,
    mcp_token: Mutex<String>,
    server_status: Mutex<SessionRead<BridgeServerStatus>>,
    discogs: Mutex<Discogs>,
}

struct Discogs {
    token: Option<String>,
    save: BridgeDiscogsSaveOutcome,
    recheck: Option<BridgeDiscogsTokenStatus>,
}

impl FakeConfigSettings {
    pub fn new(
        line: OwedAnswers,
        config: Result<BridgeConfig, BridgeError>,
        edit_result: Result<(), BridgeError>,
        refusals: Arc<Mutex<Vec<BridgeError>>>,
    ) -> Self {
        Self {
            refusals,
            line,
            config: Mutex::new(SessionRead::new(config)),
            edit_result,
            subsonic: Mutex::new(SessionRead::new(Ok(BridgeSubsonicView {
                status: BridgeSubsonicStatus::Off,
                networks: Vec::new(),
                password_saved: false,
            }))),
            password_answer: Mutex::default(),
            mcp_token: Mutex::new("fixture-token".into()),
            server_status: Mutex::new(SessionRead::new(Ok(BridgeServerStatus::Disabled))),
            discogs: Mutex::new(Discogs {
                token: None,
                save: BridgeDiscogsSaveOutcome::Valid,
                recheck: None,
            }),
        }
    }

    pub async fn get_config(&self) -> Result<BridgeConfig, BridgeError> {
        self.line.call("get_config", "", || self.config.lock().unwrap().get()).await
    }

    pub fn subscribe_config(&self) -> Arc<PulledValues<BridgeConfig>> {
        self.config.lock().unwrap().subscribe(&self.line, "subscribe_config")
    }

    async fn write(
        &self,
        name: &str,
        args: String,
        edit: impl FnOnce(&mut BridgeConfig) -> Result<(), BridgeError>,
    ) -> Result<(), BridgeError> {
        self.line
            .write(name, &args, || {
                self.edit_result.clone()?;
                if let Some(refusal) = self.refusals.lock().unwrap().pop() {
                    return Err(refusal);
                }
                self.config.lock().unwrap().change(edit)
            })
            .await
    }

    pub async fn set_library_full_width(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_library_full_width", enabled.to_string(), |config| {
            config.library_full_width = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> Result<(), BridgeError> {
        self.write("set_album_head_detail", format!("{detail:?}"), |config| {
            config.album_head_detail = detail;
            Ok(())
        })
        .await
    }

    pub async fn set_identify_automatically(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_identify_automatically", enabled.to_string(), |config| {
            config.identify_automatically = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_metadata_source_enabled(
        &self,
        source: BridgeLookupCatalog,
        enabled: bool,
    ) -> Result<(), BridgeError> {
        self.write("set_metadata_source_enabled", format!("{source:?}, {enabled}"), |config| {
            set_source(config, source, enabled)?;
            if source == BridgeLookupCatalog::Discogs && !enabled {
                self.discogs.lock().unwrap().token = None;
            }
            Ok(())
        })
        .await
    }

    pub async fn set_import_when_identified(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_import_when_identified", enabled.to_string(), |config| {
            config.import_when_identified = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_import_destination(
        &self,
        destination: BridgeImportDestination,
    ) -> Result<(), BridgeError> {
        self.write("set_import_destination", format!("{destination:?}"), |config| {
            config.import_destination = destination;
            Ok(())
        })
        .await
    }

    pub async fn set_sort_language(&self, tag: String) -> Result<(), BridgeError> {
        self.line.write("set_sort_language", &tag, || Ok(())).await
    }

    pub fn subscribe_subsonic(&self) -> Arc<PulledValues<BridgeSubsonicView>> {
        self.subsonic.lock().unwrap().subscribe(&self.line, "subscribe_subsonic")
    }

    pub fn publish_subsonic(&self, status: BridgeSubsonicView) {
        self.subsonic.lock().unwrap().publish(status);
    }

    pub fn answer_subsonic_password(&self, status: BridgeSubsonicView) {
        *self.password_answer.lock().unwrap() = Some(status);
    }

    pub async fn set_subsonic_password(&self, _password: String) -> Result<(), BridgeError> {
        self.line
            .write("set_subsonic_password", "", || {
                self.edit_result.clone()?;
                let answer = self.password_answer.lock().unwrap().clone().ok_or_else(|| {
                    BridgeError::internal("The test supplied no answer for set_subsonic_password")
                })?;
                self.publish_subsonic(answer);
                Ok(())
            })
            .await
    }

    pub fn subscribe_mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        self.server_status.lock().unwrap().subscribe(&self.line, "subscribe_mcp_server_status")
    }

    pub async fn set_mcp_server_config(&self, enabled: bool, port: u16) -> Result<(), BridgeError> {
        self.write("set_mcp_server_config", format!("{enabled}, {port}"), |config| {
            config.mcp = BridgeMcpConfig { enabled, port };
            Ok(())
        })
        .await
    }

    pub fn generate_mcp_token(&self) -> String {
        self.line.record_infallible("generate_mcp_token");
        "fixture-generated-token".into()
    }

    pub async fn get_mcp_token(&self) -> Result<String, BridgeError> {
        self.line.call("get_mcp_token", "", || Ok(self.mcp_token.lock().unwrap().clone())).await
    }

    pub async fn set_mcp_token(&self, token: String) -> Result<(), BridgeError> {
        self.line
            .call("set_mcp_token", "", || {
                self.edit_result.clone()?;
                *self.mcp_token.lock().unwrap() = token;
                Ok(())
            })
            .await
    }

    pub fn answer_discogs(
        &self,
        save: BridgeDiscogsSaveOutcome,
        recheck: Option<BridgeDiscogsTokenStatus>,
    ) {
        let mut discogs = self.discogs.lock().unwrap();
        discogs.save = save;
        discogs.recheck = recheck;
    }

    pub async fn get_discogs_token(&self) -> Result<Option<String>, BridgeError> {
        self.line
            .call("get_discogs_token", "", || Ok(self.discogs.lock().unwrap().token.clone()))
            .await
    }

    pub async fn save_discogs_token(
        &self,
        token: String,
    ) -> Result<BridgeDiscogsSaveOutcome, BridgeError> {
        self.line
            .write("save_discogs_token", "", || {
                self.edit_result.clone()?;
                let mut config = self.config.lock().unwrap();
                let mut discogs = self.discogs.lock().unwrap();
                let status = match discogs.save {
                    BridgeDiscogsSaveOutcome::Valid => BridgeDiscogsTokenStatus::Valid,
                    BridgeDiscogsSaveOutcome::Unvalidated => BridgeDiscogsTokenStatus::Unvalidated,
                    BridgeDiscogsSaveOutcome::Rejected => {
                        return Ok(BridgeDiscogsSaveOutcome::Rejected)
                    }
                };
                config.change(|config| set_discogs_status(config, status))?;
                discogs.token = Some(token);
                Ok(discogs.save.clone())
            })
            .await
    }

    pub async fn revalidate_discogs_token(&self) -> Result<(), BridgeError> {
        self.write("revalidate_discogs_token", String::new(), |config| {
            if let Some(status) = self.discogs.lock().unwrap().recheck {
                set_discogs_status(config, status)?;
            }
            Ok(())
        })
        .await
    }
}

impl FakeConfigSettings {
    pub async fn set_pause_between_sides(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_pause_between_sides", format!("{enabled:?}"), |config| {
            config.pause_between_sides = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_side_pause_countdown(
        &self,
        countdown: BridgeSidePauseCountdown,
    ) -> Result<(), BridgeError> {
        self.write("set_side_pause_countdown", format!("{countdown:?}"), |config| {
            config.side_pause_countdown = countdown;
            Ok(())
        })
        .await
    }

    pub async fn set_loudness(&self, loudness: BridgeLoudness) -> Result<(), BridgeError> {
        self.write("set_loudness", format!("{loudness:?}"), |config| {
            config.loudness = loudness;
            Ok(())
        })
        .await
    }

    pub async fn set_cast_enabled(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_cast_enabled", format!("{enabled:?}"), |config| {
            config.cast_enabled = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_cast_transcode_format(
        &self,
        format: BridgeCastTranscodeFormat,
    ) -> Result<(), BridgeError> {
        self.write("set_cast_transcode_format", format!("{format:?}"), |config| {
            config.cast_transcode_format = format;
            Ok(())
        })
        .await
    }

    pub async fn set_max_concurrent_uploads(&self, count: u32) -> Result<(), BridgeError> {
        self.write("set_max_concurrent_uploads", format!("{count:?}"), |config| {
            config.max_concurrent_uploads = count;
            Ok(())
        })
        .await
    }

    pub async fn set_max_concurrent_downloads(&self, count: u32) -> Result<(), BridgeError> {
        self.write("set_max_concurrent_downloads", format!("{count:?}"), |config| {
            config.max_concurrent_downloads = count;
            Ok(())
        })
        .await
    }

    pub async fn set_save_embed_cover(&self, on: bool) -> Result<(), BridgeError> {
        self.write("set_save_embed_cover", format!("{on:?}"), |config| {
            config.save_extras.embed_cover = on;
            Ok(())
        })
        .await
    }

    pub async fn set_save_cover_file(&self, on: bool) -> Result<(), BridgeError> {
        self.write("set_save_cover_file", format!("{on:?}"), |config| {
            config.save_extras.cover_file = on;
            Ok(())
        })
        .await
    }

    pub async fn set_save_loudness_tags(&self, on: bool) -> Result<(), BridgeError> {
        self.write("set_save_loudness_tags", format!("{on:?}"), |config| {
            config.save_extras.loudness_tags = on;
            Ok(())
        })
        .await
    }

    pub async fn set_ask_before_unpinning(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_ask_before_unpinning", format!("{enabled:?}"), |config| {
            config.ask_before_unpinning = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_subsonic_enabled(&self, enabled: bool) -> Result<(), BridgeError> {
        self.write("set_subsonic_enabled", format!("{enabled:?}"), |config| {
            config.subsonic.enabled = enabled;
            Ok(())
        })
        .await
    }

    pub async fn set_subsonic_port(&self, port: u32) -> Result<(), BridgeError> {
        self.write("set_subsonic_port", format!("{port:?}"), |config| {
            config.subsonic.port = port;
            Ok(())
        })
        .await
    }

    pub async fn set_subsonic_username(&self, username: String) -> Result<(), BridgeError> {
        self.write("set_subsonic_username", username.clone(), |config| {
            config.subsonic.username = username;
            Ok(())
        })
        .await
    }

    pub async fn set_subsonic_network(
        &self,
        network: BridgeSubsonicNetwork,
    ) -> Result<(), BridgeError> {
        self.write("set_subsonic_network", format!("{network:?}"), |config| {
            config.subsonic.network = network;
            Ok(())
        })
        .await
    }
}

fn catalog(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
) -> Result<&mut BridgeLookupCatalogSetting, BridgeError> {
    config.lookup_catalogs.iter_mut().find(|row| row.catalog == source).ok_or_else(|| {
        BridgeError::internal(format!("The fixture has no {source:?} catalog setting"))
    })
}

fn set_source(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
    enabled: bool,
) -> Result<(), BridgeError> {
    let usable = config.discogs_usable;
    let row = catalog(config, source)?;
    if !enabled && !row.can_change {
        return Err(BridgeError::config(format!("{source:?} is the only source left to search")));
    }
    row.availability = if !enabled {
        BridgeSourceAvailability::Off
    } else if source == BridgeLookupCatalog::Discogs && !usable {
        BridgeSourceAvailability::NotConfigured
    } else {
        BridgeSourceAvailability::On
    };
    if source == BridgeLookupCatalog::Discogs && !enabled {
        config.discogs_token_status = BridgeDiscogsTokenStatus::NotConfigured;
        config.discogs_usable = false;
    }
    update_catalog_choices(config);
    Ok(())
}

fn set_discogs_status(
    config: &mut BridgeConfig,
    status: BridgeDiscogsTokenStatus,
) -> Result<(), BridgeError> {
    let usable =
        matches!(status, BridgeDiscogsTokenStatus::Valid | BridgeDiscogsTokenStatus::Unvalidated);
    let row = catalog(config, BridgeLookupCatalog::Discogs)?;
    if row.availability != BridgeSourceAvailability::Off {
        row.availability = if usable {
            BridgeSourceAvailability::On
        } else {
            BridgeSourceAvailability::NotConfigured
        };
    }
    config.discogs_usable = usable;
    config.discogs_token_status = status;
    update_catalog_choices(config);
    Ok(())
}

fn update_catalog_choices(config: &mut BridgeConfig) {
    let on = config
        .lookup_catalogs
        .iter()
        .filter(|row| row.availability == BridgeSourceAvailability::On)
        .count();
    config.has_source_to_search = on != 0;
    for row in &mut config.lookup_catalogs {
        row.can_change = on != 1 || row.availability != BridgeSourceAvailability::On;
    }
}
