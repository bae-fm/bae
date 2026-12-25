use std::sync::{Arc, Mutex};

use crate::session_read::SessionRead;
use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{AddDeviceCalls, DeviceStorageCalls, RestoreCodeCalls, S3KeyCalls};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::{
    automation::Automation, library_name_store::LibraryNameCalls,
    rating_systems_store::RatingSystemsCalls, subsonic_server::SubsonicServer,
};

use crate::{FakeSettings, OwedAnswers, PullQueue};

pub struct FakeAddDevice {
    line: OwedAnswers,
    /// The pairing the next `add_device` makes.
    adding: Mutex<BridgeAddDevice>,
    /// Each pairing whose status was followed and that has not ended, the last followed last.
    followed: Mutex<Vec<FollowedPairing>>,
}

struct FollowedPairing {
    id: String,
    statuses: Arc<PullQueue<BridgeAddDeviceStatus>>,
    /// The request its read delivered last.
    asking: Option<Arc<BridgeAddDeviceRequest>>,
}

impl FollowedPairing {
    fn answer(&mut self, status: Result<BridgeAddDeviceStatus, BridgeError>) {
        if let Ok(BridgeAddDeviceStatus::Waiting { request: Some(request) }) = &status {
            self.asking = Some(request.clone());
        }
        self.statuses.owe(status);
    }
}

impl FakeAddDevice {
    pub fn new(line: OwedAnswers, adding: BridgeAddDevice) -> Self {
        Self { line, adding: Mutex::new(adding), followed: Mutex::default() }
    }

    /// Has the next `add_device` make `adding`, for a second pairing beside the first.
    pub fn make_next(&self, adding: BridgeAddDevice) {
        *self.adding.lock().unwrap() = adding;
    }

    /// Answers the read of the pairing followed last with `status`.
    pub fn deliver(&self, status: BridgeAddDeviceStatus) {
        self.answer_last(Ok(status));
    }

    /// Answers the read of the pairing `id` with `status`.
    pub fn deliver_to(&self, id: &str, status: BridgeAddDeviceStatus) {
        self.followed
            .lock()
            .unwrap()
            .iter_mut()
            .find(|pairing| pairing.id == id)
            .expect("The sheet followed the pairing")
            .answer(Ok(status));
    }

    /// Fails the read of the pairing followed last with `error`.
    pub fn fail_status(&self, error: BridgeError) {
        self.answer_last(Err(error));
    }

    fn answer_last(&self, status: Result<BridgeAddDeviceStatus, BridgeError>) {
        self.followed
            .lock()
            .unwrap()
            .last_mut()
            .expect("The sheet followed the pairing")
            .answer(status);
    }
}

impl FakeAddDevice {
    pub fn follow_add_device(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError> {
        let source = PullQueue::with_arguments(&self.line, "follow_add_device", &id);
        if let Some(error) = self.line.take_refusal("follow_add_device") {
            return Err(error);
        }
        source.owe(Ok(BridgeAddDeviceStatus::Waiting { request: None }));
        self.followed.lock().unwrap().push(FollowedPairing {
            id,
            statuses: source.clone(),
            asking: None,
        });
        Ok(PulledValues::map(source, std::convert::identity))
    }
}

impl AddDeviceCalls for FakeAddDevice {
    async fn add_device(self: Arc<Self>) -> Result<BridgeAddDevice, BridgeError> {
        self.line.write("add_device", "", || Ok(self.adding.lock().unwrap().clone())).await
    }

    async fn end_add_device(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.line
            .write("end_add_device", &id, || {
                let mut followed = self.followed.lock().unwrap();
                if let Some(ended) = followed.iter().position(|pairing| pairing.id == id) {
                    followed.remove(ended).answer(Ok(BridgeAddDeviceStatus::Forgotten));
                }
                Ok(())
            })
            .await
    }

