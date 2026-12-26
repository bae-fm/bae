//! bae-app-base's measurements, which `scripts/perf.sh run` starts one at a
//! time: creating a library, restoring one, and the CPU that playback takes.

mod measurements;

use measurements::{library_create, playback_cpu, restore};

fn main() {
    bae_store::test_fixtures::measurement_program::run(&[
        ("library-create", library_create),
        ("playback-cpu-cue-flac", playback_cpu_cue_flac),
        ("playback-cpu-mp3", playback_cpu_mp3),
        ("restore-from-floor", restore_from_floor),
        ("restore-long-history", restore_long_history),
        ("restore-long-history-from-floor", restore_long_history_from_floor),
        ("restore-young", restore_young),
    ]);
}

#[tokio::main]
async fn library_create() {
    library_create::creating_a_library_costs().await;
}

#[tokio::main(flavor = "current_thread")]
async fn playback_cpu_cue_flac() {
    playback_cpu::playback_cpu_cue_flac().await;
}

#[tokio::main(flavor = "current_thread")]
async fn playback_cpu_mp3() {
    playback_cpu::playback_cpu_mp3().await;
}

#[tokio::main]
async fn restore_from_floor() {
    restore::a_library_restore_from_its_floor_costs().await;
}

#[tokio::main]
async fn restore_long_history() {
    restore::a_small_library_with_a_long_history_over_slow_storage_costs().await;
}

#[tokio::main]
async fn restore_long_history_from_floor() {
    restore::a_small_library_from_its_floor_over_slow_storage_costs().await;
}

#[tokio::main]
async fn restore_young() {
    restore::a_young_library_restore_costs().await;
}
