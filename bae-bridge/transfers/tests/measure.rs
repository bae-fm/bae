//! The measurements of the Storage Manager's and the download queue's reads,
//! which `scripts/perf.sh run` starts one at a time.

use bae_bridge_transfers::measurements;

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[
        ("download-windows", download_windows),
        ("storage-windows", storage_windows),
    ]);
}

#[tokio::main(flavor = "current_thread")]
async fn download_windows() {
    measurements::download_window_cost().await;
}

#[tokio::main]
async fn storage_windows() {
    measurements::storage_list_cost().await;
}
