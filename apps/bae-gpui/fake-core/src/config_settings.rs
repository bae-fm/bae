use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::{automation::Automation, subsonic_server::SubsonicServer};

use crate::session_read::SessionRead;
use crate::{FakeServers, FakeSettings, OwedAnswers};

pub struct FakeConfigSettings {
    line: OwedAnswers,
    config: Mutex<SessionRead<BridgeConfig>>,
    edit_result: Result<(), BridgeError>,
    /// The next writes to return are refused with these, one each.
    refusals: Arc<Mutex<Vec<BridgeError>>>,
    servers: Arc<FakeServers>,
    mcp_token: Mutex<String>,
    discogs: Arc<Mutex<FakeDiscogs>>,
}

/// The stored Discogs key, and what Discogs answers about a key.
pub struct FakeDiscogs {
    pub token: Option<String>,
    /// Why the keyring does not give the stored key, when it does not.
    pub read_refusal: Option<BridgeError>,
    pub save: BridgeDiscogsSaveOutcome,
    /// The status a check gives the stored key, or none where it leaves the status.
    pub recheck: Option<BridgeDiscogsTokenStatus>,
}

impl Default for FakeDiscogs {
    fn default() -> Self {
        Self {
            token: None,
            read_refusal: None,
            save: BridgeDiscogsSaveOutcome::Valid,
            recheck: None,
        }
    }
}

