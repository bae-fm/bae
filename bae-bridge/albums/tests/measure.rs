//! The measurement of the album grid's and browse lists' reads, which
//! `scripts/perf.sh run` starts.

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[("windows", windows)]);
}

#[tokio::main]
async fn windows() {
    bae_bridge_albums::measurements::window_cost().await;
}
