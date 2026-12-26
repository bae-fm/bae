//! The springs the apps move their screens on.

/// The springs the apps' screens move on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSpring {
    /// A change of a screen's own rows, such as the album grid at other
    /// columns.
    Rows,
    /// The side pane opening or closing, and what moves with the pane.
    Pane,
}

impl BridgeSpring {
    /// The spring's response in seconds and its damping ratio, as SwiftUI's
    /// spring takes them.
    pub fn response_and_damping_ratio(self) -> (f32, f32) {
        match self {
            Self::Rows => (0.30, 0.85),
            Self::Pane => (0.24, 0.88),
        }
    }
}

/// A spring's response in seconds and its damping ratio, as SwiftUI's spring
/// takes them.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeSpringShape {
    pub response: f32,
    pub damping_ratio: f32,
}

/// The shape of `spring`, for an app across the bridge.
#[uniffi::export]
pub fn bridge_spring_shape(spring: BridgeSpring) -> BridgeSpringShape {
    let (response, damping_ratio) = spring.response_and_damping_ratio();
    BridgeSpringShape { response, damping_ratio }
}
