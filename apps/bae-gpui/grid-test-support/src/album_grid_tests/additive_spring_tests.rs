use bae_gpui_album_grid::AlbumGridSpring;
use gpui::SpringState;

/// Each of the grid's springs stands where SwiftUI's spring of the same
/// response and damping ratio stands at each time.
#[test]
fn follows_spring() {
    for (spring, response, damping_ratio) in
        [(AlbumGridSpring::Grid, 0.30_f32, 0.85_f32), (AlbumGridSpring::Pane, 0.24, 0.88)]
    {
        for step in 0..30 {
            let time = step as f32 * 0.02;
            let from = SpringState { position: 100., velocity: 0. };
            let left = spring.config().step(from, 0., time).position;
            let frequency = std::f32::consts::TAU / response;
            let damped = frequency * (1. - damping_ratio * damping_ratio).sqrt();
            let swift = 100.
                * (-damping_ratio * frequency * time).exp()
                * ((damped * time).cos()
                    + damping_ratio * frequency / damped * (damped * time).sin());
            assert!((left - swift).abs() < 0.01, "at {time} s: {left}, not {swift}");
        }
    }
}