    async fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> Result<(), BridgeError> {
        let device_name = request.info().device_name;
        let (command, status) = if approve {
            (
                "approve_add_device",
                BridgeAddDeviceStatus::Approved { device_name: device_name.clone() },
            )
        } else {
            (
                "decline_add_device",
                BridgeAddDeviceStatus::Ended { end: BridgeAddDeviceEnd::Declined },
            )
        };
        self.line
            .write(command, &device_name, || {
                self.followed
                    .lock()
                    .unwrap()
                    .iter_mut()
                    .find(|pairing| {
                        pairing.asking.as_ref().is_some_and(|asked| Arc::ptr_eq(asked, &request))
                    })
                    .ok_or_else(|| {
                        BridgeError::internal("No followed pairing delivered this request")
                    })?
                    .answer(Ok(status));
                Ok(())
            })
            .await
    }
}

pub struct FakeAccessKey {
    line: OwedAnswers,
    outcome: BridgeAccessKeyOutcome,
}

impl FakeAccessKey {
    pub fn new(line: OwedAnswers, outcome: BridgeAccessKeyOutcome) -> Self {
        Self { line, outcome }
    }
}

impl S3KeyCalls for FakeAccessKey {
    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        _secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        let (cancelled, _guard) = cancellation.watched();
        self.line
            .write("use_access_key", &access_key, || {
                if matches!(self.outcome, BridgeAccessKeyOutcome::Cancelled) {
                    assert!(*cancelled.borrow(), "The model cancelled the key check");
                }
                Ok(self.outcome.clone())
            })
            .await
    }
}

pub struct FakeRestoreCode {
    line: OwedAnswers,
    answer: Result<BridgeRestoreCodeShare, BridgeError>,
}

impl FakeRestoreCode {
    pub fn new(line: OwedAnswers, answer: Result<BridgeRestoreCodeShare, BridgeError>) -> Self {
        Self { line, answer }
    }
}

impl RestoreCodeCalls for FakeRestoreCode {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        self.line.call("generate_restore_code", "", || self.answer.clone()).await
    }
}

pub struct FakeRatingSystems {
    line: OwedAnswers,
    systems: Mutex<SessionRead<BridgeRatingSystems>>,
    result: Result<(), BridgeError>,
}

impl FakeRatingSystems {
    pub fn new(
        line: OwedAnswers,
        systems: Result<BridgeRatingSystems, BridgeError>,
        result: Result<(), BridgeError>,
    ) -> Self {
        Self { line, systems: Mutex::new(SessionRead::new(systems)), result }
    }
}

impl RatingSystemsCalls for FakeRatingSystems {
    fn subscribe_rating_systems(&self) -> Arc<PulledValues<BridgeRatingSystems>> {
        self.systems.lock().unwrap().subscribe(&self.line, "subscribe_rating_systems")
    }

    async fn set_rating_system(
        self: Arc<Self>,
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) -> Result<(), BridgeError> {
        self.line
            .write("set_rating_system", &format!("{items:?} {system:?}"), || {
                self.result.clone()?;
                self.systems.lock().unwrap().change(|systems| {
                    match items {
                        BridgeRatedItems::Albums => systems.albums = system,
                        BridgeRatedItems::Tracks => systems.tracks = system,
                    }
                    Ok(())
                })
            })
            .await
    }
}

pub struct FakePersonalSettings {
    line: OwedAnswers,
    name: Mutex<SessionRead<String>>,
    device_storage: Arc<Mutex<SessionRead<BridgeDeviceStorage>>>,
    rename: Result<(), BridgeError>,
    renamed: Arc<Mutex<Option<String>>>,
    pub ratings: Arc<FakeRatingSystems>,
    pub pairing: Arc<FakeAddDevice>,
    pub restore: Arc<FakeRestoreCode>,
}

