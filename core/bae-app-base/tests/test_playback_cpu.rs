//! The rule by which the playback CPU measurement (`tests/measure.rs`) fails:
//! playback crosses both its ceilings.

#[path = "measurements/playback_cpu_gate.rs"]
mod playback_cpu_gate;

use playback_cpu_gate::playback_cpu_exceeds_limits;

#[test]
fn playback_cpu_gate_requires_both_limits() {
    assert!(!playback_cpu_exceeds_limits(14.0, 0.02));
    assert!(!playback_cpu_exceeds_limits(16.0, 0.04));
    assert!(!playback_cpu_exceeds_limits(14.0, 0.06));
    assert!(playback_cpu_exceeds_limits(16.0, 0.06));
}
