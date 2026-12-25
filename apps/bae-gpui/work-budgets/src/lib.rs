//! Work limits for GPUI interactions.

/// The visible answer in `image_loading::image_store_tests::concurrent_requests_share_load`.
#[cfg(debug_assertions)]
pub const RETARGETED_COVER_DELIVERY_DRAWS: usize = 1;

#[cfg(debug_assertions)]
mod budgets {
    use std::collections::{BTreeMap, HashMap};

    use bae_gpui_bae_kit_views::view_work_counter::WindowWork;
    use bae_gpui_work_budget_table::DISCRETE_INPUT_DRAWS;

    pub use bae_gpui_work_budget_table::{
        FLIPPED_RESIZE_DRAWS, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS,
        HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS, HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS, PLAYBACK_FILL_DRAWS,
        REDUCED_PLAYBACK_FILL_DRAWS, TICKING_LABEL_FONT_LOSS_DRAWS, TICKING_LABEL_TEXT_DRAWS,
        TICKING_LABEL_WIDTH_DRAWS,
    };

    pub struct WorkBudget {
        interaction: &'static str,
        draws: usize,
        draw_reason: &'static str,
        renders: BTreeMap<&'static str, (usize, &'static str)>,
    }

    impl WorkBudget {
        pub fn discrete(interaction: &'static str) -> Self {
            Self {
                interaction,
                draws: DISCRETE_INPUT_DRAWS,
                draw_reason: "GPUI handles the press and the release",
                renders: BTreeMap::new(),
            }
        }

        /// One new size of a window.
        pub fn resize(interaction: &'static str) -> Self {
            Self::discrete(interaction).allow_draws(1, "GPUI draws the new size")
        }

        pub fn allow_draws(mut self, limit: usize, reason: &'static str) -> Self {
            assert!(!reason.is_empty());
            self.draws = limit;
            self.draw_reason = reason;
            self
        }

        pub fn allow_renders(
            mut self,
            view: &'static str,
            limit: usize,
            reason: &'static str,
        ) -> Self {
            assert!(!reason.is_empty());
            assert!(self.renders.insert(view, (limit, reason)).is_none());
            self
        }

        pub fn check<K: std::fmt::Debug>(
            &self,
            windows: &HashMap<K, WindowWork>,
        ) -> Result<(), String> {
            let draws: usize = windows.values().map(|window| window.draws).sum();
            let mut failures = Vec::new();
            if draws > self.draws {
                failures
                    .push(format!("{draws} draws exceed {} ({})", self.draws, self.draw_reason));
            }
            for (window, work) in windows {
                for (view, instances) in &work.renders {
                    let (limit, reason) = self
                        .renders
                        .get(view)
                        .copied()
                        .unwrap_or((work.draws, "each instance renders once per draw"));
                    let total: usize = instances.values().sum();
                    if total > limit * instances.len()
                        || instances.values().any(|&count| count > limit)
                    {
                        failures.push(format!("{window:?} {view} rendered {instances:?}, limit {limit} per instance ({reason})"));
                    }
                }
                for (view, count) in &work.repeated_renders {
                    failures.push(format!(
                        "{window:?} {view} recorded {count} extra renders within a draw"
                    ));
                }
            }
            if failures.is_empty() {
                Ok(())
            } else {
                Err(format!("{}: {}\n{windows:#?}", self.interaction, failures.join("\n")))
            }
        }
    }
}

#[cfg(debug_assertions)]
pub use budgets::{
    WorkBudget, FLIPPED_RESIZE_DRAWS, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS,
    HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS, HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS, PLAYBACK_FILL_DRAWS,
    REDUCED_PLAYBACK_FILL_DRAWS, TICKING_LABEL_FONT_LOSS_DRAWS, TICKING_LABEL_TEXT_DRAWS,
    TICKING_LABEL_WIDTH_DRAWS,
};

#[cfg(debug_assertions)]
pub use bae_gpui_work_budget_table::{
    REUSED_FILE_SLOT_GLIDE_AT_120_HZ_DRAWS, REUSED_FILE_SLOT_GLIDE_AT_60_HZ_DRAWS,
};

#[cfg(debug_assertions)]
mod activity;
#[cfg(debug_assertions)]
mod album_page;
#[cfg(debug_assertions)]
mod cloud_home_setup;
#[cfg(debug_assertions)]
mod companion_windows;
#[cfg(debug_assertions)]
mod import;
#[cfg(debug_assertions)]
mod library;
#[cfg(debug_assertions)]
mod main_window;
#[cfg(debug_assertions)]
mod people;
#[cfg(debug_assertions)]
mod pictures;
#[cfg(debug_assertions)]
mod playback;
#[cfg(debug_assertions)]
mod playlists;
#[cfg(debug_assertions)]
mod release_editor;
#[cfg(debug_assertions)]
mod side_pane;
#[cfg(debug_assertions)]
mod storage;
#[cfg(debug_assertions)]
mod sync_page;
#[cfg(debug_assertions)]
mod title_bar;
mod updates;

#[cfg(debug_assertions)]
pub use activity::*;
#[cfg(debug_assertions)]
pub use album_page::*;
#[cfg(debug_assertions)]
pub use cloud_home_setup::*;
#[cfg(debug_assertions)]
pub use companion_windows::*;
#[cfg(debug_assertions)]
pub use import::*;
#[cfg(debug_assertions)]
pub use library::*;
#[cfg(debug_assertions)]
pub use main_window::*;
#[cfg(debug_assertions)]
pub use people::*;
#[cfg(debug_assertions)]
pub use pictures::*;
#[cfg(debug_assertions)]
pub use playback::*;
#[cfg(debug_assertions)]
pub use playlists::*;
#[cfg(debug_assertions)]
pub use release_editor::*;
#[cfg(debug_assertions)]
pub use side_pane::*;
#[cfg(debug_assertions)]
pub use storage::*;
#[cfg(debug_assertions)]
pub use sync_page::*;
#[cfg(debug_assertions)]
pub use title_bar::*;
pub use updates::*;