impl FakePersonalSettings {
    pub(super) fn new(line: OwedAnswers, library: &crate::FakeLibrary) -> Self {
        let name = library
            .library
            .name
            .clone()
            .ok_or_else(|| BridgeError::internal("The fixture needs a library name"));
        Self {
            name: Mutex::new(SessionRead::new(name)),
            device_storage: library.device_storage.clone(),
            ratings: Arc::new(FakeRatingSystems::new(
                line.clone(),
                library.ratings.clone(),
                Ok(()),
            )),
            rename: library.rename.clone(),
            renamed: library.renamed.clone(),
            pairing: Arc::new(FakeAddDevice::new(line.clone(), library.pairing.clone())),
            restore: Arc::new(FakeRestoreCode::new(
                line.clone(),
                Ok(library.restore_code.lock().unwrap().clone()),
            )),
            line,
        }
    }

    pub fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        self.name.lock().unwrap().subscribe(&self.line, "subscribe_library_name")
    }

    pub async fn library_name(&self) -> Result<String, BridgeError> {
        self.line.call("library_name", "", || self.name.lock().unwrap().get()).await
    }

    /// The library takes `name`, which its name reads and the list of libraries give.
    pub fn publish_library_name(&self, name: Result<String, BridgeError>) {
        if let Ok(name) = &name {
            *self.renamed.lock().unwrap() = Some(name.clone());
        }
        self.name.lock().unwrap().deliver(name);
    }

    /// What the name reads that start from now on answer. The reads already running hear nothing
    /// of it.
    pub fn answer_next_library_name(&self, name: Result<String, BridgeError>) {
        self.name.lock().unwrap().answer_next(name);
    }

    pub async fn rename_library(&self, name: String) -> Result<(), BridgeError> {
        self.line
            .write("rename_library", &name, || {
                self.rename.clone()?;
                self.publish_library_name(Ok(name.clone()));
                Ok(())
            })
            .await
    }

    pub fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        self.device_storage.lock().unwrap().subscribe(&self.line, "subscribe_device_storage")
    }

    pub fn publish_device_storage(&self, storage: Result<BridgeDeviceStorage, BridgeError>) {
        self.device_storage.lock().unwrap().deliver(storage);
    }

    pub async fn clear_cache(&self) -> Result<(), BridgeError> {
        self.line
            .write("clear_cache", "", || {
                self.device_storage.lock().unwrap().change(|storage| {
                    storage.total -= storage.cache;
                    storage.cache = 0;
                    storage.can_clear_cache = false;
                    storage.parts.retain(|part| part.kind != BridgeStorageKind::Cache);
                    Ok(())
                })
            })
            .await
    }

    pub async fn set_cache_limit(&self, choice: BridgeCacheLimitChoice) -> Result<(), BridgeError> {
        self.line
            .write("set_cache_limit", &format!("{choice:?}"), || {
                self.device_storage.lock().unwrap().change(|storage| {
                    storage.cache_limit = *storage
                        .cache_limits
                        .iter()
                        .find(|limit| limit.choice == choice)
                        .ok_or_else(|| {
                            BridgeError::internal("The fixture needs the requested cache limit")
                        })?;
                    Ok(())
                })
            })
            .await
    }

    pub async fn delete_data_from_before_reset(&self) -> Result<(), BridgeError> {
        self.line
            .write("delete_data_from_before_reset", "", || {
                self.device_storage.lock().unwrap().change(|storage| {
                    storage.total -= storage.before_reset.take().unwrap_or_default();
                    storage.parts.retain(|part| part.kind != BridgeStorageKind::BeforeReset);
                    Ok(())
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl DeviceStorageCalls for FakeSettings {
    fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        self.personal.subscribe_device_storage()
    }

    async fn clear_cache(self: Arc<Self>) -> Result<(), BridgeError> {
        self.personal.clear_cache().await
    }

    async fn set_cache_limit(
        self: Arc<Self>,
        choice: BridgeCacheLimitChoice,
    ) -> Result<(), BridgeError> {
        self.personal.set_cache_limit(choice).await
    }

    async fn delete_data_from_before_reset(self: Arc<Self>) -> Result<(), BridgeError> {
        self.personal.delete_data_from_before_reset().await
    }
}

impl LibraryNameCalls for FakeSettings {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        self.personal.subscribe_library_name()
    }

    async fn library_name(self: Arc<Self>) -> Result<String, BridgeError> {
        self.personal.library_name().await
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
