//! The measurements of Mac import's calls over an open library, which
//! `scripts/perf.sh run` starts one at a time.

mod first_selection;
mod import_services;
mod scan_cost;

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[
        ("first-selection", first_selection),
        ("scan-flat", scan_flat),
        ("scan-flat-list-open", scan_flat_list_open),
        ("scan-one-tree", scan_one_tree),
    ]);
}

#[tokio::main(worker_threads = 4)]
async fn first_selection() {
    first_selection::the_import_pane_first_selection().await;
}

#[tokio::main]
async fn scan_flat() {
    scan_cost::flat_folders().await;
}

#[tokio::main]
async fn scan_flat_list_open() {
    scan_cost::flat_folders_with_the_list_open().await;
}

#[tokio::main]
async fn scan_one_tree() {
    scan_cost::one_tree().await;
}
