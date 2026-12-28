use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::rating_systems_store::RatingSystemsCalls;

use crate::session_read::SessionRead;
use crate::OwedAnswers;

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
