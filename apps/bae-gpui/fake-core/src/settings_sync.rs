use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeAccessKeyOutcome, BridgeAddDevice, BridgeAddDeviceRequest, BridgeAddDeviceStatus,
    BridgeCancellation, BridgeError, BridgeRatedItems, BridgeRatingSystem, BridgeRatingSystems,
    BridgeRestoreCodeShare,
};
use bae_gpui_bae_kit_services::{AddDeviceCalls, RatingSystemsCalls, RestoreCodeCalls, S3KeyCalls};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue};

pub struct FakeAddDevice {
    line: OwedAnswers,
    adding: BridgeAddDevice,
    statuses: Mutex<Option<Arc<PullQueue<BridgeAddDeviceStatus>>>>,
}

impl FakeAddDevice {
    pub fn new(line: OwedAnswers, adding: BridgeAddDevice) -> Self {
        Self { line, adding, statuses: Mutex::default() }
    }

    pub fn deliver(&self, status: BridgeAddDeviceStatus) {
        self.statuses
            .lock()
            .unwrap()
            .as_ref()
            .expect("The sheet followed the pairing")
            .owe(Ok(status));
    }
}

impl AddDeviceCalls for FakeAddDevice {
    async fn add_device(self: Arc<Self>) -> Result<BridgeAddDevice, BridgeError> {
        self.line.call("add_device", "", || Ok(self.adding.clone())).await
    }

    fn follow_add_device(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError> {
        let source = PullQueue::with_arguments(&self.line, "follow_add_device", &id);
        source.owe(Ok(BridgeAddDeviceStatus::Waiting { request: None }));
        *self.statuses.lock().unwrap() = Some(source.clone());
        Ok(PulledValues::map(source, std::convert::identity))
    }

    async fn end_add_device(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.line.call("end_add_device", &id, || Ok(())).await
    }

    async fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> Result<(), BridgeError> {
        let call = if approve { "approve_add_device" } else { "decline_add_device" };
        self.line.call(call, &request.info().device_name, || Ok(())).await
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
            .call("use_access_key", &access_key, || {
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
    systems: BridgeRatingSystems,
    result: Result<(), BridgeError>,
}

impl FakeRatingSystems {
    pub fn new(
        line: OwedAnswers,
        systems: BridgeRatingSystems,
        result: Result<(), BridgeError>,
    ) -> Self {
        Self { line, systems, result }
    }
}

impl RatingSystemsCalls for FakeRatingSystems {
    fn subscribe_rating_systems(&self) -> Arc<PulledValues<BridgeRatingSystems>> {
        let read = PullQueue::new(&self.line, "subscribe_rating_systems");
        read.owe(Ok(self.systems));
        PulledValues::map(read, std::convert::identity)
    }

    async fn set_rating_system(
        self: Arc<Self>,
        items: BridgeRatedItems,
        system: BridgeRatingSystem,
    ) -> Result<(), BridgeError> {
        self.line
            .call("set_rating_system", &format!("{items:?} {system:?}"), || self.result.clone())
            .await
    }
}
