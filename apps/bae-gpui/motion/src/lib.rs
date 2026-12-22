pub mod score;
pub mod trace;

#[cfg(test)]
mod score_tests;

#[cfg(feature = "recorder")]
pub mod capture;
#[cfg(feature = "recorder")]
pub mod scene;
