//! What the app asks core to make a picture of. The types are in every app's
//! bindings, the shared Swift package's among them; only the desktop core reads
//! them.

use bae_types::picture_turn::PictureTurn;
use tokio::sync::watch;

/// How soon a request wants its picture: `Prefetch` for one a screen may show
/// soon, `Visible` for one a screen shows, and `Focused` for the picture the
/// person looks at among the several a screen shows. A later variant goes
/// first, in core's reads and in the apps' decodes.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgePictureTurn {
    Prefetch,
    Visible,
    Focused,
}

mirror_enum! {
    BridgePictureTurn = PictureTurn,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Prefetch, Visible, Focused },
}

/// The turn of one picture request, which the app hands the call and changes
/// while the call runs, as what the person looks at changes.
#[derive(uniffi::Object)]
pub struct BridgePictureTurnSignal {
    turn: watch::Sender<PictureTurn>,
}

#[uniffi::export]
impl BridgePictureTurnSignal {
    #[uniffi::constructor]
    pub fn new(turn: BridgePictureTurn) -> std::sync::Arc<Self> {
        let (turn, _) = watch::channel(turn.into_core());
        std::sync::Arc::new(Self { turn })
    }

    pub fn set(&self, turn: BridgePictureTurn) {
        self.turn.send_replace(turn.into_core());
    }

    /// The turn the request asks now.
    pub fn turn(&self) -> BridgePictureTurn {
        BridgePictureTurn::from_core(*self.turn.borrow())
    }
}

#[cfg(desktop)]
impl BridgePictureTurnSignal {
    /// The turn for one call to watch.
    pub(crate) fn watched(&self) -> bae_import::AskedTurn {
        self.turn.subscribe().into()
    }
}
