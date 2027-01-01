//! When the queue tries the pins that wait for an original by itself.

use std::sync::Arc;

use coven::Clock as _;

use super::*;

/// The wait that `next` begins on `clock` when an entry waits, which the test
/// lets pass.
async fn wait_begun(next: &mut NextTry, clock: &Arc<coven::FixedClock>) -> Duration {
    let seen = clock.sleeps_begun();
    next.looked(true, &(clock.clone() as coven::ClockRef));
    let (_, ends) = clock.sleep_begun_after(seen).await;
    let wait = ends - clock.elapsed();
    clock.advance(wait);
    next.due().await;
    wait
}

/// The waits grow from up to a minute to up to an hour, and start over once no
/// entry waits.
#[tokio::test]
async fn the_waits_grow_to_an_hour_and_start_over() {
    let clock = Arc::new(coven::FixedClock::new(coven::SystemClock.now()));
    let mut next = NextTry::default();
    let mut waits = Vec::new();
    for _ in 0..20 {
        waits.push(wait_begun(&mut next, &clock).await);
    }
    let minute = Duration::from_secs(60);
    assert!(!waits[0].is_zero() && waits[0] <= minute, "{waits:?}");
    assert!(waits[19] > minute && waits[19] <= 60 * minute, "{waits:?}");

    next.looked(false, &(clock.clone() as coven::ClockRef));
    assert!(wait_begun(&mut next, &clock).await <= minute);
}

/// A look while a wait runs leaves it as it is.
#[tokio::test]
async fn a_look_begins_no_second_wait() {
    let clock = Arc::new(coven::FixedClock::new(coven::SystemClock.now()));
    let mut next = NextTry::default();
    next.looked(true, &(clock.clone() as coven::ClockRef));
    let begun = clock.sleeps_begun();
    next.looked(true, &(clock.clone() as coven::ClockRef));
    assert_eq!(clock.sleeps_begun(), begun);
}
