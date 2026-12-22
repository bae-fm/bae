use bae_bridge_shared::BridgePictureTurn;

/// The order in which the app needs a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImageTurn {
    Prefetch,
    Visible,
    Focused,
}

impl From<BridgePictureTurn> for ImageTurn {
    fn from(turn: BridgePictureTurn) -> Self {
        match turn {
            BridgePictureTurn::Prefetch => Self::Prefetch,
            BridgePictureTurn::Visible => Self::Visible,
            BridgePictureTurn::Focused => Self::Focused,
        }
    }
}

impl From<ImageTurn> for BridgePictureTurn {
    fn from(turn: ImageTurn) -> Self {
        match turn {
            ImageTurn::Prefetch => Self::Prefetch,
            ImageTurn::Visible => Self::Visible,
            ImageTurn::Focused => Self::Focused,
        }
    }
}
