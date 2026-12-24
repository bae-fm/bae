//! Work limits for playback and the queue.

use crate::WorkBudget;

/// An input on the queue or the now playing bar, which core answers with `answers` values that
/// each show apart.
pub fn answered_input(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each of core's answers")
}

/// One addition to the queue, from the badge's first frame until it has gone.
pub fn queue_add_badge_at_60_hz() -> WorkBudget {
    WorkBudget::discrete("queue_add_badge_at_60_hz").allow_draws(
        29,
        "the badge pops up and goes in a fifth of a second each, and stands between",
    )
}

/// [`queue_add_badge_at_60_hz`] on a display that draws twice as often.
pub fn queue_add_badge_at_120_hz() -> WorkBudget {
    WorkBudget::discrete("queue_add_badge_at_120_hz").allow_draws(
        53,
        "the badge pops up and goes in a fifth of a second each, and stands between",
    )
}
