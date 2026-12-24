//! Libraries whose Playback pane shots and tests draw.

use bae_gpui_bae_kit::{BridgeCastReceiver, BridgeListedCastReceiver, BridgeRendererKind};
use bae_gpui_fake_core::FakeLibrary;

/// A library that pauses between sides, with playing on other devices off unless
/// `cast_enabled`.
fn pausing(cast_enabled: bool) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let config = library.config.as_mut().expect("the fixture has settings");
    config.pause_between_sides = true;
    config.cast_enabled = cast_enabled;
    library
}

pub(crate) fn receiver(
    name: &str,
    kind: BridgeRendererKind,
    model: Option<&str>,
    address: &str,
    is_casting: bool,
) -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: BridgeCastReceiver {
            id: name.into(),
            name: name.into(),
            kind,
            model: model.map(str::to_owned),
            address: address.into(),
            takes_volume: true,
        },
        is_casting,
    }
}

/// A library that plays on this computer alone.
pub fn this_computer() -> FakeLibrary {
    pausing(false)
}

/// A library that looks for receivers and has found none yet.
pub fn looking() -> FakeLibrary {
    pausing(true)
}

/// A library with three receivers found, playback on the first.
pub fn found() -> FakeLibrary {
    let library = pausing(true);
    library.set_receivers(vec![
        receiver(
            "Living Room",
            BridgeRendererKind::Cast,
            Some("Google Nest Audio"),
            "192.168.1.42",
            true,
        ),
        receiver("Kitchen", BridgeRendererKind::AirPlay, None, "192.168.1.43", false),
        receiver("Den receiver", BridgeRendererKind::Dlna, None, "192.168.1.44", false),
    ]);
    library
}

/// [`found`], where the owner of a receiver decides whether to accept a cast, which the test holds
/// in a `receiver_decision` call.
pub fn owner_deciding() -> FakeLibrary {
    let mut library = found();
    library.receiver_owner_decides = true;
    library
}
