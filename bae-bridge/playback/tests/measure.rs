//! The measurement of the playback queue's upcoming window, which
//! `scripts/perf.sh run` starts.

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[("windows", windows)]);
}

#[tokio::main]
async fn windows() {
    bae_bridge_playback::measurements::window_cost().await;
}
