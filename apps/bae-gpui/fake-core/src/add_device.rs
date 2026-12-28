use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::AddDeviceCalls;
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue};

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
