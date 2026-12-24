//! Work limits for the main window's title bar.

use crate::WorkBudget;

/// One answer core pushes about the person or their library while the title bar shows.
pub fn title_bar_push(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "One draw shows the answer")
}
