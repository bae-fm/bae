//! Work limits for the Activity button, its panel and its bars.

use crate::{WorkBudget, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS};

pub fn activity_bar_glide_at_60_hz() -> WorkBudget {
    WorkBudget::discrete("activity_bar_glides_at_60_hz")
        .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints")
}

pub fn activity_bar_glide_at_120_hz() -> WorkBudget {
    WorkBudget::discrete("activity_bar_glides_at_120_hz")
        .allow_draws(GLIDE_AT_120_HZ_DRAWS, "A quarter-second glide includes its endpoints")
}

/// One value core pushes while the Activity button or its panel shows.
pub fn activity_push(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "One draw shows the value")
}