impl FakeConfigSettings {
    pub fn new(
        line: OwedAnswers,
        config: Result<BridgeConfig, BridgeError>,
        edit_result: Result<(), BridgeError>,
        refusals: Arc<Mutex<Vec<BridgeError>>>,
        servers: Arc<FakeServers>,
        discogs: Arc<Mutex<FakeDiscogs>>,
    ) -> Self {
        Self {
            refusals,
            line,
            config: Mutex::new(SessionRead::new(config)),
            edit_result,
            servers,
            mcp_token: Mutex::new("fixture-token".into()),
            discogs,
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
        service: BridgeCatalogService,
        enabled: bool,
    ) -> Result<(), BridgeError> {
        let switch = format!("{source:?}, {service:?}, {enabled}");
        self.write("set_metadata_source_enabled", switch, |config| {
            set_source(config, source, service, enabled)?;
            if needs_key(source, service) && !enabled {
                self.discogs.lock().unwrap().token = None;
            }
            Ok(())
        })
        .await
    }

    pub async fn set_metadata_source_first(
        &self,
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
    ) -> Result<(), BridgeError> {
        let first = format!("{source:?}, {service:?}");
        self.write("set_metadata_source_first", first, |config| set_first(config, source, service))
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
        self.servers.subsonic.lock().unwrap().subscribe(&self.line, "subscribe_subsonic")
    }

    pub fn answer_subsonic_password(&self, status: BridgeSubsonicView) {
        self.servers.answer_subsonic_password(status);
    }

    pub async fn set_subsonic_password(&self, password: String) -> Result<(), BridgeError> {
        self.line
            .write("set_subsonic_password", &password, || {
                self.edit_result.clone()?;
                let answer =
                    self.servers.password_answer.lock().unwrap().clone().ok_or_else(|| {
                        BridgeError::internal(
                            "The test supplied no answer for set_subsonic_password",
                        )
                    })?;
                self.servers.publish_subsonic(answer);
                Ok(())
            })
            .await
    }

    pub fn subscribe_mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        self.servers.mcp_status.lock().unwrap().subscribe(&self.line, "subscribe_mcp_server_status")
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
            .call("set_mcp_token", &token, || {
                self.edit_result.clone()?;
                *self.mcp_token.lock().unwrap() = token.clone();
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
            .call("get_discogs_token", "", || {
                let discogs = self.discogs.lock().unwrap();
                match &discogs.read_refusal {
                    Some(refusal) => Err(refusal.clone()),
                    None => Ok(discogs.token.clone()),
                }
            })
            .await
    }

    pub async fn save_discogs_token(
        &self,
        token: String,
    ) -> Result<BridgeDiscogsSaveOutcome, BridgeError> {
        self.line
            .write("save_discogs_token", &token, || {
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
                discogs.token = Some(token.clone());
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

/// Whether the source is discogs.com, the one that needs a key.
fn needs_key(source: BridgeLookupCatalog, service: BridgeCatalogService) -> bool {
    source == BridgeLookupCatalog::Discogs && service == BridgeCatalogService::Official
}

/// The sources of `source` that the settings list, which the fixture must have given.
fn listed(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
) -> Result<&mut Vec<BridgeCatalogSource>, BridgeError> {
    config
        .lookup_catalogs
        .iter_mut()
        .find(|list| list.catalog == source)
        .map(|list| &mut list.sources)
        .ok_or_else(|| BridgeError::internal(format!("The fixture has no setting of {source:?}")))
}

fn catalog(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
    service: BridgeCatalogService,
) -> Result<&mut BridgeCatalogSource, BridgeError> {
    listed(config, source)?.iter_mut().find(|row| row.service == service).ok_or_else(|| {
        BridgeError::internal(format!(
            "The fixture has no setting of {source:?}'s {service:?} source"
        ))
    })
}

fn set_source(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
    service: BridgeCatalogService,
    enabled: bool,
) -> Result<(), BridgeError> {
    let usable = is_usable(config.discogs_token_status);
    let row = catalog(config, source, service)?;
    if !enabled && !row.can_change {
        return Err(BridgeError::config(format!("{source:?} is the only source left to search")));
    }
    row.availability = if !enabled {
        BridgeSourceAvailability::Off
    } else if needs_key(source, service) && !usable {
        BridgeSourceAvailability::NotConfigured
    } else {
        BridgeSourceAvailability::On
    };
    if needs_key(source, service) && !enabled {
        config.discogs_token_status = BridgeDiscogsTokenStatus::NotConfigured;
    }
    update_catalog_choices(config);
    Ok(())
}

/// Moves `service` of `source` to the head of that catalog's sources, which keep their place
/// among the others, as core lists them.
fn set_first(
    config: &mut BridgeConfig,
    source: BridgeLookupCatalog,
    service: BridgeCatalogService,
) -> Result<(), BridgeError> {
    catalog(config, source, service)?;
    listed(config, source)?.sort_by_key(|row| row.service != service);
    Ok(())
}

fn set_discogs_status(
    config: &mut BridgeConfig,
    status: BridgeDiscogsTokenStatus,
) -> Result<(), BridgeError> {
    let row = catalog(config, BridgeLookupCatalog::Discogs, BridgeCatalogService::Official)?;
    // Saving a key switches discogs.com on, as core does.
    row.availability = if is_usable(status) {
        BridgeSourceAvailability::On
    } else {
        BridgeSourceAvailability::NotConfigured
    };
    config.discogs_token_status = status;
    update_catalog_choices(config);
    Ok(())
}

fn is_usable(status: BridgeDiscogsTokenStatus) -> bool {
    matches!(status, BridgeDiscogsTokenStatus::Valid | BridgeDiscogsTokenStatus::Unvalidated)
}

fn update_catalog_choices(config: &mut BridgeConfig) {
    let on = config
        .lookup_catalogs
        .iter()
        .flat_map(|list| &list.sources)
        .filter(|row| row.availability == BridgeSourceAvailability::On)
        .count();
    config.has_source_to_search = on != 0;
    let discogs = |availability: BridgeSourceAvailability| {
        config
            .lookup_catalogs
            .iter()
            .filter(|list| list.catalog == BridgeLookupCatalog::Discogs)
            .flat_map(|list| &list.sources)
            .any(|row| row.availability == availability)
    };
    config.discogs_key_needed =
        discogs(BridgeSourceAvailability::NotConfigured) && !discogs(BridgeSourceAvailability::On);
    for row in config.lookup_catalogs.iter_mut().flat_map(|list| &mut list.sources) {
        row.can_change = on != 1 || row.availability != BridgeSourceAvailability::On;
    }
}

impl SubsonicServer for FakeSettings {
    async fn set_enabled(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.config.set_subsonic_enabled(enabled).await
    }

    async fn set_port(self: Arc<Self>, port: u32) -> Result<(), BridgeError> {
        self.config.set_subsonic_port(port).await
    }

    async fn set_username(self: Arc<Self>, username: String) -> Result<(), BridgeError> {
        self.config.set_subsonic_username(username).await
    }

    async fn set_network(
        self: Arc<Self>,
        network: BridgeSubsonicNetwork,
    ) -> Result<(), BridgeError> {
        self.config.set_subsonic_network(network).await
    }

    async fn set_password(self: Arc<Self>, password: String) -> Result<(), BridgeError> {
        self.config.set_subsonic_password(password).await
    }
}

impl Automation for FakeSettings {
    fn mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        self.config.subscribe_mcp_server_status()
    }

    async fn set_mcp_server_config(
        self: Arc<Self>,
        enabled: bool,
        port: u16,
    ) -> Result<(), BridgeError> {
        self.config.set_mcp_server_config(enabled, port).await
    }

    async fn get_mcp_token(self: Arc<Self>) -> Result<String, BridgeError> {
        self.config.get_mcp_token().await
    }

    fn generate_mcp_token(&self) -> String {
        self.config.generate_mcp_token()
    }

    async fn set_mcp_token(self: Arc<Self>, token: String) -> Result<(), BridgeError> {
        self.config.set_mcp_token(token).await
    }
}
