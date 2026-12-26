//! The measurements of the import list's reads, which `scripts/perf.sh run`
//! starts one at a time.

use bae_import_list::measurements;

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[("windows", windows), ("search", search)]);
}

#[tokio::main]
async fn windows() {
    measurements::window_cost().await;
}

#[tokio::main]
async fn search() {
    measurements::search_window_cost().await;
}
