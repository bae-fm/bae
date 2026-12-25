use bae_gpui_bae_kit::BridgeAlbumGridSpring;
use bae_gpui_components::spring_config;
use gpui::SpringState;

mod follows_spring {
    use super::*;

    /// The grid's spring stands where SwiftUI's spring of response 0.30 s and
    /// damping ratio 0.85 stands.
    #[test]
    fn of_the_grid() {
        follows(
            BridgeAlbumGridSpring::Grid,
            [78.174, 45.287, 21.363, 8.053, 2.003, -0.162, -0.625, -0.516, -0.307, -0.148],
        );
    }

    /// The pane's spring stands where SwiftUI's spring of duration 0.24 s and
    /// bounce 0.12 stands.
    #[test]
    fn of_the_pane() {
        follows(
            BridgeAlbumGridSpring::Pane,
            [70.145, 33.225, 12.131, 3.224, 0.334, -0.277, -0.247, -0.129, -0.051, -0.015],
        );
    }
}

/// `left` is what SwiftUI's spring has still to travel of 100 points each
/// 0.04 s after it starts, as its `value(target:time:)` gave it.
fn follows(spring: BridgeAlbumGridSpring, left: [f32; 10]) {
    let from = SpringState { position: 100., velocity: 0. };
    for (step, swift) in (1..).zip(left) {
        let time = step as f32 * 0.04;
        let position = spring_config(spring).step(from, 0., time).position;
        assert!((position - swift).abs() < 0.01, "at {time} s: {position}, not {swift}");
    }
}
