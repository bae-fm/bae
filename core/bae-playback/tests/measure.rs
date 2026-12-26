//! The measurement of a library-sized play through the playback queue's
//! tables, which `scripts/perf.sh run` starts.

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[("library-play", library_play)]);
}

#[tokio::main]
async fn library_play() {
    bae_playback::measurements::library_play().await;
}
